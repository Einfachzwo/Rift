//! H.264 replay buffer. FFmpeg never writes the rolling recording to disk.
//! Complete access units are shared with save jobs, never copied under the lock.
use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const FULLSCREEN_FAILED: &str = "Vollbildaufnahme unterbrochen.";
const MAX_AGE: Duration = Duration::from_secs(2);
pub const FOCUS_LOST: &str = "Vollbild hat den Fokus verloren.";

#[derive(Clone, Copy)]
pub struct Fullscreen {
    pub hwnd: usize,
    pub pid: u32,
    pub monitor: usize,
    pub output: u32,
    pub window_first: bool,
}
impl Fullscreen {
    pub fn valid(self) -> bool {
        crate::guard::eligible(self.hwnd, self.pid, self.monitor)
    }
    fn mapped(self) -> bool {
        self.valid()
            && crate::guard::target(self.hwnd, self.pid) == Some((self.output, self.monitor))
    }
}
#[derive(Clone)]
pub struct Config {
    pub display: u32,
    /// A window stays the sole target unless an explicit fullscreen grant
    /// identifies both its owning process and a verified monitor.
    pub hwnd: Option<usize>,
    pub fullscreen: Option<Fullscreen>,
    pub fps: u32,
    pub height: u32,
    pub mbps: u32,
    pub adaptive: bool,
    pub seconds: u32,
    pub cursor: bool,
    pub demo: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct WindowTarget {
    hwnd: usize,
    thread: u32,
    process: u32,
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetWindowThreadProcessId(hwnd: usize, pid: *mut u32) -> u32;
    fn GetClientRect(hwnd: usize, rect: *mut [i32; 4]) -> i32;
    fn SetThreadDpiAwarenessContext(context: isize) -> isize;
}

const WINDOW_CLOSED: &str = "Das Aufnahmefenster wurde geschlossen. Wähle das Fenster erneut aus.";
const WINDOW_FAILED: &str =
    "Fensteraufnahme fehlgeschlagen. Prüfe, ob das Fenster sichtbar und nicht minimiert ist.";

impl WindowTarget {
    fn lookup(hwnd: usize) -> Option<Self> {
        // Zero is FFmpeg's unset value. Never supply it, even on stale input.
        if hwnd == 0 {
            return None;
        }
        #[cfg(windows)]
        {
            let mut process = 0;
            // SAFETY: user32 validates the opaque HWND and writes to a local DWORD.
            let thread = unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
            (thread != 0 && process != 0).then_some(Self {
                hwnd,
                thread,
                process,
            })
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn alive(self) -> bool {
        Self::lookup(self.hwnd) == Some(self)
    }

    fn native_height(self) -> Option<u32> {
        #[cfg(windows)]
        {
            let rect = self.client_size().ok()?;
            Some(rect.1 as u32)
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    #[cfg(windows)]
    fn client_size(self) -> Result<(i64, i64), String> {
        let mut rect = [0i32; 4];
        // Read the client area in physical pixels only on this thread.
        let ok = unsafe {
            let old = SetThreadDpiAwarenessContext(-4);
            let result = GetClientRect(self.hwnd, &mut rect);
            if old != 0 {
                SetThreadDpiAwarenessContext(old);
            }
            result
        };
        let w = i64::from(rect[2]) - i64::from(rect[0]);
        let h = i64::from(rect[3]) - i64::from(rect[1]);
        if ok == 0 || w < 1 || h < 1 {
            return Err(WINDOW_FAILED.into());
        }
        Ok((w, h))
    }

    fn size(self, height: u32) -> Result<(i32, i32), String> {
        if height == 0 {
            // Negative dimensions are alignment constraints in gfxcapture.
            return Ok((-2, -2));
        }
        #[cfg(windows)]
        {
            let (w, h) = self.client_size()?;
            let scaled = ((w * i64::from(height) + h) / (h * 2)) * 2;
            if !(2..=16384).contains(&scaled) {
                return Err(WINDOW_FAILED.into());
            }
            Ok((scaled as i32, height as i32))
        }
        #[cfg(not(windows))]
        {
            Err(WINDOW_FAILED.into())
        }
    }
}

pub struct Stats {
    pub ready: bool,
    pub recovering: bool,
    pub bytes: usize,
    pub duration: f64,
    pub error: Option<String>,
    pub encoder: String,
}

pub struct Snapshot {
    pub seconds: f64,
    pub end: Instant,
    pub fps: u32,
    frames: Vec<Arc<[u8]>>,
}

impl Snapshot {
    pub fn write_to(&self, mut w: impl Write) -> io::Result<()> {
        for frame in &self.frames {
            w.write_all(frame)?;
        }
        w.flush()
    }
}

// Maximum height per row and target Mbit/s at 30, 60 and 120 fps.
// Sent to the UI too, so both the preview and the encoder use the same policy.
pub const RATE_LADDER: [[u32; 4]; 5] = [
    [720, 3, 5, 8],
    [1080, 6, 8, 12],
    [1440, 10, 14, 20],
    [2160, 18, 25, 40],
    [u32::MAX, 28, 40, 60],
];
fn automatic_rate(height: u32, fps: u32) -> u32 {
    let column = match fps {
        0..=30 => 1,
        31..=60 => 2,
        _ => 3,
    };
    RATE_LADDER.iter().find(|r| height <= r[0]).unwrap()[column]
}
impl Config {
    fn source_height(&self, target: Option<WindowTarget>) -> Option<u32> {
        if self.demo {
            return Some(720);
        }
        if self.hwnd.is_none() {
            return crate::guard::desktop_height(self.display);
        }
        self.fullscreen
            .and_then(|s| crate::guard::dimensions(s.hwnd, s.pid, s.monitor).map(|p| p.1 as u32))
            .or_else(|| target.and_then(|w| w.native_height()))
    }
    fn choose_rate(&mut self, native_height: Option<u32>) {
        if self.adaptive {
            let output = if self.height == 0 {
                native_height.unwrap_or(1080)
            } else {
                self.height
            };
            self.mbps = automatic_rate(output, self.fps);
        }
    }
}

pub struct Video {
    pub native_height: Option<u32>,
    pub mbps: u32,
    ring: Arc<Mutex<Ring>>,
    stop: mpsc::Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
    pub fullscreen: Option<Fullscreen>,
}

impl Video {
    pub fn start(ffmpeg: &Path, cfg: Config) -> Result<Self, String> {
        Self::start_internal(ffmpeg, cfg, false)
    }

    pub fn verify_obs(ffmpeg: &Path, cfg: Config) -> Result<Self, String> {
        Self::start_internal(ffmpeg, cfg, true)
    }

    fn start_internal(ffmpeg: &Path, mut cfg: Config, obs_only: bool) -> Result<Self, String> {
        if !(1..=240).contains(&cfg.fps)
            || (!cfg.adaptive && !(1..=500).contains(&cfg.mbps))
            || !(1..=3600).contains(&cfg.seconds)
            || !cfg.height.is_multiple_of(2)
            || cfg.height > 8192
            || (cfg.demo && cfg.hwnd.is_some())
        {
            return Err("Ungültige Aufnahmeparameter.".into());
        }
        if ffmpeg.components().count() > 1 && !ffmpeg.is_file() {
            return Err("FFmpeg wurde nicht gefunden.".into());
        }
        let target = cfg
            .hwnd
            .map(|h| WindowTarget::lookup(h).ok_or(WINDOW_CLOSED))
            .transpose()?;
        let fullscreen = cfg.fullscreen;
        if fullscreen.is_some_and(|f| cfg.demo || cfg.hwnd != Some(f.hwnd) || !f.mapped()) {
            return Err(FOCUS_LOST.into());
        }
        let native_height = cfg.source_height(target);
        cfg.choose_rate(native_height);
        let mbps = cfg.mbps;
        let exe = ffmpeg.to_owned();
        let ring = Arc::new(Mutex::new(Ring::new(&cfg)));
        let shared = ring.clone();
        let (stop, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("video".into())
            .spawn(move || {
                if let Err(message) = supervise(&exe, &cfg, target, &shared, rx, obs_only) {
                    shared.lock().unwrap().error = Some(message);
                }
            })
            .map_err(|e| format!("Aufnahme konnte nicht starten ({e})."))?;
        Ok(Self {
            native_height,
            mbps,
            ring,
            stop,
            worker: Some(worker),
            fullscreen,
        })
    }

    pub fn stats(&self) -> Stats {
        let ring = self.ring.lock().unwrap();
        Stats {
            ready: ring.ready(),
            recovering: ring.recovering
                || (ring.frames > 0 && !ring.ready() && ring.error.is_none()),
            bytes: ring.bytes,
            duration: ring.frames.min(ring.target) as f64 / ring.fps as f64,
            error: ring.error.clone(),
            encoder: ring.encoder.clone(),
        }
    }

    pub fn snapshot(&self, seconds: u32) -> Result<Snapshot, String> {
        if self.fullscreen.is_some_and(|f| !f.mapped()) {
            return Err(FOCUS_LOST.into());
        }
        self.ring.lock().unwrap().snapshot(seconds)
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
struct Gop {
    frames: Vec<Arc<[u8]>>,
    bytes: usize,
}

struct Ring {
    recovering: bool,
    gops: VecDeque<Gop>,
    target: usize,
    frames: usize,
    fps: u32,
    bytes: usize,
    budget: usize,
    end: Option<Instant>,
    encoder: String,
    error: Option<String>,
}

impl Ring {
    fn new(cfg: &Config) -> Self {
        // Leave headroom for VBV variation and a partial extra GOP. Limit
        // payload even if the encoder ignores its bitrate on a difficult scene.
        let nominal = (cfg.seconds as u64 + 2) * cfg.mbps as u64 * 125_000;
        Self {
            recovering: false,
            gops: VecDeque::new(),
            target: (cfg.fps * cfg.seconds) as usize,
            frames: 0,
            fps: cfg.fps,
            bytes: 0,
            budget: (nominal * 3 / 2).clamp(16 << 20, 1536 << 20) as usize,
            end: None,
            encoder: "Startet …".into(),
            error: None,
        }
    }

    fn push(&mut self, data: Arc<[u8]>, idr: bool, timestamp: Instant) {
        if self.recovering {
            // Keep the last good GOPs saveable until the replacement stream
            // produces a complete keyframe. Never mix encoder generations.
            if !idr {
                return;
            }
            self.gops.clear();
            self.frames = 0;
            self.bytes = 0;
            self.end = None;
            self.recovering = false;
        }
        if idr {
            self.gops.push_back(Gop::default());
        }
        let Some(gop) = self.gops.back_mut() else {
            return;
        };
        gop.bytes += data.len();
        self.bytes += data.len();
        self.frames += 1;
        self.end = Some(timestamp);
        gop.frames.push(data);
        while let Some(first) = self.gops.front() {
            if self.bytes <= self.budget && self.frames - first.frames.len() < self.target {
                break;
            }
            self.frames -= first.frames.len();
            self.bytes -= first.bytes;
            self.gops.pop_front();
        }
    }

    fn ready(&self) -> bool {
        self.error.is_none() && self.frames > 0 && self.end.is_some_and(|t| t.elapsed() <= MAX_AGE)
    }

    fn snapshot(&self, seconds: u32) -> Result<Snapshot, String> {
        if let Some(err) = &self.error {
            return Err(err.clone());
        }
        let end = self.end.ok_or("Der Videopuffer wird noch gefüllt.")?;
        if seconds == 0 || !self.ready() {
            return Err("Noch kein aktuelles Bild verfügbar.".into());
        }
        let wanted = (seconds as usize)
            .saturating_mul(self.fps as usize)
            .min(self.target);
        let mut start = self.gops.len();
        let mut count = 0;
        // Do not discard the newest frames to round the duration. Include the
        // preceding IDR so playback works with stream-copy and no re-encoding.
        while count < wanted && start != 0 {
            start -= 1;
            count += self.gops[start].frames.len();
        }
        let mut frames = Vec::with_capacity(count);
        for group in self.gops.range(start..) {
            frames.extend(group.frames.iter().cloned());
        }
        Ok(Snapshot {
            seconds: count as f64 / self.fps as f64,
            end,
            fps: self.fps,
            frames,
        })
    }
}

// Each AU starts with an Access Unit Delimiter, inserted by FFmpeg. Scan
// incrementally, allowing both Annex B prefixes to straddle pipe reads.
#[derive(Default)]
struct AnnexB {
    buf: Vec<u8>,
    scanned: usize,
    picture: bool,
    idr: bool,
    stamp: Option<Instant>,
    headers: Vec<u8>,
}

impl AnnexB {
    fn read(
        &mut self,
        chunk: &[u8],
        mut emit: impl FnMut(Arc<[u8]>, bool, Instant),
    ) -> io::Result<()> {
        self.buf.extend_from_slice(chunk);
        let mut start = 0;
        let mut i = self.scanned.max(2);
        while i + 1 < self.buf.len() {
            if self.buf[i] == 1 && self.buf[i - 1] == 0 && self.buf[i - 2] == 0 {
                match self.buf[i + 1] & 31 {
                    9 => {
                        let prefix = i - 2 - usize::from(i > 2 && self.buf[i - 3] == 0);
                        let now = Instant::now();
                        if self.picture {
                            let frame = &self.buf[start..prefix];
                            let data = if self.idr {
                                complete_keyframe(frame, &mut self.headers)?
                            } else {
                                Arc::from(frame)
                            };
                            emit(data, self.idr, self.stamp.unwrap_or(now));
                        }
                        self.stamp = Some(now);
                        self.picture = false;
                        self.idr = false;
                        start = prefix;
                    }
                    5 => {
                        self.idr = true;
                        self.picture = true;
                    }
                    1 => self.picture = true,
                    _ => {}
                }
            }
            i += 1;
        }
        if start > 0 {
            self.buf.drain(..start);
        }
        self.scanned = i - start;
        if self.buf.len() > 16 << 20 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Ungültiger H.264-Datenstrom.",
            ));
        }
        Ok(())
    }
}

// Some encoders only supply SPS/PPS at startup. Copy their latest parameter
// sets after the AUD for every IDR that lacks them, so each GOP is standalone.
fn complete_keyframe(frame: &[u8], headers: &mut Vec<u8>) -> io::Result<Arc<[u8]>> {
    let mut sps = None;
    let mut pps = false;
    let mut after_aud = None;
    for (i, w) in frame.windows(4).enumerate() {
        if w[..3] != [0, 0, 1] {
            continue;
        }
        let prefix = i - usize::from(i > 0 && frame[i - 1] == 0);
        match w[3] & 31 {
            9 => continue,
            7 => sps = Some(prefix),
            8 => pps = true,
            _ => {}
        }
        after_aud.get_or_insert(prefix);
        if pps && w[3] & 31 != 8 {
            if let Some(pos) = sps {
                headers.clear();
                headers.extend_from_slice(&frame[pos..prefix]);
                return Ok(Arc::from(frame));
            }
        }
        if w[3] & 31 == 5 {
            break;
        }
    }
    if headers.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Keine H.264-Parameter gefunden.",
        ));
    }
    let cut = after_aud.unwrap_or(0);
    let mut out = Vec::with_capacity(frame.len() + headers.len());
    out.extend_from_slice(&frame[..cut]);
    out.extend_from_slice(headers);
    out.extend_from_slice(&frame[cut..]);
    Ok(Arc::from(out))
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Raw,
    Dx,
    Download,
    Gdi,
    Demo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Input {
    ObsGame,
    Standard,
    Window,
    MonitorWgc,
    MonitorDda,
}

#[derive(Clone, Copy)]
struct Pipeline {
    input: Input,
    source: Source,
    codec: &'static str,
    title: &'static str,
}

fn pipelines(cfg: &Config) -> Vec<Pipeline> {
    if cfg.demo {
        return vec![Pipeline {
            input: Input::Standard,
            source: Source::Demo,
            codec: "libx264",
            title: "Testbild · x264",
        }];
    }

    let mut list = Vec::new();
    let mut add = |source, codec, title| {
        list.push(Pipeline {
            input: Input::Standard,
            source,
            codec,
            title,
        })
    };
    add(Source::Dx, "h264_nvenc", "NVENC · Direct3D");
    // Not every D3D11 driver accepts video-processor output textures. Scaling
    // in system memory still leaves H.264 compression on NVENC.
    if cfg.hwnd.is_some() {
        add(
            Source::Download,
            "h264_nvenc",
            if cfg.fullscreen.is_some() {
                "NVENC · DXGI"
            } else {
                "NVENC · WGC"
            },
        );
    } else if cfg.height != 0 {
        add(Source::Download, "h264_nvenc", "NVENC · CPU-Skalierung");
    }
    add(Source::Dx, "h264_amf", "AMD AMF · Direct3D");
    add(Source::Download, "h264_amf", "AMD AMF");
    add(Source::Download, "h264_qsv", "Intel Quick Sync");
    add(Source::Download, "libx264", "CPU · x264");
    // gdigrab's desktop covers the full virtual desktop. Never silently
    // include another screen if the user requested just one.
    #[cfg(windows)]
    if cfg.hwnd.is_none() && cfg.display == 0 && single_monitor() {
        add(Source::Gdi, "h264_nvenc", "NVENC · GDI");
        add(Source::Gdi, "libx264", "CPU · GDI");
    }
    if let Some(scope) = cfg.fullscreen {
        // Prefer a game-only stream. Monitor readers are restricted to the
        // same verified fullscreen surface and never widen to virtual GDI.
        return [Input::Window, Input::MonitorWgc, Input::MonitorDda]
            .into_iter()
            .filter(|input| *input != Input::Window || scope.window_first)
            .flat_map(|input| {
                list.iter()
                    .copied()
                    .filter(|p| p.source != Source::Gdi)
                    .map(move |p| Pipeline { input, ..p })
            })
            .collect();
    }
    list
}

// Capture errors occur before the encoder. Reconnect once after a mode
// transition, then switch reader instead of cycling unrelated codecs.
#[derive(Default)]
struct Recovery {
    retried: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Reopen,
    NextReader,
    NextEncoder,
}

impl Recovery {
    fn after_exit(&mut self, log: &str, timed_out: bool, was_stable: bool) -> Action {
        if was_stable {
            self.retried = false;
        }
        let input_error = [
            "ReleaseFrame failed",
            "AcquireNextFrame",
            "DXGI_ERROR_ACCESS_LOST",
            "Output parameters changed",
            "Error opening input",
            "Failed to create capture",
            "Failed to duplicate output",
            "DuplicateOutput failed",
        ]
        .iter()
        .any(|key| log.contains(key));
        if (input_error || was_stable) && !self.retried {
            self.retried = true;
            return Action::Reopen;
        }
        if input_error || timed_out || was_stable {
            self.retried = false;
            return Action::NextReader;
        }
        Action::NextEncoder
    }
}

#[cfg(windows)]
fn single_monitor() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    // SAFETY: SM_CMONITORS takes no pointers or thread-affine resources.
    unsafe { GetSystemMetrics(80) == 1 }
}

fn command(path: &Path, cfg: &Config, pipeline: Pipeline, size: (i32, i32)) -> Command {
    let mut cmd = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let fps = cfg.fps.to_string();
    let cursor = if cfg.cursor { "1" } else { "0" };
    let use_wgc = matches!(pipeline.input, Input::MonitorWgc | Input::Window)
        || (cfg.hwnd.is_some() && cfg.fullscreen.is_none());
    let height = if use_wgc { 0 } else { cfg.height };
    let rate = format!("{}M", cfg.mbps);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-filter_threads",
            "4",
        ]);
    if cfg.fullscreen.is_some() {
        // The input is an explicit lavfi video stream, and the output clock
        // is fixed below. Do not spend the fullscreen transition probing FPS.
        cmd.args(["-fpsprobesize", "0", "-probesize", "32"]);
    }
    if use_wgc {
        // WGC consumes the actual HMONITOR. Its monitor_idx numbering is
        // unrelated to DXGI output indices. Never pass both selectors.
        let selector = match cfg
            .fullscreen
            .filter(|_| pipeline.input == Input::MonitorWgc)
        {
            Some(scope) => format!("hmonitor={}", scope.monitor),
            None => format!("hwnd={}", cfg.hwnd.expect("validated window target")),
        };
        let (w, h) = size;
        cmd.args(["-f", "lavfi", "-i"]).arg(format!(
            "gfxcapture={selector}:capture_cursor={cursor}:capture_border=0:max_framerate={fps}:width={w}:height={h}:resize_mode=scale_aspect"
        ));
    } else {
        match pipeline.source {
            Source::Raw => {
                cmd.args([
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "nv12",
                    "-video_size",
                    &format!("{}x{}", size.0, size.1),
                    "-framerate",
                    &fps,
                    "-i",
                    "pipe:0",
                ]);
            }
            Source::Dx | Source::Download => {
                cmd.args(["-f", "lavfi", "-i"]).arg(format!(
                    "ddagrab=output_idx={}:framerate={fps}:draw_mouse={cursor}:dup_frames=1",
                    cfg.fullscreen.map_or(cfg.display, |guard| guard.output)
                ));
            }
            Source::Gdi => {
                cmd.args([
                    "-f",
                    "gdigrab",
                    "-framerate",
                    &fps,
                    "-draw_mouse",
                    cursor,
                    "-i",
                    "desktop",
                ]);
            }
            Source::Demo => {
                cmd.args(["-f", "lavfi", "-i"])
                    .arg(format!("testsrc2=size=1280x720:rate={fps},realtime"));
            }
        }
    }
    if pipeline.source == Source::Dx {
        if height > 0 {
            cmd.arg("-vf").arg(format!(
                "scale_d3d11=width=trunc(iw*{height}/ih/2)*2:height={height}:format=nv12"
            ));
        }
    } else {
        let mut filters = String::new();
        if pipeline.source == Source::Download {
            filters.push_str("hwdownload,format=bgra,");
        }
        if height > 0 {
            filters.push_str(&format!("scale=-2:{height}:flags=fast_bilinear,"));
        } else {
            filters.push_str("crop=trunc(iw/2)*2:trunc(ih/2)*2,");
        }
        filters.push_str(if pipeline.codec == "libx264" {
            "format=yuv420p"
        } else {
            "format=nv12"
        });
        cmd.arg("-vf").arg(filters);
    }
    cmd.args(["-an", "-c:v", pipeline.codec]);
    match pipeline.codec {
        "h264_nvenc" => {
            if cfg.adaptive {
                cmd.args(["-preset", "p4", "-tune", "ll", "-rc", "vbr", "-cq", "19"]);
            } else {
                cmd.args(["-preset", "p3", "-tune", "ll", "-rc", "cbr"]);
            }
            cmd.args([
                "-delay",
                "0",
                "-zerolatency",
                "1",
                "-rc-lookahead",
                "0",
                "-forced-idr",
                "1",
            ]);
        }
        "h264_amf" => {
            cmd.args([
                "-usage",
                "lowlatency",
                "-quality",
                "speed",
                "-rc",
                "cbr",
                "-async_depth",
                "1",
                "-header_spacing",
                &fps,
            ]);
        }
        "h264_qsv" => {
            cmd.args([
                "-preset",
                "veryfast",
                "-async_depth",
                "1",
                "-idr_interval",
                "0",
            ]);
        }
        _ => {
            cmd.args([
                "-preset",
                "ultrafast",
                "-tune",
                "zerolatency",
                "-threads:v",
                "4",
                "-x264-params",
                "repeat-headers=1:scenecut=0",
            ]);
        }
    }
    // Constant frame rate and no B frames let the muxer reconstruct timestamps
    // deterministically from the frame index in an arbitrary snapshot.
    cmd.args([
        "-g",
        &fps,
        "-bf",
        "0",
        "-b:v",
        &rate,
        "-maxrate",
        &rate,
        "-bufsize",
        &rate,
        "-r",
        &fps,
        "-fps_mode",
        "cfr",
        "-bsf:v",
        "h264_metadata=aud=insert",
        "-flush_packets",
        "1",
        "-f",
        "h264",
        "pipe:1",
    ]);
    cmd
}

