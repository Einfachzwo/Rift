//! Keep video encoded from the moment it enters the ring. Mux on a worker so
//! the encoder can keep collecting packets even while a long replay is saved.
use crate::{audio::Audio, video::Snapshot};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub fn filename(edit: bool) -> String {
    format!(
        "Rift-{}{}.mp4",
        chrono::Local::now().format("%Y%m%d-%H%M%S-%3f"),
        if edit { "-cut" } else { "" }
    )
}

pub fn locate() -> Option<PathBuf> {
    let binary = std::env::current_exe().ok()?;
    let here = binary.parent()?;
    let mut dirs = vec![here.to_owned(), here.join("bin")];
    if let Some(paths) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&paths).filter(|p| p.is_absolute()));
    }
    let mut found = dirs
        .into_iter()
        .map(|dir| dir.join("ffmpeg.exe"))
        .find(|p| p.is_file() && p.with_file_name("ffprobe.exe").is_file());
    if found.is_none() {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        for dir in fs::read_dir(local.join(r"Microsoft\WinGet\Packages"))
            .ok()?
            .flatten()
        {
            if !dir
                .file_name()
                .to_string_lossy()
                .starts_with("Gyan.FFmpeg_")
            {
                continue;
            }
            found = fs::read_dir(dir.path())
                .ok()?
                .flatten()
                .map(|e| e.path().join(r"bin\ffmpeg.exe"))
                .find(|p| p.is_file() && p.with_file_name("ffprobe.exe").is_file());
            if found.is_some() {
                break;
            }
        }
    }
    found
}

struct Scratch(Vec<PathBuf>);
impl Drop for Scratch {
    fn drop(&mut self) {
        for p in &self.0 {
            let _ = fs::remove_file(p);
        }
    }
}
impl Scratch {
    fn take(&mut self, p: PathBuf) -> Result<PathBuf, String> {
        fs::File::create_new(&p)
            .map_err(|e| format!("Temporäre Datei konnte nicht angelegt werden. {e}"))?;
        self.0.push(p.clone());
        Ok(p)
    }
}

pub type Input = (Audio, String, u32);

pub fn save(
    tool: &Path,
    destination: &Path,
    video: Snapshot,
    sources: Vec<Input>,
    separate: bool,
) -> Result<(), String> {
    let mut scratch = Scratch(vec![]);
    let mut tracks = vec![];
    for (i, (a, label, percent)) in sources.into_iter().enumerate() {
        if percent == 0 {
            continue;
        }
        let path = scratch.take(destination.with_extension(format!("{i}.tmp.wav")))?;
        a.wav(video.end, video.seconds, &path)?;
        tracks.push((path, label, percent));
    }
    mux(tool, destination, video, &tracks, separate)
}

