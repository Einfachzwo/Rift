//! Optional Geometry Dash Game Capture. Run libobs in a video-only process.
//! The parent supplies a validated scope, never a free-form window selector.
use crate::{games, guard, obs, video::Fullscreen};
use std::{
    ffi::c_void,
    io::{self, Read, Write},
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

pub fn plan(scope: Fullscreen) -> Option<(i32, i32)> {
    if scope.window_first
        || !crate::capture_runtime::available()
        || !games::verified_geometry(scope.hwnd, scope.pid)
    {
        return None;
    }
    guard::dimensions(scope.hwnd, scope.pid, scope.monitor)
}

pub struct Worker(Child);
impl Worker {
    pub fn start(
        scope: Fullscreen,
        size: (i32, i32),
        fps: u32,
        cursor: bool,
        trace: bool,
        encoder: &mut Command,
    ) -> io::Result<Self> {
        let mut process = Self(
            Command::new(std::env::current_exe()?)
                .arg("--obs-provider")
                .args([
                    scope.pid.to_string(),
                    scope.hwnd.to_string(),
                    scope.monitor.to_string(),
                    size.0.to_string(),
                    size.1.to_string(),
                    fps.to_string(),
                    u8::from(cursor).to_string(),
                ])
                .creation_flags(0x0800_0000)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(if trace {
                    Stdio::inherit()
                } else {
                    Stdio::null()
                })
                .spawn()?,
        );
        encoder.stdin(
            process
                .0
                .stdout
                .take()
                .ok_or_else(|| io::Error::other("OBS pipe"))?,
        );
        process
            .0
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::other("OBS control"))?
            .write_all(&[1])?;
        Ok(process)
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.0.stdin.take();
        // Closing the control pipe asks libobs to remove the source cleanly.
        for _ in 0..50 {
            if matches!(self.0.try_wait(), Ok(Some(_))) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Queue {
    scope: Fullscreen,
    running: Arc<AtomicBool>,
    w: usize,
    h: usize,
    free: Mutex<mpsc::Receiver<Vec<u8>>>,
    tx: mpsc::SyncSender<(u64, Vec<u8>)>,
    missed: AtomicU64,
}

// OBS owns both NV12 planes for the callback lifetime only. No pipe writes,
// allocation, or waits for the encoder on the video thread.
unsafe extern "C" fn on_video(ctx: *mut c_void, raw: *mut obs::VideoData) {
    let q = &*ctx.cast::<Queue>();
    if !q.running.load(Ordering::Acquire) {
        return;
    }
    if raw.is_null() || !q.scope.valid() {
        q.running.store(false, Ordering::Release);
        return;
    }
    let Some(mut out) = q.free.try_lock().ok().and_then(|r| r.try_recv().ok()) else {
        q.missed.fetch_add(1, Ordering::Relaxed);
        return;
    };
    let frame = &*raw;
    let (luma, chroma) = out.split_at_mut(q.w * q.h);
    for (i, dest) in [luma, chroma].into_iter().enumerate() {
        let stride = frame.linesize[i] as usize;
        let src = frame.data[i];
        if src.is_null() || stride < q.w || stride > 65536 {
            q.running.store(false, Ordering::Release);
            return;
        }
        if stride == q.w {
            std::ptr::copy_nonoverlapping(src, dest.as_mut_ptr(), dest.len());
        } else {
            for (y, line) in dest.chunks_exact_mut(q.w).enumerate() {
                std::ptr::copy_nonoverlapping(src.add(y * stride), line.as_mut_ptr(), q.w);
            }
        }
    }
    if q.tx.try_send((frame.timestamp, out)).is_err() {
        q.running.store(false, Ordering::Release);
    }
}

// Compare sampled source luma before encoding. The optional diagnostic records
// numbers only. The independent verification path decodes the replay afterward.
#[derive(Default)]
struct Sample {
    last: Vec<u8>,
    count: u64,
    changed: u64,
    lit: u64,
}
impl Sample {
    fn observe(&mut self, y: &[u8], w: usize, h: usize, fps: u32) {
        self.last.resize(160 * 90, 0);
        let mut diff = 0usize;
        let mut sum = 0usize;
        for (i, b) in self.last.iter_mut().enumerate() {
            let v = y[(i / 160 * h / 90) * w + i % 160 * w / 160];
            diff += usize::from(v.abs_diff(*b));
            sum += usize::from(v);
            *b = v;
        }
        self.changed += u64::from(self.count > 0 && diff * 10 > self.last.len());
        self.lit += u64::from(sum > 18 * self.last.len());
        self.count += 1;
        if self.count.is_multiple_of(u64::from(fps)) {
            let _ = writeln!(
                io::stderr(),
                "OBS raw {}x{} frames={} nonblack={} diff_gt_0.1={}",
                w,
                h,
                self.count,
                self.lit,
                self.changed
            );
        }
    }
}

// The ffmpeg raw pipe has no timestamps. Keep its constant frame clock
// aligned with OBS if a callback is skipped, without replaying long stalls.
fn frame_slots(previous: Option<u64>, current: u64, fps: u32) -> Option<u32> {
    let Some(last) = previous else { return Some(1) };
    let delta = current.checked_sub(last)?;
    if delta > 250_000_000u64.max(1_000_000_000 / u64::from(fps)) {
        return None;
    }
    Some(((delta * u64::from(fps) + 500_000_000) / 1_000_000_000).max(1) as u32)
}

pub fn worker() -> Result<(), String> {
    let mut args = std::env::args().skip(2);
    let mut num = || {
        args.next()
            .and_then(|x| x.parse::<usize>().ok())
            .ok_or("bad capture arguments")
    };
    let pid = u32::try_from(num()?).map_err(|_| "bad process")?;
    let hwnd = num()?;
    let monitor = num()?;
    let size = (
        i32::try_from(num()?).map_err(|_| "bad width")?,
        i32::try_from(num()?).map_err(|_| "bad height")?,
    );
    let fps = u32::try_from(num()?).map_err(|_| "bad fps")?;
    let cursor = num()? == 1;
    let scope = Fullscreen {
        pid,
        hwnd,
        monitor,
        output: 0,
        window_first: false,
    };
    if !(1..=240).contains(&fps) || plan(scope) != Some(size) {
        return Err("invalid OBS scope".into());
    }
    let mut signal = [0];
    if io::stdin().read_exact(&mut signal).is_err() || signal != [1] {
        return Err("no parent".into());
    }
    let running = Arc::new(AtomicBool::new(true));
    let parent = running.clone();
    thread::spawn(move || {
        let _ = io::stdin().read(&mut [0]);
        parent.store(false, Ordering::Release);
    });
    let (w, h) = (size.0 as usize, size.1 as usize);
    // NVENC opens on the first input frame. Absorb up to 200ms of its
    // startup latency, then give back the extra surfaces after one second.
    let bytes = w * h * 3 / 2;
    let pool = (fps as usize)
        .div_ceil(5)
        .min((40 << 20) / bytes)
        .clamp(3, 24);
    let (recycle, free) = mpsc::sync_channel(pool);
    let (tx, rx) = mpsc::sync_channel::<(u64, Vec<u8>)>(pool);
    for _ in 0..pool {
        recycle.send(vec![0u8; bytes]).map_err(|_| "OBS pool")?;
    }
    let queue = Queue {
        scope,
        running: running.clone(),
        w,
        h,
        free: Mutex::new(free),
        tx,
        missed: AtomicU64::default(),
    };
    let writer_live = running.clone();
    let trace = std::env::var_os("RIFT_CAPTURE_DIAGNOSTICS").is_some();
    let writer = thread::spawn(move || {
        let mut pipe = io::stdout().lock();
        let mut sample = Sample::default();
        let mut previous = None;
        let mut extra = pool - 3;
        let mut sent = 0u64;
        let mut repeats = 0u64;
        'write: while writer_live.load(Ordering::Acquire) {
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok((time, data)) => {
                    if !scope.valid() {
                        break;
                    }
                    if trace {
                        sample.observe(&data, w, h, fps);
                    }
                    let Some(slots) = frame_slots(previous, time, fps) else {
                        break;
                    };
                    previous = Some(time);
                    repeats += u64::from(slots - 1);
                    for _ in 0..slots {
                        if !writer_live.load(Ordering::Acquire)
                            || !scope.valid()
                            || pipe.write_all(&data).is_err()
                            || pipe.flush().is_err()
                        {
                            break 'write;
                        }
                        sent += 1;
                    }
                    if sent > u64::from(fps) && extra > 0 {
                        extra -= 1;
                    } else if recycle.try_send(data).is_err() {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
            }
        }
        if trace {
            let _ = writeln!(io::stderr(), "OBS pipe frames={sent} gap_fill={repeats}");
        }
        writer_live.store(false, Ordering::Release);
    });
    let mut checked = Instant::now();
    let result = obs::capture(
        c"Geometry Dash:GLFW30:GeometryDash.exe",
        w as u32,
        h as u32,
        fps,
        cursor,
        on_video,
        std::ptr::from_ref(&queue).cast_mut().cast(),
        || {
            if checked.elapsed() >= Duration::from_secs(1) {
                checked = Instant::now();
                if plan(scope) != Some(size) {
                    return false;
                }
            }
            running.load(Ordering::Acquire) && scope.valid()
        },
    );
    running.store(false, Ordering::Release);
    let _ = writer.join();
    if trace {
        let _ = writeln!(
            io::stderr(),
            "OBS callback missed={}",
            queue.missed.load(Ordering::Relaxed)
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_capture_keeps_obs_timing_and_rejects_long_stalls() {
        assert_eq!(frame_slots(None, 1000, 60), Some(1));
        assert_eq!(frame_slots(Some(0), 16_666_666, 60), Some(1));
        assert_eq!(frame_slots(Some(1000), 50_001_000, 60), Some(3));
        assert_eq!(frame_slots(Some(10), 5, 60), None);
        assert_eq!(frame_slots(Some(0), 500_000_000, 60), None);
        assert_eq!(frame_slots(Some(0), 1_000_000_000, 1), Some(1));
    }
}
