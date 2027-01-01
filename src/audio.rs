// One WASAPI client per source. Only time-stamped PCM packets cross thread boundaries.
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufWriter, Write},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::Path,
    sync::{mpsc, Arc, Mutex},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows::{
    core::GUID,
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
        Media::Audio::*,
        System::{
            Com::*,
            Performance::{QueryPerformanceCounter, QueryPerformanceFrequency},
            Threading::{CreateEventW, SetEvent, WaitForMultipleObjects},
        },
    },
};

#[cfg(test)]
#[path = "audio_tests.rs"]
mod audio_tests;

#[path = "audio_app.rs"]
mod audio_app;

#[path = "audio_devices.rs"]
mod audio_devices;
pub use audio_devices::devices;

enum Source {
    Endpoint { mic: bool, id: String },
    Application(u32),
}

#[derive(Clone)]
pub struct Audio(Arc<Capture>);

struct Capture {
    format: Format,
    origin: Instant,
    ring: Arc<Mutex<Ring>>,
    stop: OwnedHandle,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(HANDLE(self.stop.as_raw_handle()));
        }
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
struct Ring {
    packets: VecDeque<Arc<Packet>>,
    error: Option<String>,
    peak: Option<(Instant, f32)>,
}

struct Packet {
    // Sample frame index on the shared, monotonic timeline.
    at: i64,
    pcm: Vec<u8>,
}

impl Ring {
    fn level(&self, now: Instant) -> f32 {
        self.peak.map_or(0.0, |(t, v)| {
            v * (1.0 - now.saturating_duration_since(t).as_secs_f32() * 4.0).max(0.0)
        })
    }

    fn trim(&mut self, before: i64, stride: u32) {
        while self
            .packets
            .front()
            .is_some_and(|p| p.at + p.pcm.len() as i64 / i64::from(stride) <= before)
        {
            self.packets.pop_front();
        }
    }

    fn push(&mut self, packet: Packet, peak: f32) {
        let now = Instant::now();
        if peak >= self.level(now) {
            self.peak = Some((now, peak));
        }
        if !packet.pcm.is_empty() {
            self.packets.push_back(Arc::new(packet));
        }
    }
}

impl Audio {
    pub fn start(mic: bool, seconds: u32) -> Result<Self, String> {
        Self::open(
            Source::Endpoint {
                mic,
                id: String::new(),
            },
            seconds,
        )
    }

    /// An empty ID follows the system default at startup. An explicit ID must
    /// still be available as the requested type of endpoint.
    pub fn device(mic: bool, id: &str, seconds: u32) -> Result<Self, String> {
        if id.is_empty() {
            return Self::start(mic, seconds);
        }
        Self::open(Source::Endpoint { mic, id: id.into() }, seconds)
    }

    /// Include audio rendered by this process and its descendants. Never fall
    /// back to the full desktop mix if application capture is unavailable.
    pub fn application(pid: u32, seconds: u32) -> Result<Self, String> {
        if pid == 0 {
            return Err("Für App-Audio muss ein laufender Prozess ausgewählt sein.".into());
        }
        Self::open(Source::Application(pid), seconds)
    }

    fn open(source: Source, seconds: u32) -> Result<Self, String> {
        let stop = event(true)?;
        let cancel = stop.try_clone().map_err(|e| e.to_string())?;
        let ring = Arc::new(Mutex::new(Ring::default()));
        let output = Arc::clone(&ring);
        let (tx, rx) = mpsc::channel();
        let name = match source {
            Source::Endpoint { mic: true, .. } => "WASAPI mic".into(),
            Source::Endpoint { mic: false, .. } => "WASAPI loopback".into(),
            Source::Application(pid) => format!("WASAPI app {pid}"),
        };
        let worker = thread::Builder::new()
            .name(name)
            .spawn(move || {
                let result = run(source, seconds, &cancel, &output, &tx);
                if let Err(e) = result {
                    output.lock().unwrap().error = Some(e.clone());
                    let _ = tx.send(Err(e));
                }
            })
            .map_err(|e| e.to_string())?;
        let (format, origin) = rx.recv_timeout(Duration::from_secs(5)).map_err(|_| {
            // Also cancel a device that finishes opening just after timeout.
            unsafe {
                let _ = SetEvent(HANDLE(stop.as_raw_handle()));
            }
            "WASAPI: Audiogerät antwortet nicht.".to_string()
        })??;
        Ok(Self(Arc::new(Capture {
            format,
            origin,
            ring,
            stop,
            thread: Some(worker),
        })))
    }