struct Recorder(Child);

impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn read_video(
    mut pipe: impl Read,
    ring: Arc<Mutex<Ring>>,
    guard: Option<Fullscreen>,
) -> io::Result<()> {
    let mut chunk = [0; 65536];
    let mut parser = AnnexB::default();
    loop {
        let n = pipe.read(&mut chunk)?;
        if n == 0 {
            return Ok(());
        }
        let mut lost = false;
        parser.read(&chunk[..n], |frame, idr, stamp| {
            if lost || guard.is_some_and(|f| !f.valid()) {
                lost = true;
                return;
            }
            ring.lock().unwrap().push(frame, idr, stamp);
        })?;
        if lost {
            let mut r = ring.lock().unwrap();
            r.gops.clear();
            r.bytes = 0;
            r.frames = 0;
            r.end = None;
            r.error = Some(FOCUS_LOST.into());
            return Ok(());
        }
    }
}

fn errors(mut pipe: impl Read) -> String {
    // Drain stderr for the process's entire lifetime even on noisy drivers.
    let mut sample = [0; 2048];
    let mut written = 0;
    while written < sample.len() {
        match pipe.read(&mut sample[written..]) {
            Ok(0) | Err(_) => break,
            Ok(n) => written += n,
        }
    }
    let _ = io::copy(&mut pipe, &mut io::sink());
    String::from_utf8_lossy(&sample[..written])
        .trim()
        .to_owned()
}

