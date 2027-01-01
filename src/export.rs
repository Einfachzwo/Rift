//! Frame-accurate, local MP4 exports. All times are in seconds, sizes in decimal MB.
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct Edit {
    pub start: f64,
    pub end: f64,
    pub limit_mb: u32,
    pub volume: f64,
    pub muted: bool,
    pub vertical: bool,
    /// Audio index in the captured MP4: 0 master, 1..=3 individual sources.
    pub track: u32,
    /// Per-source gains excluding the master. -1 is absent, 0 is muted.
    pub gains: Option<[f64; 3]>,
    /// Timing of each original in a custom mix, in ms. Positive = later.
    pub offsets: [i32; 3],
}

// Keep incomplete exports out of the media library. Create the staging file
// exclusively so even concurrent exports with the same destination are safe.
struct Staging(PathBuf);

impl Staging {
    fn new(output: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = output.with_file_name(format!(".export-{}-{id}.part", std::process::id()));
            match File::create_new(&path) {
                Ok(_) => return Ok(Self(path)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }

    fn publish(&self, output: &Path) -> io::Result<()> {
        // A hard link publishes atomically without replacing another export.
        // On exFAT or a share without hard links, copy to an exclusive handle.
        if fs::hard_link(&self.0, output).is_ok() {
            return Ok(());
        }
        let mut source = File::open(&self.0)?;
        let mut target = File::create_new(output)?;
        if let Err(e) = io::copy(&mut source, &mut target).and_then(|_| target.sync_all()) {
            drop(target);
            let _ = fs::remove_file(output);
            return Err(e);
        }
        Ok(())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn video_filter(vertical: bool, video_kbps: u32) -> String {
    // Drop resolution only when the size budget would starve fine detail.
    let short_side = match video_kbps {
        0..=700 => 360,
        701..=1600 => 540,
        1601..=3500 => 720,
        3501..=8500 => 1080,
        _ => 0,
    };
    if vertical {
        // Crop around the centre to even multiples of 9:16 for YUV 4:2:0.
        let width = if short_side == 0 { 1080 } else { short_side };
        let n = "min(trunc(iw/18),trunc(ih/32))";
        format!("crop=w='{n}*18':h='{n}*32',scale='min(iw,{width})':-2:flags=lanczos,setsar=1")
    } else if short_side > 0 {
        let side = short_side * 16 / 9;
        format!("scale='min(iw,{side})':'min(ih,{side})':force_original_aspect_ratio=decrease:force_divisible_by=2:flags=lanczos")
    } else {
        "crop=trunc(iw/2)*2:trunc(ih/2)*2".into()
    }
}

fn quiet(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-protocol_whitelist",
        "file",
        "-f",
        "mov",
    ]);
    cmd
}

// A stream copy is safe only when the user requested the *whole* clip.
// Check the container and each stream: an audio track may outlast the video.
// On missing metadata or probe failure use accurate transcoding as usual.
fn can_copy(ffmpeg: &Path, input: &Path, edit: Edit, limit: u64) -> bool {
    if edit.vertical
        || edit.start != 0.0
        || (limit > 0 && !input.metadata().is_ok_and(|m| m.len() <= limit))
    {
        return false;
    }
    let probe = ffmpeg.with_file_name(if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    });
    let Ok(result) = quiet(&probe)
        .args([
            "-show_entries",
            "stream=codec_name,codec_type,pix_fmt,duration:format=duration",
            "-of",
            "compact=nk=0:p=1",
            "-i",
        ])
        .arg(input)
        .output()
    else {
        return false;
    };
    if !result.status.success() {
        return false;
    }
    let mut video = false;
    let mut format = false;
    for line in String::from_utf8_lossy(&result.stdout).lines() {
        let has = |s| line.split('|').any(|field| field == s);
        if has("codec_type=video") {
            if !has("codec_name=h264") || !has("pix_fmt=yuv420p") {
                return false;
            }
            video = true;
        } else if has("codec_type=audio") {
            if !has("codec_name=aac") {
                return false;
            }
        } else if has("format") {
            format = true;
        } else {
            continue;
        }
        let duration = line
            .split('|')
            .find_map(|s| s.strip_prefix("duration=")?.parse::<f64>().ok());
        if !duration.is_some_and(|t| t > 0.0 && t <= edit.end) {
            return false;
        }
    }
    video && format
}

#[derive(Clone, Copy, PartialEq)]
enum Encoder {
    Copy,
    Nvenc,
    X264,
}

// Map only explicitly enabled originals. The existing master contains *all*
// sources and must never be audible in a custom mix. Resample before mixing
// so the channel layout is independent of which source is enabled first.
fn mix_filter(gains: [f64; 3], edit: Edit) -> String {
    let mut graph = String::new();
    let mut pads = String::new();
    let mut count = 0;
    let volume = edit.volume;
    let length = ((edit.end - edit.start) * 48_000.0).round().max(1.0) as u64;
    for (index, gain) in gains.into_iter().enumerate() {
        if gain > 0.0 {
            let track = index + 1;
            // Trim before shifting. Advancing must not pull conversations
            // from beyond the user's cut. Pad up to the maximum adjustment
            // so even a short selection can become entirely silent.
            let shift = match edit.offsets[index] {
                ms if ms > 0 => format!("adelay={ms}:all=1,"),
                ms if ms < 0 => format!("atrim=start_sample={},", -ms * 48),
                _ => String::new(),
            };
            graph.push_str(&format!(
                "[0:a:{track}]aformat=sample_rates=48000:channel_layouts=stereo,\
                 atrim=end_sample={length},apad=pad_len=24000,{shift}\
                 atrim=end_sample={length},asetpts=N/SR/TB,volume={gain:.6}[s{track}];"
            ));
            pads.push_str(&format!("[s{track}]"));
            count += 1;
        }
    }
    format!("{graph}{pads}amix=inputs={count}:duration=longest:normalize=0,volume={volume:.6},alimiter=limit=0.97:level=0:latency=1[mix]")
}

fn audio_args(cmd: &mut Command, edit: Edit, encoder: Encoder, audio_kbps: u32) {
    if audio_kbps == 0 {
        cmd.arg("-an");
        return;
    }
    if let Some(gains) = edit.gains {
        cmd.args([
            "-filter_complex_threads",
            "2",
            "-filter_complex",
            &mix_filter(gains, edit),
        ])
        .args(["-map", "[mix]", "-metadata:s:a:0", "handler_name=Mix"]);
    } else {
        // A missing explicitly selected track must never expose the master.
        // Only the default selection also accepts silent videos.
        let map = if edit.track == 0 {
            "0:a:0?".to_owned()
        } else {
            format!("0:a:{}", edit.track)
        };
        cmd.args(["-map", &map]);
        if encoder == Encoder::Copy && edit.volume == 1.0 {
            cmd.args(["-disposition:a:0", "default", "-c:a", "copy"]);
            return;
        }
        cmd.args(["-af", &format!("volume={:.6}", edit.volume)]);
    }
    cmd.args([
        "-disposition:a:0",
        "default",
        "-c:a",
        "aac",
        "-ar",
        "48000",
        "-ac",
        "2",
    ])
    .args(["-b:a", &format!("{audio_kbps}k")]);
}

fn encode(
    ffmpeg: &Path,
    input: &Path,
    stage: &Path,
    edit: Edit,
    encoder: Encoder,
    video_kbps: u32,
    audio_kbps: u32,
) -> Result<(), String> {
    let mut cmd = quiet(ffmpeg);
    // -y only applies to our own reserved .part file. Input seeking followed
    // by re-encoding discards preroll up to the exact cut, including B-frames.
    cmd.args([
        "-nostdin",
        "-y",
        "-abort_on",
        "empty_output_stream",
        "-filter_threads",
        "4",
    ]);
    if encoder != Encoder::Copy {
        cmd.args(["-ss", &format!("{:.6}", edit.start)]);
    }
    cmd.arg("-i").arg(input);
    if encoder != Encoder::Copy {
        cmd.args(["-t", &format!("{:.6}", edit.end - edit.start)])
            .args(["-vf", &video_filter(edit.vertical, video_kbps)])
            .args(["-pix_fmt", "yuv420p", "-profile:v", "high"]);
    }
    cmd.args([
        "-map",
        "0:v:0",
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
    ]);

    audio_args(&mut cmd, edit, encoder, audio_kbps);
    if encoder == Encoder::Copy {
        cmd.args(["-c:v", "copy"]);
    } else if encoder == Encoder::Nvenc {
        cmd.args([
            "-c:v",
            "h264_nvenc",
            "-preset",
            "p4",
            "-rc",
            "vbr",
            "-cq",
            "17",
            "-b:v",
            "0",
        ]);
    } else {
        cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "17",
            "-threads:v",
            "4",
        ]);
    }
    if edit.limit_mb != 0 && encoder != Encoder::Copy {
        let rate = format!("{video_kbps}k");
        cmd.args(["-maxrate:v", &rate, "-bufsize:v", &rate]);
    }
    let result = cmd
        .args(["-movflags", "+faststart", "-f", "mp4"])
        .arg(stage)
        .output()
        .map_err(|e| format!("FFmpeg konnte nicht gestartet werden ({e})."))?;
    if !result.status.success() {
        let error = String::from_utf8_lossy(&result.stderr);
        if error.contains("matches no streams") && (edit.track > 0 || edit.gains.is_some()) {
            return Err("Diese Tonspur ist im Clip nicht vorhanden. Bitte wähle den Mix.".into());
        }
        if error.contains("Empty output stream") {
            return Err("Der Ausschnitt enthält keine Bilder oder keinen Ton. Bitte prüfe die Schnittpunkte.".into());
        }
        if error.contains("No space left on device") {
            return Err("Für den Export ist zu wenig Speicherplatz frei.".into());
        }
        let brief = error.trim().chars().take(500).collect::<String>();
        return Err(format!(
            "Videoexport fehlgeschlagen ({}). {brief}",
            result.status
        ));
    }
    Ok(())
}

