//! Local library for finalized Rift recordings. The cache contains no paths.
use serde_json::{json, Value};
use std::fs::{self, File, Metadata};
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};
use std::time::UNIX_EPOCH;

pub fn valid(name: &str) -> bool {
    let Some(stem) = name
        .strip_prefix("Rift-")
        .and_then(|s| s.strip_suffix(".mp4"))
    else {
        return false;
    };
    let stamp = stem.strip_suffix("-cut").unwrap_or(stem);
    stamp.len() == 19
        && stamp.bytes().enumerate().all(|(i, b)| {
            if i == 8 || i == 15 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

// Reject NTFS junctions and other reparse points as well as symlinks.
fn is_link(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.is_symlink()
}

fn plain(path: &Path) -> Option<Metadata> {
    fs::symlink_metadata(path).ok().filter(|m| !is_link(m))
}

fn regular(path: &Path) -> Option<Metadata> {
    plain(path).filter(Metadata::is_file)
}

fn cache_dir(dir: &Path) -> bool {
    if !plain(dir).is_some_and(|m| m.is_dir()) {
        return false;
    }
    let cache = dir.join(".rift");
    let _ = fs::create_dir(&cache);
    plain(&cache).is_some_and(|m| m.is_dir())
}

// A scan can run in parallel with both the editor and a newly completed
// recording. Serialize only the short local read/modify/write operations.
static CHANGES: Mutex<()> = Mutex::new(());

fn check_clip(dir: &Path, file: &str) -> Result<(), String> {
    if !valid(file) || !cache_dir(dir) || !regular(&dir.join(file)).is_some_and(|m| m.len() > 0) {
        return Err("Clip oder Bibliothek nicht verfügbar.".into());
    }
    Ok(())
}

pub fn favorite(dir: &Path, name: &str) -> Result<(), String> {
    let _guard = CHANGES.lock().unwrap_or_else(|e| e.into_inner());
    check_clip(dir, name)?;
    let marker = dir.join(".rift").join(format!("{name}.favorite"));
    let result = if regular(&marker).is_some() {
        fs::remove_file(marker)
    } else {
        File::create_new(marker).map(drop)
    };
    result.map_err(|e| format!("Favorit konnte nicht geändert werden ({e})."))
}

// Unlike the probe cache, these annotations belong to the user. Never
// replace an unreadable sidecar with defaults when changing a single field.
fn annotations(path: &Path) -> Result<Value, String> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(json!({})),
        Ok(m) if m.is_file() && !is_link(&m) && m.len() <= 16_384 => (),
        _ => return Err("Clip-Daten sind nicht lesbar.".into()),
    }
    let raw =
        fs::read(path).map_err(|e| format!("Clip-Daten konnten nicht gelesen werden ({e})."))?;
    serde_json::from_slice::<Value>(&raw)
        .ok()
        .filter(Value::is_object)
        .ok_or_else(|| "Clip-Daten sind beschädigt.".into())
}

fn change(dir: &Path, file: &str, update: impl FnOnce(&mut Value)) -> Result<(), String> {
    let _guard = CHANGES.lock().unwrap_or_else(|e| e.into_inner());
    check_clip(dir, file)?;
    let path = dir.join(".rift").join(format!("{file}.meta.json"));
    let mut data = annotations(&path)?;
    update(&mut data);
    let encoded = data.to_string();
    if encoded.len() > 16_384 {
        return Err("Die Clip-Daten sind zu lang.".into());
    }
    store(&path, encoded.as_bytes())
        .map_err(|e| format!("Clip-Daten konnten nicht gespeichert werden ({e})."))
}

pub fn set_game(dir: &Path, file: &str, game: &str) -> Result<(), String> {
    change(dir, file, |data| data["game"] = game.trim().into())
}

pub fn game(dir: &Path, file: &str) -> Option<String> {
    let cache = dir.join(".rift");
    if !valid(file) || !plain(dir)?.is_dir() || !plain(&cache)?.is_dir() {
        return None;
    }
    regular(&dir.join(file))?;
    let data = annotations(&cache.join(format!("{file}.meta.json"))).ok()?;
    let value = data["game"].as_str()?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

pub fn rename(dir: &Path, file: &str, title: &str) -> Result<(), String> {
    change(dir, file, |data| data["title"] = title.trim().into())
}

pub fn trash(dir: &Path, file: &str) -> Result<(), String> {
    change(dir, file, |data| {
        data["trashed"] = (data["trashed"] != true).into()
    })
}

fn command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd.args(["-v", "error", "-protocol_whitelist", "file", "-f", "mov"]);
    cmd
}

fn label(stream: &Value, index: usize, tracks: usize) -> String {
    let name: String = stream["tags"]["handler_name"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(96)
        .collect();
    if !name.is_empty() && name != "SoundHandler" {
        return name;
    }
    // Older Rift clips used the default MP4 handler name for every track.
    match (tracks, index) {
        (1, _) => "Audio".into(),
        (_, 0) => "Mix".into(),
        (3, 1) => "System".into(),
        (3, 2) => "Mikrofon".into(),
        _ => format!("Spur {index}"),
    }
}

fn probe(ffmpeg: &Path, file: &Path) -> Option<Value> {
    let probe = ffmpeg.with_file_name(if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    });
    let output = command(&probe)
        .args([
            "-show_entries",
            "stream=codec_type,width,height,duration,avg_frame_rate:stream_tags=handler_name:format=duration",
            "-of",
            "json",
            "-i",
        ])
        .arg(file)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let doc: Value = serde_json::from_slice(&output.stdout).ok()?;
    let streams = doc["streams"].as_array()?;
    let video = streams.iter().find(|s| s["codec_type"] == "video")?;
    let audio = streams.iter().filter(|s| s["codec_type"] == "audio");
    let tracks = audio.clone().count();
    let labels: Vec<_> = audio
        .enumerate()
        .map(|(i, s)| label(s, i, tracks))
        .collect();
    let duration = [&doc["format"]["duration"], &video["duration"]]
        .into_iter()
        .filter_map(|s| s.as_str()?.parse::<f64>().ok())
        .find(|t| t.is_finite() && *t > 0.0)?;
    let fps = video["avg_frame_rate"]
        .as_str()
        .and_then(|raw| {
            let (a, b) = raw.split_once('/')?;
            let fps = a.parse::<f64>().ok()? / b.parse::<f64>().ok()?;
            (0.5..=500.)
                .contains(&fps)
                .then_some((fps * 100.).round() / 100.)
        })
        .unwrap_or(0.);
    Some(json!({
        "fps":fps,
        "width": video["width"].as_u64()?,
        "height": video["height"].as_u64()?,
        "duration": duration,
        "tracks": tracks,
        "labels": labels
    }))
}

// Publish only complete files. A failed write must leave the previous
// contents intact, and concurrent readers must never see a partial JPEG.
fn store(path: &Path, data: &[u8]) -> io::Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && !is_link(&m) => (),
        Ok(_) => return Err(io::ErrorKind::InvalidInput.into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
    }
    let (stage, mut file) = loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let stage = path.with_file_name(format!(".rift-{}-{id}.part", std::process::id()));
        match File::create_new(&stage) {
            Ok(file) => break (stage, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let written = file.write_all(data);
    drop(file);
    let result = written.and_then(|_| fs::rename(&stage, path));
    if result.is_err() {
        let _ = fs::remove_file(&stage);
    }
    result
}

fn thumbnail(ffmpeg: &Path, file: &Path, jpg: &Path, duration: f64) -> bool {
    let position = if duration < 0.2 {
        0.0
    } else {
        (duration * 0.25).min(1.0)
    };
    let frame = command(ffmpeg)
        .args(["-nostdin", "-ss", &format!("{position:.4}"), "-i"])
        .arg(file)
        .args([
            "-map",
            "0:v:0",
            "-frames:v",
            "1",
            "-threads",
            "2",
            "-vf",
            "scale=480:270:force_original_aspect_ratio=decrease:force_divisible_by=2",
            "-c:v",
            "mjpeg",
            "-q:v",
            "3",
            "-f",
            "image2pipe",
            "pipe:1",
        ])
        .output();
    frame.is_ok_and(|f| {
        f.status.success()
            && f.stdout.starts_with(&[0xff, 0xd8])
            && f.stdout.ends_with(&[0xff, 0xd9])
            && store(jpg, &f.stdout).is_ok()
    })
}

fn cached(path: &Path, bytes: u64, stamp: u64) -> Option<Value> {
    if regular(path)?.len() > 4096 {
        return None;
    }
    let data: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let labels = data["labels"].as_array()?;
    (data["bytes"] == bytes
        && data["modified"] == stamp
        && data["duration"].as_f64()? > 0.0
        && data["width"].as_u64()? > 0
        && data["height"].as_u64()? > 0
        && data["fps"].is_number()
        && data["tracks"].as_u64()? == labels.len() as u64
        && labels.iter().all(|l| {
            l.as_str()
                .is_some_and(|s| !s.is_empty() && s.chars().count() <= 96)
        }))
    .then_some(data)
}

pub fn scan(dir: &Path, ffmpeg: &Path) -> Value {
    // Two UI refreshes can overlap. Avoid decoding the same previews twice.
    static SCAN: Mutex<()> = Mutex::new(());
    let _guard = SCAN.lock().unwrap_or_else(|e| e.into_inner());
    if !plain(dir).is_some_and(|m| m.is_dir()) {
        return json!([]);
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return json!([]);
    };
    let mut names: Vec<_> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| valid(name))
        .collect();
    names.sort_unstable_by(|a, b| b.cmp(a));

    let use_cache = cache_dir(dir);
    let cache = dir.join(".rift");
    let mut clips = Vec::with_capacity(names.len());
    for name in names {
        let file = dir.join(&name);
        let Some(meta) = regular(&file).filter(|m| m.len() > 0) else {
            continue;
        };
        let bytes = meta.len();
        let stamp = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |t| t.as_nanos() as u64);
        let index = cache.join(format!("{name}.json"));
        let jpg = cache.join(format!("{name}.jpg"));
        let marker = cache.join(format!("{name}.favorite"));
        let hit = if use_cache {
            cached(&index, bytes, stamp)
        } else {
            None
        };
        let fresh = hit.is_none();
        let mut thumb = !fresh && regular(&jpg).is_some_and(|m| m.len() > 4);
        let data = match hit {
            Some(data) => data,
            None => {
                let Some(mut data) = probe(ffmpeg, &file) else {
                    continue;
                };
                data["modified"] = stamp.into();
                data["bytes"] = bytes.into();
                data
            }
        };
        if use_cache && !thumb {
            thumb = thumbnail(
                ffmpeg,
                &file,
                &jpg,
                data["duration"].as_f64().unwrap_or(0.0),
            );
        }
        // A new index must never mark an obsolete preview as current.
        if use_cache && fresh && (thumb || regular(&jpg).is_none()) {
            let _ = store(&index, data.to_string().as_bytes());
        }
        let notes = if use_cache {
            annotations(&cache.join(format!("{name}.meta.json"))).unwrap_or_default()
        } else {
            Value::Null
        };
        clips.push(json!({
            "file": name, "bytes": bytes, "duration": data["duration"],
            "width": data["width"], "height": data["height"], "fps": data["fps"], "tracks": data["tracks"],
            "labels": data["labels"],
            "game": notes["game"].as_str().unwrap_or_default(),
            "title": notes["title"].as_str().unwrap_or_default(),
            "trashed": notes["trashed"] == true,
            "thumb": thumb, "favorite": use_cache && regular(&marker).is_some(),
        }));
    }
    Value::Array(clips)
}