fn routes(cfg: &Config, obs: bool, obs_only: bool) -> Vec<Pipeline> {
    let mut modes = Vec::new();
    if obs
        && !cfg.demo
        && cfg
            .fullscreen
            .is_some_and(|s| !s.window_first && cfg.hwnd == Some(s.hwnd))
    {
        for codec in ["h264_nvenc", "libx264"] {
            modes.push(Pipeline {
                input: Input::ObsGame,
                source: Source::Raw,
                codec,
                title: "OBS",
            });
        }
    }
    if !obs_only {
        modes.extend(pipelines(cfg));
    }
    modes
}

fn supervise(
    path: &Path,
    cfg: &Config,
    target: Option<WindowTarget>,
    shared: &Arc<Mutex<Ring>>,
    stop: mpsc::Receiver<()>,
    obs_only: bool,
) -> Result<(), String> {
    let native = cfg.fullscreen.and_then(crate::game_capture::plan);
    let modes = routes(cfg, native.is_some(), obs_only);
    if modes.is_empty() {
        return Err("OBS game source unavailable".into());
    }
    let size = target
        .map(|window| window.size(cfg.height))
        .transpose()?
        .unwrap_or((0, 0));
    let mut index = 0;
    let mut last_error = String::new();
    let mut recovery = Recovery::default();
    let mut failures = 0u32;
    let trace = std::env::var_os("RIFT_CAPTURE_DIAGNOSTICS").is_some();
    while let Some(&mode) = modes.get(index) {
        if stop.try_recv().is_ok() {
            return Ok(());
        }
        if target.is_some_and(|window| !window.alive()) {
            return Err(WINDOW_CLOSED.into());
        }
        // Recheck adapter/output mapping before every encoder launch, including retries.
        if cfg.fullscreen.is_some_and(|guard| !guard.mapped()) {
            return Err(FOCUS_LOST.into());
        }
        let label = match mode.input {
            Input::ObsGame => format!("OBS · {}", mode.codec),
            Input::Window => format!("Window · {}", mode.codec),
            Input::MonitorWgc => format!("WGC · {}", mode.codec),
            Input::MonitorDda => format!("DXGI · {}", mode.codec),
            Input::Standard => mode.title.into(),
        };
        {
            let mut r = shared.lock().unwrap();
            if cfg.fullscreen.is_none() || !r.ready() {
                *r = Ring::new(cfg);
            }
            r.recovering = failures > 0;
            r.encoder = label;
        }
        let started = Instant::now();
        let direct = mode.input == Input::ObsGame;
        let mut cmd = command(path, cfg, mode, if direct { native.unwrap() } else { size });
        let worker = if direct {
            match crate::game_capture::Worker::start(
                cfg.fullscreen.unwrap(),
                native.unwrap(),
                cfg.fps,
                cfg.cursor,
                trace,
                &mut cmd,
            ) {
                Ok(w) => Some(w),
                Err(e) => {
                    if trace {
                        let _ = writeln!(io::stderr(), "OBS provider: {e}");
                    }
                    while modes.get(index).is_some_and(|p| p.input == Input::ObsGame) {
                        index += 1;
                    }
                    continue;
                }
            }
        } else {
            None
        };
        let mut child = Recorder(
            cmd.spawn()
                .map_err(|e| format!("FFmpeg konnte nicht starten ({e})."))?,
        );
        drop(cmd);
        if trace {
            let _ = writeln!(
                io::stderr(),
                "start {:?} {} pid={} retry={}",
                mode.input,
                mode.codec,
                child.0.id(),
                failures
            );
        }
        let out = child.0.stdout.take().unwrap();
        let err = child.0.stderr.take().unwrap();
        let ring = shared.clone();
        let scope = cfg.fullscreen;
        let reader = thread::spawn(move || read_video(out, ring, scope));
        let logger = thread::spawn(move || errors(err));
        let mut quitting = false;
        let mut lost = false;
        let mut timed_out = false;
        let poll = if cfg.fullscreen.is_some() { 10 } else { 100 };
        loop {
            if cfg.fullscreen.is_some_and(|guard| !guard.valid()) {
                lost = true;
                break;
            }
            if !matches!(
                stop.recv_timeout(Duration::from_millis(poll)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                quitting = true;
                break;
            }
            if target.is_some_and(|window| !window.alive())
                || reader.is_finished()
                || !matches!(child.0.try_wait(), Ok(None))
            {
                break;
            }
            let end = shared.lock().unwrap().end.filter(|t| *t >= started);
            let limit = match (mode.input, end.is_some(), recovery.retried) {
                (Input::ObsGame, false, _) => Duration::from_secs(8),
                (Input::Window, false, _) => Duration::from_secs(2),
                (Input::MonitorWgc, false, true) => Duration::from_secs(6),
                (Input::MonitorWgc | Input::MonitorDda, false, _) => Duration::from_secs(3),
                (_, true, _) if scope.is_some() => Duration::from_millis(2200),
                _ => Duration::from_secs(5),
            };
            if end.unwrap_or(started).elapsed() > limit {
                timed_out = true;
                break;
            }
        }
        let exit_code = child
            .0
            .try_wait()
            .ok()
            .flatten()
            .and_then(|status| status.code());
        drop(child);
        drop(worker);
        let result = reader.join();
        let log = logger.join().unwrap_or_default();
        if trace {
            let ring = shared.lock().unwrap();
            let _=writeln!(io::stderr(),"stop {:?} {} ms={} exit={exit_code:?} frames={} bytes={} timeout={timed_out} lost={lost} quit={quitting} parser={result:?} stderr={}",mode.input,mode.codec,started.elapsed().as_millis(),ring.frames,ring.bytes,log.chars().take(650).collect::<String>());
        }
        if lost
            || cfg.fullscreen.is_some_and(|guard| !guard.valid())
            || shared.lock().unwrap().error.as_deref() == Some(FOCUS_LOST)
        {
            let mut ring = shared.lock().unwrap();
            *ring = Ring::new(cfg);
            ring.error = Some(FOCUS_LOST.into());
            return Err(FOCUS_LOST.into());
        }
        if quitting {
            return Ok(());
        }
        if target.is_some_and(|window| !window.alive()) {
            return Err(WINDOW_CLOSED.into());
        }
        if let Some(scope) = cfg.fullscreen {
            let stable = {
                let mut ring = shared.lock().unwrap();
                let active = !ring.recovering && ring.frames > cfg.fps as usize * 3;
                ring.recovering = true;
                active
            };
            failures = failures.saturating_add(1);
            // After a fullscreen transition the compositor may still be rebuilding
            // its surface. Give WGC one fresh connection before resorting to DDA.
            let action = if direct && !stable && !log.contains("nvenc") && !log.contains("encoder")
            {
                Action::NextReader
            } else if mode.input == Input::MonitorWgc && timed_out && !stable && !recovery.retried {
                recovery.retried = true;
                Action::Reopen
            } else {
                recovery.after_exit(&log, timed_out, stable)
            };
            let reason = if !matches!(result, Ok(Ok(()))) {
                "H264"
            } else if timed_out {
                "TIMEOUT"
            } else if log.contains("ReleaseFrame") || log.contains("AcquireNextFrame") {
                "DDA"
            } else if log.contains("Error opening input") {
                "INPUT"
            } else if log.contains("encoder") || log.contains("nvenc") {
                "ENCODER"
            } else {
                "STREAM"
            };
            let _ = std::fmt::Write::write_fmt(
                &mut last_error,
                format_args!(" {:?}/{reason}", mode.input),
            );
            if last_error.len() > 160 {
                last_error.drain(..last_error.len() - 120);
            }
            match action {
                Action::Reopen => {}
                Action::NextReader => {
                    while modes.get(index).is_some_and(|p| p.input == mode.input) {
                        index += 1;
                    }
                }
                Action::NextEncoder => index += 1,
            }
            if modes.get(index).is_some_and(|p| p.input != mode.input) {
                recovery = Recovery::default();
            }
            if action != Action::NextEncoder && index < modes.len() {
                let waits = if timed_out && mode.input == Input::MonitorWgc {
                    30
                } else {
                    15
                };
                for _ in 0..waits {
                    if !scope.valid() {
                        return Err(FOCUS_LOST.into());
                    }
                    if !matches!(
                        stop.recv_timeout(Duration::from_millis(20)),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ) {
                        return Ok(());
                    }
                }
            }
            continue;
        }
        last_error = match result {
            Ok(Err(e)) => e.to_string(),
            _ => log
                .lines()
                .next()
                .unwrap_or("Kein aktuelles Videobild.")
                .chars()
                .take(240)
                .collect(),
        };
        // A working device can disappear during a display mode change. Retry
        // its original path once available, without mixing old and new frames.
        if shared.lock().unwrap().frames > cfg.fps as usize * 3 {
            continue;
        }
        index += 1;
        if log.contains("Error opening input") {
            while index < modes.len() && modes[index].source != Source::Gdi {
                index += 1;
            }
        }
    }
    if cfg.fullscreen.is_some() {
        Err(format!("{FULLSCREEN_FAILED}{last_error}"))
    } else if target.is_some() {
        Err(format!("{WINDOW_FAILED} {last_error}"))
    } else {
        Err(format!(
            "Bildschirmaufnahme fehlgeschlagen. Prüfe Monitor und Treiber. {last_error}"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_recording_rate_matches_output_and_preserves_manual_rate() {
        assert_eq!(automatic_rate(1080, 30), 6);
        assert_eq!(automatic_rate(1080, 60), 8);
        assert_eq!(automatic_rate(1080, 120), 12);
        assert_eq!(automatic_rate(1440, 60), 14);
        assert_eq!(automatic_rate(2160, 60), 25);
        let mut cfg = Config {
            hwnd: None,
            fullscreen: None,
            display: 0,
            height: 1080,
            fps: 30,
            seconds: 120,
            demo: false,
            cursor: true,
            mbps: 0,
            adaptive: true,
        };
        cfg.choose_rate(None);
        assert_eq!(cfg.mbps, 6);
        let pipe = Pipeline {
            codec: "h264_nvenc",
            input: Input::ObsGame,
            source: Source::Raw,
            title: "OBS",
        };
        let args = |c: &Config| {
            command(Path::new("ffmpeg.exe"), c, pipe, (1920, 1080))
                .get_args()
                .map(|s| s.to_string_lossy().to_string())
                .collect::<Vec<_>>()
        };
        let auto = args(&cfg);
        for pair in [
            ["-rc", "vbr"],
            ["-cq", "19"],
            ["-maxrate", "6M"],
            ["-b:v", "6M"],
            ["-g", "30"],
            ["-bf", "0"],
        ] {
            assert!(auto.windows(2).any(|p| p == pair));
        }
        cfg.choose_rate(Some(2160));
        assert_eq!(cfg.mbps, 6);
        cfg.height = 0;
        cfg.choose_rate(Some(2160));
        assert_eq!(cfg.mbps, 18);
        cfg.choose_rate(Some(720));
        assert_eq!(cfg.mbps, 3);
        cfg.adaptive = false;
        cfg.mbps = 18;
        cfg.choose_rate(None);
        assert_eq!(cfg.mbps, 18);
        assert!(args(&cfg).windows(2).any(|p| p == ["-rc", "cbr"]));
    }
    #[test]
    #[ignore = "Two minutes of testsrc2 via NVENC. Requires compatible NVIDIA hardware"]
    fn size_test_1080p30_nvenc() {
        let tool = crate::mux::locate().unwrap();
        let mut cfg = Config {
            hwnd: None,
            fullscreen: None,
            display: 0,
            height: 0,
            fps: 30,
            seconds: 120,
            demo: false,
            cursor: false,
            mbps: 0,
            adaptive: true,
        };
        cfg.choose_rate(Some(1080));
        assert_eq!(cfg.mbps, 6);
        let ring = Arc::new(Mutex::new(Ring::new(&cfg)));
        // A generated NV12 feed uses exactly the same raw input, encoder
        // arguments, parser, GOP retention and MP4 muxer as game capture.
        let mut source = Recorder(
            Command::new(&tool)
                .args([
                    "-nostdin",
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=s=1920x1080:r=30:duration=120.2",
                    "-filter_threads",
                    "2",
                    "-threads",
                    "2",
                    "-pix_fmt",
                    "nv12",
                    "-f",
                    "rawvideo",
                    "pipe:1",
                ])
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mode = Pipeline {
            codec: "h264_nvenc",
            input: Input::ObsGame,
            source: Source::Raw,
            title: "OBS",
        };
        let mut encoder = Recorder(
            command(&tool, &cfg, mode, (1920, 1080))
                .stdin(source.0.stdout.take().unwrap())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap(),
        );
        read_video(encoder.0.stdout.take().unwrap(), ring.clone(), None).unwrap();
        assert!(encoder.0.wait().unwrap().success());
        assert!(source.0.wait().unwrap().success());
        let snap = ring.lock().unwrap().snapshot(120).unwrap();
        assert!((120.0..121.0).contains(&snap.seconds));
        let path = std::env::current_dir()
            .unwrap()
            .join("../../work")
            .join(format!("size-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        let mut tracks = Vec::new();
        for (freq, name) in [(321, "Game"), (451, "Chat"), (612, "Mic")] {
            let file = path.join(format!("{name}.wav"));
            assert!(Command::new(&tool)
                .args([
                    "-nostdin",
                    "-v",
                    "error",
                    "-n",
                    "-f",
                    "lavfi",
                    "-i",
                    &format!("sine=f={freq}:r=48000:d={}", snap.seconds),
                    "-ac",
                    "2"
                ])
                .arg(&file)
                .status()
                .unwrap()
                .success());
            tracks.push((file, name.to_owned(), 100));
        }
        let dest = path.join(crate::mux::filename(false));
        crate::mux::mux(&tool, &dest, snap, &tracks, true).unwrap();
        let list = crate::library::scan(&path, &tool);
        let record = list
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["file"] == dest.file_name().unwrap().to_string_lossy().as_ref())
            .unwrap();
        println!("auto synthetic {record}");
        assert_eq!(record["tracks"], 4);
        assert_eq!(record["height"], 1080);
        assert_eq!(record["width"], 1920);
        assert_eq!(record["fps"], 30.);
        assert!(record["bytes"].as_u64().unwrap() < 102_000_000);
    }

    #[test]
    fn window_never_falls_back_to_display_capture() {
        let mut cfg = Config {
            display: 0,
            hwnd: Some(42),
            fullscreen: None,
            height: 720,
            fps: 60,
            seconds: 15,
            mbps: 8,
            adaptive: false,
            demo: false,
            cursor: false,
        };
        let modes = pipelines(&cfg);
        assert!(modes.iter().any(|mode| mode.codec == "libx264"));
        for mode in modes {
            let cmd = command(Path::new("ffmpeg.exe"), &cfg, mode, (1280, 720));
            let args: Vec<_> = cmd.get_args().map(|arg| arg.to_string_lossy()).collect();
            assert!(args
                .iter()
                .any(|arg| arg.starts_with("gfxcapture=hwnd=42:")));
            assert!(!args.iter().any(|arg| arg.contains("ddagrab")
                || arg.contains("gdigrab")
                || arg.contains("desktop")));
        }
        cfg.hwnd = Some(0);
        assert!(Video::start(Path::new("ffmpeg.exe"), cfg).is_err());
    }

    #[test]
    fn obs_first_for_verified_game_only_and_no_monitor_in_verification() {
        let mut cfg = Config {
            hwnd: Some(42),
            display: 0,
            fullscreen: Some(Fullscreen {
                hwnd: 42,
                pid: 1,
                monitor: 54321,
                output: 1,
                window_first: false,
            }),
            height: 720,
            fps: 60,
            seconds: 30,
            mbps: 18,
            adaptive: false,
            demo: false,
            cursor: false,
        };
        let plan = routes(&cfg, true, false);
        assert_eq!(plan[0].input, Input::ObsGame);
        assert_eq!(plan[2].input, Input::MonitorWgc);
        let check = routes(&cfg, true, true);
        assert_eq!(check.len(), 2);
        for mode in check {
            let cmd = command(Path::new("ffmpeg.exe"), &cfg, mode, (1920, 1080));
            let args: Vec<_> = cmd.get_args().map(|arg| arg.to_string_lossy()).collect();
            for expected in ["rawvideo", "nv12", "1920x1080", "pipe:0", "-an"] {
                assert!(args.iter().any(|a| a == expected));
            }
            assert!(args.iter().any(|a| a.starts_with("scale=-2:720")));
            assert!(!args
                .iter()
                .any(|a| a.contains("grab") || a.contains("gfxcapture") || a.contains("desktop")));
        }
        assert!(routes(&cfg, false, true).is_empty());
        assert_eq!(routes(&cfg, false, false)[0].input, Input::MonitorWgc);
        cfg.fullscreen.as_mut().unwrap().window_first = true;
        assert!(routes(&cfg, true, true).is_empty());
        assert_eq!(routes(&cfg, true, false)[0].input, Input::Window);
        cfg.fullscreen = None;
        assert!(routes(&cfg, true, true).is_empty());
    }

    #[test]
    fn guarded_capture_uses_only_the_matched_output_and_rejects_stale_handles() {
        let cfg = Config {
            hwnd: Some(42),
            display: 0,
            fullscreen: Some(Fullscreen {
                hwnd: 42,
                pid: 0,
                monitor: 12345,
                output: 1,
                window_first: false,
            }),
            height: 0,
            fps: 60,
            seconds: 30,
            mbps: 18,
            adaptive: false,
            demo: false,
            cursor: true,
        };
        let plan = pipelines(&cfg);
        assert_eq!(plan[0].input, Input::MonitorWgc);
        assert!(plan.iter().any(|p| p.input == Input::MonitorDda));
        for mode in plan {
            let cmd = command(Path::new("ffmpeg.exe"), &cfg, mode, (1920, 1080));
            let args: Vec<_> = cmd.get_args().map(|arg| arg.to_string_lossy()).collect();
            let prefix = match mode.input {
                Input::MonitorDda => "ddagrab=output_idx=1:",
                Input::MonitorWgc => "gfxcapture=hmonitor=12345:",
                Input::ObsGame | Input::Standard | Input::Window => panic!("unguarded input"),
            };
            assert!(args.iter().any(|a| a.starts_with(prefix)));
            assert!(!args.iter().any(|a| a.contains("gdigrab")
                || a.contains("desktop")
                || a.contains("hwnd=")
                || a.contains("monitor_idx=")));
        }
        assert!(Video::start(Path::new("ffmpeg.exe"), cfg).is_err());
    }

    #[test]
    fn automatic_fullscreen_prefers_the_window_then_the_same_monitor() {
        let cfg = Config {
            hwnd: Some(42),
            fullscreen: Some(Fullscreen {
                hwnd: 42,
                pid: 1,
                monitor: 54321,
                output: 2,
                window_first: true,
            }),
            display: 0,
            height: 720,
            fps: 60,
            seconds: 30,
            mbps: 18,
            adaptive: false,
            demo: false,
            cursor: true,
        };
        let mut inputs = Vec::new();
        for p in pipelines(&cfg) {
            let cmd = command(Path::new("ffmpeg.exe"), &cfg, p, (1280, 720));
            let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
            let want = match p.input {
                Input::Window => "gfxcapture=hwnd=42:",
                Input::MonitorWgc => "gfxcapture=hmonitor=54321:",
                Input::MonitorDda => "ddagrab=output_idx=2:",
                _ => panic!("unscoped reader"),
            };
            assert!(args.iter().any(|a| a.starts_with(want)));
            assert!(!args
                .iter()
                .any(|a| a.contains("desktop") || a.contains("gdigrab")));
            inputs.push(p.input);
        }
        inputs.dedup();
        assert_eq!(
            inputs,
            [Input::Window, Input::MonitorWgc, Input::MonitorDda]
        );
    }

    #[test]
    fn release_failure_reopens_the_reader_without_an_encoder_loop() {
        let msg = "[Parsed_ddagrab_0 @ 00000260db77c100] DDA ReleaseFrame failed!";
        let mut state = Recovery::default();
        assert_eq!(state.after_exit(msg, false, false), Action::Reopen);
        assert_eq!(state.after_exit(msg, false, false), Action::NextReader);
        assert_eq!(state.after_exit(msg, false, true), Action::Reopen);
        assert_eq!(state.after_exit(msg, false, true), Action::Reopen);
        assert_eq!(state.after_exit(msg, false, false), Action::NextReader);
    }

    #[test]
    fn monitor_timeout_skips_codecs_but_encoder_failure_does_not() {
        let mut state = Recovery::default();
        assert_eq!(state.after_exit("", true, false), Action::NextReader);
        assert_eq!(
            state.after_exit("No NVENC device", false, false),
            Action::NextEncoder
        );
        assert_eq!(
            state.after_exit("Error opening input", false, false),
            Action::Reopen
        );
        assert_eq!(
            state.after_exit("Error opening input", false, false),
            Action::NextReader
        );
    }

    #[test]
    fn reconnect_keeps_only_recent_frames_until_a_new_idr() {
        let cfg = Config {
            hwnd: None,
            fullscreen: None,
            display: 0,
            height: 720,
            fps: 30,
            seconds: 30,
            mbps: 18,
            adaptive: false,
            demo: true,
            cursor: false,
        };
        let mut ring = Ring::new(&cfg);
        ring.push(Arc::from([1]), true, Instant::now());
        ring.recovering = true;
        ring.push(Arc::from([2]), false, Instant::now());
        assert_eq!(ring.snapshot(30).unwrap().frames.len(), 1);
        assert!(ring.ready());
        ring.end = Some(Instant::now() - Duration::from_secs(3));
        assert!(!ring.ready());
        assert!(ring.snapshot(30).is_err());
        ring.push(Arc::from([3]), true, Instant::now());
        assert!(ring.ready());
        assert!(!ring.recovering);
        let mut bytes = Vec::new();
        ring.snapshot(30).unwrap().write_to(&mut bytes).unwrap();
        assert_eq!(bytes, [3]);
    }

    #[test]
    fn fragmented_access_units_remain_independently_decodable() {
        let aud = &[0, 0, 0, 1, 9, 0xf0][..];
        let headers = &[0, 0, 0, 1, 0x67, 1, 0, 0, 0, 1, 0x68, 2][..];
        let idr = &[0, 0, 1, 0x65, 3][..];
        // Two slices belong to one picture, even across a pipe boundary.
        let predicted = &[0, 0, 1, 0x41, 4, 0, 0, 1, 0x41, 5][..];
        let stream = [aud, headers, idr, aud, predicted, aud, idr, aud].concat();
        for chunk in 1..=stream.len() {
            let mut parser = AnnexB::default();
            let mut frames = vec![];
            for bytes in stream.chunks(chunk) {
                parser
                    .read(bytes, |data, key, _| frames.push((data, key)))
                    .unwrap();
            }
            assert_eq!(frames.len(), 3);
            assert!(frames[0].1 && !frames[1].1 && frames[2].1);
            assert_eq!(&*frames[0].0, [aud, headers, idr].concat());
            assert_eq!(&*frames[1].0, [aud, predicted].concat());
            assert_eq!(frames[2], frames[0]);
        }
    }

    #[test]
    fn save_outlives_eviction_without_blocking_new_frames() {
        let cfg = Config {
            display: 0,
            hwnd: None,
            fullscreen: None,
            height: 720,
            fps: 2,
            seconds: 2,
            mbps: 1,
            adaptive: false,
            demo: true,
            cursor: false,
        };
        let mut ring = Ring::new(&cfg);
        assert!(ring.snapshot(2).is_err());
        for i in 0u8..5 {
            ring.push(Arc::from([i]), i % 2 == 0, Instant::now());
        }
        let snap = ring.snapshot(2).unwrap();
        for i in 5u8..12 {
            ring.push(Arc::from([i]), i % 2 == 0, Instant::now());
        }
        assert_eq!((ring.frames, ring.bytes), (4, 4));
        let mut data = vec![];
        snap.write_to(&mut data).unwrap();
        assert_eq!(data, [0, 1, 2, 3, 4]);
        data.clear();
        ring.snapshot(1).unwrap().write_to(&mut data).unwrap();
        assert_eq!(data, [10, 11]);
        ring.budget = 3;
        ring.push(Arc::from([12]), true, Instant::now());
        assert_eq!((ring.frames, ring.bytes), (3, 3));
    }
}