pub(crate) fn mux(
    tool: &Path,
    destination: &Path,
    video: Snapshot,
    tracks: &[(PathBuf, String, u32)],
    separate: bool,
) -> Result<(), String> {
    let mut scratch = Scratch(vec![]);
    let temp = scratch.take(destination.with_extension("tmp.part"))?;
    let mut cmd = Command::new(tool);
    cmd.creation_flags(0x08000000).args([
        "-hide_banner",
        "-nostdin",
        "-loglevel",
        "error",
        "-y",
        "-fflags",
        "+genpts",
        "-framerate",
        &video.fps.to_string(),
        "-f",
        "h264",
        "-i",
        "pipe:0",
    ]);
    for (file, _, _) in tracks {
        cmd.arg("-i").arg(file);
    }
    cmd.args(["-map", "0:v:0", "-c:v", "copy", "-tag:v", "avc1"]);
    // A single unity-gain source needs only one stream. Otherwise keep a
    // universally playable master first, plus optional independent originals.
    if tracks.len() > 1 || tracks.first().is_some_and(|t| t.2 != 100) {
        let n = tracks.len();
        let mut graph = String::new();
        for (i, (_, _, pct)) in tracks.iter().enumerate() {
            let input = i + 1;
            let gain = f64::from(*pct) / 100.0;
            graph.push_str(&format!("[{input}:a]aformat=sample_rates=48000:channel_layouts=stereo,volume={gain:.2}[s{i}];"));
        }
        for i in 0..n {
            graph.push_str(&format!("[s{i}]"))
        }
        graph.push_str(&format!("amix=inputs={n}:duration=longest:normalize=0,alimiter=limit=0.97:level=0:latency=1[mix]"));
        cmd.args([
            "-filter_complex",
            &graph,
            "-map",
            "[mix]",
            "-metadata:s:a:0",
            "handler_name=Mix",
        ]);
        if separate {
            for (i, (_, label, _)) in tracks.iter().enumerate() {
                let k = i + 1;
                cmd.args([
                    "-map",
                    &format!("{k}:a:0"),
                    &format!("-metadata:s:a:{k}"),
                    &format!("handler_name={label}"),
                    &format!("-disposition:a:{k}"),
                    "0",
                ]);
            }
        }
    } else if let Some((_, label, _)) = tracks.first() {
        cmd.args([
            "-map",
            "1:a:0",
            "-metadata:s:a:0",
            &format!("handler_name={label}"),
        ]);
    }
    if !tracks.is_empty() {
        cmd.args(["-disposition:a:0", "default", "-c:a", "aac", "-b:a", "160k"]);
    }
    let mut child = cmd
        .args(["-movflags", "+faststart", "-f", "mp4"])
        .arg(&temp)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut errors = child.stderr.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = errors.by_ref().take(16384).read_to_end(&mut buf);
        let _ = std::io::copy(&mut errors, &mut std::io::sink());
        String::from_utf8_lossy(&buf).trim().to_owned()
    });
    let written = video.write_to(child.stdin.take().unwrap());
    drop(video);
    let status = child.wait().map_err(|e| e.to_string())?;
    let err = reader.join().unwrap_or_default();
    if !status.success() {
        return Err(format!("MP4 konnte nicht gespeichert werden. {err}"));
    }
    written.map_err(|e| e.to_string())?;
    if fs::hard_link(&temp, destination).is_err() {
        let mut src = fs::File::open(&temp).map_err(|e| e.to_string())?;
        let mut out = fs::File::create_new(destination).map_err(|e| e.to_string())?;
        if let Err(e) = std::io::copy(&mut src, &mut out).and_then(|_| out.sync_all()) {
            drop(out);
            let _ = fs::remove_file(destination);
            return Err(e.to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{export, library, video};
    #[test]
    #[ignore = "Uses installed ffmpeg + ffprobe, only synthetic picture and audio"]
    fn replay_pipeline() {
        let tool = locate().unwrap();
        let dir = std::env::current_dir()
            .unwrap()
            .join("../../work")
            .join(format!("pipeline-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let config = video::Config {
            hwnd: None,
            fullscreen: None,
            display: 0,
            fps: 60,
            height: 720,
            mbps: 10,
            adaptive: false,
            seconds: 3,
            cursor: false,
            demo: true,
        };
        let recorder = video::Video::start(&tool, config).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5100));
        let status = recorder.stats();
        println!(
            "{} {:.2}s {} bytes {:?}",
            status.encoder, status.duration, status.bytes, status.error
        );
        let snap = recorder.snapshot(3).unwrap();
        let expected = snap.seconds;
        assert!((2.9..4.2).contains(&expected));
        let mut tracks = Vec::new();
        for (freq, label) in [(400, "Spiel"), (520, "Chat"), (680, "Mikrofon")] {
            let path = dir.join(format!("{label}.wav"));
            assert!(Command::new(&tool)
                .args([
                    "-v",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    &format!("sine=f={freq}:r=48000:d={expected}"),
                    "-ac",
                    if freq == 400 { "2" } else { "1" }
                ])
                .arg(&path)
                .status()
                .unwrap()
                .success());
            tracks.push((path, label.to_string(), if freq == 520 { 50 } else { 100 }));
        }
        let dest = dir.join(filename(false));
        let t = std::time::Instant::now();
        mux(&tool, &dest, snap, &tracks, true).unwrap();
        println!("Mux time {:?}", t.elapsed());
        save(
            &tool,
            &dir.join(filename(false)),
            recorder.snapshot(2).unwrap(),
            vec![],
            true,
        )
        .unwrap();
        let cut = dir.join(filename(true));
        export::export(
            &tool,
            &dest,
            &cut,
            export::Edit {
                start: 0.3,
                end: 2.4,
                track: 2,
                offsets: [0, 0, 45],
                gains: Some([1.0, 0.0, 0.65]),
                vertical: true,
                volume: 0.8,
                limit_mb: 10,
                muted: false,
            },
        )
        .unwrap();
        drop(recorder);
        let files = library::scan(&dir, &tool);
        println!("{}", files);
        let json_labels = || serde_json::json!(["Mix", "Spiel", "Chat", "Mikrofon"]);
        let list = files.as_array().unwrap();
        assert_eq!(list.len(), 3);
        assert!(list.iter().all(|v| v["thumb"] == true));
        assert!(list.iter().any(|v| v["tracks"] == 4
            && v["labels"] == json_labels()
            && (v["duration"].as_f64().unwrap() - expected).abs() < 0.1));
        assert!(list
            .iter()
            .any(|v| v["tracks"] == 1
                && v["width"].as_u64().unwrap() < v["height"].as_u64().unwrap()));
        assert!(list.iter().any(|v| v["tracks"] == 0));
    }
}
