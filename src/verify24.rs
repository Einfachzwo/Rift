//! Explicit one-shot capture check. No video, sound or decoded pixels are written to disk.
use crate::{games, guard, video};
use std::{
    io::{BufReader, Read},
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const FPS: usize = 60;
const PIXELS: usize = 160 * 90;

fn obs_source(s: &video::Stats) -> bool {
    s.encoder.starts_with("OBS · ")
}

fn target(pid: u32) -> Option<video::Fullscreen> {
    let g = games::foreground(&[], &[], Some(pid))?;
    if g.pid != pid
        || !g.exe.eq_ignore_ascii_case("GeometryDash.exe")
        || !games::fullscreen_candidate(&g, &[], &[])
    {
        return None;
    }
    let (output, monitor) = guard::target(g.hwnd, g.pid)?;
    let scope = video::Fullscreen {
        hwnd: g.hwnd,
        pid,
        monitor,
        output,
        window_first: false,
    };
    scope.valid().then_some(scope)
}

fn config(scope: video::Fullscreen) -> video::Config {
    video::Config {
        display: scope.output,
        hwnd: Some(scope.hwnd),
        fullscreen: Some(scope),
        fps: FPS as u32,
        height: 0,
        mbps: 0,
        adaptive: true,
        seconds: 30,
        cursor: false,
        demo: false,
    }
}

#[derive(Default)]
struct Motion {
    frames: usize,
    nonblack: usize,
    delta: u64,
    peak_delta: usize,
    changed: usize,
    strong: usize,
    static_run: usize,
    longest_static: usize,
    changes_by_second: Vec<usize>,
}

impl Motion {
    fn observe(&mut self, current: &[u8], previous: &[u8]) {
        if self.frames.is_multiple_of(FPS) {
            self.changes_by_second.push(0);
        }
        let luma: usize = current.iter().map(|&x| usize::from(x)).sum();
        self.nonblack += usize::from(luma > 2 * PIXELS);
        if self.frames == 0 {
            self.static_run = 1;
        } else {
            let diff: usize = current
                .iter()
                .zip(previous)
                .map(|(x, y)| usize::from(x.abs_diff(*y)))
                .sum();
            self.delta += diff as u64;
            self.peak_delta = self.peak_delta.max(diff);
            self.strong += usize::from(diff > PIXELS);
            if diff * 10 > PIXELS {
                self.changed += 1;
                self.changes_by_second[self.frames / FPS] += 1;
                self.static_run = 1;
            } else {
                self.static_run += 1;
            }
        }
        self.longest_static = self.longest_static.max(self.static_run);
        self.frames += 1;
    }

    fn moving_seconds(&self) -> usize {
        // Full seconds only. A single cut or one animated cursor is weak evidence.
        self.changes_by_second
            .iter()
            .take(self.frames / FPS)
            .filter(|&&n| n >= 3)
            .count()
    }

    fn report(self, expected: usize) -> Result<(), String> {
        let seconds = self.moving_seconds();
        eprintln!(
            "motion frames={} expected={} fps={} nonblack={} mean_mae={:.5} max_mae={:.5} diff_gt_0.1={} diff_gt_1.0={} longest_static_frames={} longest_static_s={:.3} motion_seconds={} full_seconds={} changed_per_second={:?}",
            self.frames, expected, FPS, self.nonblack,
            self.delta as f64 / PIXELS as f64 / self.frames.saturating_sub(1).max(1) as f64,
            self.peak_delta as f64 / PIXELS as f64, self.changed, self.strong, self.longest_static,
            self.longest_static as f64 / FPS as f64, seconds, self.frames / FPS, self.changes_by_second
        );
        if self.frames != expected || self.frames == 0 {
            return Err("decoded-frame-count-mismatch".into());
        }
        if self.nonblack * 10 < self.frames * 9
            || seconds * 10 < (self.frames / FPS) * 9
            || self.longest_static > FPS
        {
            return Err("motion-not-demonstrated".into());
        }
        Ok(())
    }
}

fn measure(reader: impl Read) -> Result<Motion, String> {
    let mut pipe = BufReader::new(reader);
    let mut previous = vec![0u8; PIXELS];
    let mut current = vec![0u8; PIXELS];
    let mut result = Motion::default();
    loop {
        if pipe.read(&mut current[..1]).map_err(|_| "decoder-read")? == 0 {
            return Ok(result);
        }
        pipe.read_exact(&mut current[1..])
            .map_err(|_| "truncated-gray-frame")?;
        result.observe(&current, &previous);
        std::mem::swap(&mut previous, &mut current);
    }
}

fn decode(tool: &Path, snapshot: video::Snapshot) -> Result<(), String> {
    // Capture waits for foreground focus. Time spent waiting must never
    // consume the decoder budget. This stage uses only the frozen RAM snapshot.
    let deadline = Instant::now() + Duration::from_secs(25);
    let expected = (snapshot.seconds * f64::from(snapshot.fps)).round() as usize;
    let mut child = Command::new(tool)
        .creation_flags(0x0800_0000)
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-xerror",
            "-threads",
            "4",
            "-r",
            "60",
            "-f",
            "h264",
            "-i",
            "pipe:0",
            "-map",
            "0:v:0",
            "-an",
            "-sn",
            "-dn",
            "-vf",
            "scale=160:90,format=gray",
            "-fps_mode",
            "passthrough",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "decoder-launch")?;
    let input = child.stdin.take().expect("piped decoder input");
    let output = child.stdout.take().expect("piped decoder output");
    // Both pipes must be drained concurrently. Keep the watchdog independent of either.
    let writer = thread::spawn(move || snapshot.write_to(input));
    let reader = thread::spawn(move || measure(output));
    let mut timed_out = false;
    let success = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(25)),
            result => {
                timed_out = matches!(result, Ok(None));
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let wrote = writer.join().is_ok_and(|r| r.is_ok());
    let measured = reader.join().map_err(|_| "decoder-read-failed")?;
    if timed_out {
        return Err("decoder-timed-out".into());
    }
    let measured = measured?;
    if !success || !wrote {
        return Err("decoder-failed".into());
    }
    measured.report(expected)
}