pub fn export(ffmpeg: &Path, input: &Path, output: &Path, edit: Edit) -> Result<(), String> {
    if !edit.start.is_finite()
        || !edit.end.is_finite()
        || edit.start < 0.0
        || edit.end <= edit.start
    {
        return Err("Bitte wähle einen gültigen Ausschnitt.".into());
    }
    if !(0.0..=2.0).contains(&edit.volume)
        || edit.track > 3
        || edit
            .gains
            .is_some_and(|g| g.iter().any(|&v| v != -1.0 && !(0.0..=2.0).contains(&v)))
    {
        return Err("Ungültige Lautstärke oder Tonspur.".into());
    }
    if edit.offsets.iter().any(|ms| !(-500..=500).contains(ms)) {
        return Err("Die Tonverschiebung muss zwischen −500 und +500 ms liegen.".into());
    }
    if !input.is_file() || output.file_name().is_none() {
        return Err("Quelldatei oder Zielpfad nicht gefunden.".into());
    }
    if output.exists() {
        return Err("Zieldatei existiert bereits. Bitte wähle einen anderen Namen.".into());
    }
    let stage =
        Staging::new(output).map_err(|e| format!("Exportordner nicht beschreibbar ({e})."))?;
    let limit = u64::from(edit.limit_mb) * 1_000_000;
    let duration = edit.end - edit.start;
    // Allow room for the audio stream, MP4 overhead and bitrate fluctuations.
    let total = if limit == 0 {
        u32::MAX
    } else {
        (limit as f64 * 0.95 * 0.008 / duration) as u32
    };
    let silent_mix = edit.gains.is_some_and(|g| g.iter().all(|&v| v <= 0.0));
    let audio = if edit.muted || edit.volume == 0.0 || silent_mix {
        0
    } else if total < 800 {
        64
    } else if total < 1800 {
        96
    } else {
        192
    };
    let mut video = total.saturating_sub(audio).min(100_000);
    if can_copy(ffmpeg, input, edit, limit)
        && encode(ffmpeg, input, &stage.0, edit, Encoder::Copy, video, audio).is_ok()
        && fs::metadata(&stage.0).is_ok_and(|m| m.len() > 0 && (limit == 0 || m.len() <= limit))
    {
        return stage
            .publish(output)
            .map_err(|e| format!("Video konnte nicht gespeichert werden ({e})."));
    }
    let mut encoder = Encoder::Nvenc;
    for _ in 0..3 {
        if video < 64 {
            break;
        }
        if let Err(error) = encode(ffmpeg, input, &stage.0, edit, encoder, video, audio) {
            if encoder == Encoder::X264 {
                return Err(error);
            }
            encoder = Encoder::X264;
            encode(ffmpeg, input, &stage.0, edit, encoder, video, audio)?;
        }
        let bytes = fs::metadata(&stage.0).map_err(|e| e.to_string())?.len();
        if bytes == 0 {
            return Err("FFmpeg hat kein Video geschrieben.".into());
        }
        if limit == 0 || bytes <= limit {
            return stage
                .publish(output)
                .map_err(|e| format!("Video konnte nicht gespeichert werden ({e})."));
        }
        // Retry with a measured correction instead of truncating the movie.
        let adjusted = (f64::from(video + audio) * limit as f64 / bytes as f64 * 0.90) as u32;
        video = adjusted.saturating_sub(audio);
    }
    Err("Größenlimit nicht erreichbar. Bitte kürze den Clip oder wähle ein größeres Limit.".into())
}