    pub fn error(&self) -> Option<String> {
        self.0
            .ring
            .lock()
            .ok()
            .and_then(|r| r.error.clone())
            .or_else(|| {
                self.0
                    .thread
                    .as_ref()
                    .is_some_and(JoinHandle::is_finished)
                    .then(|| "WASAPI: Audioaufnahme beendet.".into())
            })
    }

    pub fn level(&self) -> f32 {
        self.0.ring.lock().map_or(0.0, |r| r.level(Instant::now()))
    }

    pub fn wav(&self, end: Instant, seconds: f64, path: &Path) -> Result<(), String> {
        let c = &self.0;
        let n = (seconds * c.format.rate as f64).round();
        if !n.is_finite() || n < 1.0 || n > ((u32::MAX - 36) / c.format.stride()) as f64 {
            return Err("Ungültige WAV-Länge.".into());
        }
        let end_frame = if end >= c.origin {
            ((end - c.origin).as_secs_f64() * c.format.rate as f64).round() as i64
        } else {
            -(((c.origin - end).as_secs_f64() * c.format.rate as f64).round() as i64)
        };
        // Allow already captured frames to reach WASAPI's next packet boundary.
        let age = Instant::now().saturating_duration_since(end);
        if age < Duration::from_millis(45) {
            thread::sleep(Duration::from_millis(45) - age);
        }
        // No disk access under the capture lock. Snapshot only cheap Arc handles.
        let packets = c
            .ring
            .lock()
            .map_err(|_| "Audio-Puffer nicht verfügbar.")?
            .packets
            .clone();
        let file = File::create(path).map_err(|e| e.to_string())?;
        write_wav(
            BufWriter::new(file),
            &c.format,
            packets,
            end_frame,
            n as u32,
        )
        .map_err(|e| e.to_string())
    }
}

fn write_wav(
    mut w: impl Write,
    f: &Format,
    packets: VecDeque<Arc<Packet>>,
    end: i64,
    n: u32,
) -> io::Result<()> {
    let stride = f.stride();
    let bytes = n * stride;
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + bytes).to_le_bytes())?;
    w.write_all(b"WAVEfmt \x10\0\0\0\x01\0")?;
    w.write_all(&((stride / 2) as u16).to_le_bytes())?;
    w.write_all(&f.rate.to_le_bytes())?;
    w.write_all(&(f.rate * stride).to_le_bytes())?;
    w.write_all(&(stride as u16).to_le_bytes())?;
    w.write_all(b"\x10\0data")?;
    w.write_all(&bytes.to_le_bytes())?;
    let mut pos = end - i64::from(n);
    let stride = stride as i64;
    for p in packets {
        if p.at >= end {
            break;
        }
        let finish = end.min(p.at + p.pcm.len() as i64 / stride);
        if finish <= pos {
            continue;
        }
        if pos < p.at {
            silence(&mut w, ((p.at - pos) * stride) as usize)?;
            pos = p.at;
        }
        let a = ((pos - p.at) * stride) as usize;
        let b = ((finish - p.at) * stride) as usize;
        w.write_all(&p.pcm[a..b])?;
        pos = finish;
    }
    silence(&mut w, ((end - pos) * stride) as usize)?;
    w.flush()
}