pub fn run(pid: u32, tool: &Path, seconds: u64) -> Result<(), String> {
    if pid == 0
        || !(1..=30).contains(&seconds)
        || !tool.is_absolute()
        || !tool.is_file()
        || !tool
            .file_name()
            .is_some_and(|p| p.eq_ignore_ascii_case("ffmpeg.exe"))
    {
        return Err("invalid-verification-arguments".into());
    }
    let wanted = seconds as u32;
    let start = Instant::now();
    let deadline = start + Duration::from_secs(seconds.saturating_add(20).min(75));
    let mut next = start;
    let mut retry = start;
    let mut active: Option<video::Video> = None;
    let mut restarts = 0u32;
    while Instant::now() < deadline {
        if active
            .as_ref()
            .is_some_and(|r| !r.fullscreen.is_some_and(|scope| scope.valid()))
        {
            active = None;
            restarts += 1;
        }
        if active.is_none() && Instant::now() >= retry {
            if let Some(scope) = target(pid) {
                if Instant::now() >= deadline {
                    break;
                }
                active = video::Video::verify_obs(tool, config(scope)).ok();
            }
            retry = Instant::now() + Duration::from_millis(200);
        }
        let stats = active.as_ref().map(|v| v.stats());
        if stats.as_ref().is_some_and(|s| {
            !obs_source(s)
                && (s.ready
                    || s.bytes > 0
                    || s.encoder.starts_with("DXGI")
                    || s.encoder.starts_with("WGC")
                    || s.encoder.starts_with("Window"))
        }) {
            return Err("verification-requires-obs-game-capture".into());
        }
        let complete = stats.as_ref().is_some_and(|s| {
            obs_source(s)
                && s.ready
                && s.error.is_none()
                && !s.recovering
                && s.duration >= f64::from(wanted)
        });
        if Instant::now() >= next || complete {
            if let Some(s) = &stats {
                eprintln!("capture elapsed={:.2} duration={:.3} bytes={} ready={} recovering={} failed={} restarts={} source={}",
                    start.elapsed().as_secs_f64(), s.duration, s.bytes, u8::from(s.ready),
                    u8::from(s.recovering),u8::from(s.error.is_some()), restarts,s.encoder);
            } else {
                eprintln!(
                    "capture elapsed={:.2} waiting=1 restarts={}",
                    start.elapsed().as_secs_f64(),
                    restarts
                );
            }
            next = Instant::now() + Duration::from_secs(1);
        }
        if complete && Instant::now() < deadline {
            let v = active.take().expect("completed capture");
            let scope = v.fullscreen.ok_or("unscoped-capture")?;
            if target(pid).is_some_and(|t| {
                (t.hwnd, t.output, t.monitor) == (scope.hwnd, scope.output, scope.monitor)
            }) && obs_source(&v.stats())
            {
                if let Ok(snapshot) = v.snapshot(wanted) {
                    if snapshot.seconds >= f64::from(wanted)
                        && scope.valid()
                        && obs_source(&v.stats())
                        && Instant::now() < deadline
                    {
                        drop(v);
                        return decode(tool, snapshot);
                    }
                }
            }
            restarts += 1;
        } else if let Some(error) = stats.and_then(|s| s.error) {
            eprintln!("verification stopped: {error}");
            if error != video::FOCUS_LOST {
                return Err(error);
            }
            active = None;
            restarts += 1;
            retry = Instant::now() + Duration::from_millis(400);
        }
        thread::sleep(
            Duration::from_millis(40).min(deadline.saturating_duration_since(Instant::now())),
        );
    }
    Err("verification-timed-out".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_a_cut_or_a_frozen_tail_instead_of_counting_them_as_motion() {
        let half = FPS / 2;
        let mut cut = vec![60u8; half * PIXELS];
        cut.extend(vec![110u8; half * PIXELS]);
        assert_eq!(
            measure(cut.as_slice()).unwrap().report(FPS).unwrap_err(),
            "motion-not-demonstrated"
        );
        let mut long_run = Motion {
            frames: FPS * 10,
            nonblack: FPS * 10,
            changes_by_second: vec![58; 10],
            longest_static: FPS + 1,
            ..Motion::default()
        };
        long_run.changes_by_second[9] = 0;
        assert_eq!(
            long_run.report(FPS * 10).unwrap_err(),
            "motion-not-demonstrated"
        );
    }
    #[test]
    fn gray_metrics_distinguish_black_static_and_motion() {
        let black = vec![0u8; FPS * PIXELS];
        let frozen = vec![80u8; FPS * PIXELS];
        for (samples, lit) in [(&black, 0), (&frozen, FPS)] {
            let m = measure(samples.as_slice()).unwrap();
            assert_eq!(
                (m.nonblack, m.moving_seconds(), m.longest_static),
                (lit, 0, FPS)
            );
        }
        let moving: Vec<_> = (0..FPS)
            .flat_map(|i| vec![if i % 2 == 0 { 10u8 } else { 15 }; PIXELS])
            .collect();
        let m = measure(moving.as_slice()).unwrap();
        assert_eq!(
            (m.moving_seconds(), m.changed, m.strong, m.longest_static),
            (1, FPS - 1, FPS - 1, 1)
        );
        assert!(measure(&moving[..moving.len() - 1]).is_err());
    }
}