fn silence(w: &mut impl Write, mut size: usize) -> io::Result<()> {
    const ZEROS: [u8; 8192] = [0; 8192];
    while size > 0 {
        let len = size.min(ZEROS.len());
        w.write_all(&ZEROS[..len])?;
        size -= len;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Format {
    rate: u32,
    channels: usize,
    width: usize,
    float: bool,
    mask: u32,
}

impl Format {
    // SAFETY: p is a valid, complete mix format returned by GetMixFormat.
    unsafe fn parse(p: *const WAVEFORMATEX) -> Result<Self, String> {
        if p.is_null() {
            return Err("WASAPI: Kein Audioformat.".into());
        }
        let f = *p;
        let (tag, mask) = if f.wFormatTag == 0xfffe && f.cbSize >= 22 {
            let ex = *p.cast::<WAVEFORMATEXTENSIBLE>();
            let sub = ex.SubFormat;
            let kind = if sub == GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71) {
                3
            } else if sub == GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71) {
                1
            } else {
                0
            };
            (kind, ex.dwChannelMask)
        } else {
            (f.wFormatTag, 0)
        };
        let channels = f.nChannels as usize;
        let rate = f.nSamplesPerSec;
        let width = f.wBitsPerSample as usize / 8;
        if !matches!((tag, f.wBitsPerSample), (1, 8 | 16 | 24 | 32) | (3, 32))
            || !(1..=32).contains(&channels)
            || !(8000..=384000).contains(&rate)
            || f.nBlockAlign as usize != width * channels
        {
            return Err("WASAPI: Nicht unterstütztes Audioformat.".into());
        }
        Ok(Self {
            rate,
            channels,
            width,
            float: tag == 3,
            mask,
        })
    }

    fn stride(&self) -> u32 {
        self.channels.min(2) as u32 * 2
    }

    fn sample(&self, s: &[u8]) -> f32 {
        if self.float {
            let value = f32::from_le_bytes(s.try_into().unwrap());
            if value.is_finite() {
                value
            } else {
                0.0
            }
        } else if s.len() == 1 {
            (s[0] as f32 - 128.0) / 128.0
        } else {
            // PCM in a larger container is left-aligned, little endian.
            i16::from_le_bytes([s[s.len() - 2], s[s.len() - 1]]) as f32 / 32768.0
        }
    }

    fn convert(&self, input: &[u8]) -> (Vec<u8>, f32) {
        let frame_bytes = self.width * self.channels;
        let mut out = Vec::with_capacity(input.len() / frame_bytes * self.stride() as usize);
        let mut peak = 0.0_f32;
        let mut push = |v: f32| {
            peak = peak.max(v.abs());
            out.extend_from_slice(&((v * 32768.0).round() as i16).to_le_bytes());
        };
        if self.channels <= 2 {
            for s in input.chunks_exact(self.width) {
                push(self.sample(s));
            }
        } else {
            for frame in input.chunks_exact(frame_bytes) {
                let (mut l, mut r) = (0.0, 0.0);
                let mut mask = self.mask;
                for (i, s) in frame.chunks_exact(self.width).enumerate() {
                    let speaker = if mask == 0 {
                        i as u32
                    } else {
                        let bit = mask.trailing_zeros();
                        mask &= mask - 1;
                        bit
                    };
                    let v = self.sample(s);
                    match speaker {
                        0 => l += v,
                        1 => r += v,
                        3 => (), // omit LFE
                        4 | 6 | 9 | 12 | 15 => l += v * 0.707,
                        5 | 7 | 10 | 14 | 17 => r += v * 0.707,
                        _ => {
                            l += v * 0.707;
                            r += v * 0.707;
                        }
                    }
                }
                push(l);
                push(r);
            }
        }
        (out, peak.min(1.0))
    }
}

fn event(manual: bool) -> Result<OwnedHandle, String> {
    unsafe {
        let h = CreateEventW(None, manual, false, None).map_err(winerr)?;
        Ok(OwnedHandle::from_raw_handle(h.0))
    }
}

fn winerr(e: windows::core::Error) -> String {
    format!("WASAPI: {e}")
}

struct ComGuard;
impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

// QPC position reported by WASAPI refers to the first sample, in 100 ns units.
// Track continuity to avoid jitter-related skips; re-anchor on actual gaps or drift.
fn packet_position(stamp: i64, next: Option<i64>, rate: u32, flags: u32) -> i64 {
    if let Some(expected) = next {
        if stamp.abs_diff(expected) <= (rate / 1000) as u64
            && flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 == 0
        {
            return expected;
        }
    }
    stamp
}

fn endpoint(mic: bool, id: &str) -> Result<(IAudioClient, Format), String> {
    let device = audio_devices::select(mic, id)?;
    unsafe {
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(winerr)?;
        let mix = client.GetMixFormat().map_err(winerr)?;
        let init = Format::parse(mix).and_then(|format| {
            let flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                | if mic { 0 } else { AUDCLNT_STREAMFLAGS_LOOPBACK };
            client
                .Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 0, 0, mix, None)
                .map_err(winerr)?;
            Ok(format)
        });
        CoTaskMemFree(Some(mix.cast()));
        Ok((client, init?))
    }
}

fn run(
    source: Source,
    seconds: u32,
    stop: &OwnedHandle,
    ring: &Mutex<Ring>,
    tx: &mpsc::Sender<Result<(Format, Instant), String>>,
) -> Result<(), String> {
    let ready = event(false)?;
    let handles = [HANDLE(stop.as_raw_handle()), HANDLE(ready.as_raw_handle())];
    // The COM apartment, capture client and all buffers stay on this thread.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(winerr)?;
        let _com = ComGuard;
        let (client, format) = match source {
            Source::Endpoint { mic, ref id } => endpoint(mic, id),
            Source::Application(pid) => audio_app::activate(pid),
        }?;
        let rate = format.rate;
        let keep = (seconds as i64 + 2) * i64::from(rate);
        client.SetEventHandle(handles[1]).map_err(winerr)?;
        let reader: IAudioCaptureClient = client.GetService().map_err(winerr)?;
        let (mut counter, mut frequency) = (0, 0);
        QueryPerformanceFrequency(&mut frequency).map_err(winerr)?;
        QueryPerformanceCounter(&mut counter).map_err(winerr)?;
        let origin = Instant::now();
        let base = counter as i128 * 10_000_000 / frequency as i128;
        client.Start().map_err(winerr)?;
        if tx.send(Ok((format, origin))).is_err() {
            let _ = client.Stop();
            return Ok(());
        }
        let mut next = None;
        loop {
            let status = WaitForMultipleObjects(&handles, false, 250);
            if status == WAIT_OBJECT_0 {
                break;
            }
            if status != WAIT_TIMEOUT && status.0 != WAIT_OBJECT_0.0 + 1 {
                return Err("WASAPI: Fehler beim Warten auf Audiopakete.".into());
            }
            let now = (origin.elapsed().as_secs_f64() * rate as f64).round() as i64;
            // Loopback can stop producing packets entirely while the system is quiet.
            if reader.GetNextPacketSize().map_err(winerr)? == 0 {
                ring.lock().unwrap().trim(now - keep, format.stride());
                continue;
            }
            // Recheck the stop event even if a driver keeps returning data.
            for _ in 0..64 {
                let mut raw = std::ptr::null_mut();
                let (mut count, mut flags, mut stamp) = (0, 0, 0);
                reader
                    .GetBuffer(&mut raw, &mut count, &mut flags, None, Some(&mut stamp))
                    .map_err(winerr)?;
                if count == 0 {
                    break;
                }
                let measured = ((stamp as i128 - base) * rate as i128 / 10_000_000) as i64;
                let first = if stamp == 0
                    || flags & AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR.0 as u32 != 0
                    || measured.abs_diff(now) > rate as u64
                {
                    let fallback = now - i64::from(count);
                    next.filter(|&t: &i64| t.abs_diff(fallback) < (rate / 20) as u64)
                        .unwrap_or(fallback)
                } else {
                    measured
                };
                let at = packet_position(first, next, rate, flags);
                next = Some(at + i64::from(count));
                let (pcm, peak) =
                    if raw.is_null() || flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                        (Vec::new(), 0.0)
                    } else {
                        let len = count as usize * format.channels * format.width;
                        format.convert(std::slice::from_raw_parts(raw, len))
                    };
                reader.ReleaseBuffer(count).map_err(winerr)?;
                {
                    let mut out = ring.lock().unwrap();
                    out.trim(now - keep, format.stride());
                    // Windows can dither silence by one PCM step when converting
                    // a process mix. Empty spans are padded at export time.
                    if !matches!(source, Source::Application(_)) || peak > 1.0 / 32768.0 {
                        out.push(Packet { at, pcm }, peak);
                    }
                }
                if reader.GetNextPacketSize().map_err(winerr)? == 0 {
                    break;
                }
            }
        }
        client.Stop().map_err(winerr)
    }
}
