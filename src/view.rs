//! Embedded, offline UI. WebView gets only the application document and
//! validated videos/thumbs in the library. Byte ranges enable scrubbing.
use crate::{library, Msg, Proxy};
use std::{
    borrow::Cow,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    os::windows::fs::MetadataExt,
    path::Path,
};
use wry::{
    http::{Request, Response},
    WebContext, WebView, WebViewBuilder,
};
type Reply = Response<Cow<'static, [u8]>>;
const PAGE: &[u8] = concat!(
    include_str!("index.html"),
    "<style>",
    include_str!("rift.css"),
    "</style><script>",
    include_str!("studio.js"),
    "</script><script>",
    include_str!("english.js"),
    "</script>",
    include_str!("setup.html")
)
.as_bytes();

pub fn build(
    window: &tao::window::Window,
    context: &mut WebContext,
    dir: &Path,
    proxy: Proxy,
) -> Result<WebView, String> {
    let root = dir.to_owned();
    WebViewBuilder::new_with_web_context(context)
        .with_background_color((13, 14, 20, 255))
        .with_devtools(false)
        .with_hotkeys_zoom(false)
        .with_navigation_handler(|s| {
            matches!(
                s.as_str(),
                "rift://localhost"
                    | "rift://localhost/"
                    | "http://rift.localhost/"
                    | "http://rift.localhost"
                    | "about:blank"
            )
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_asynchronous_custom_protocol("rift".into(), move |_, r, reply| {
            let root = root.clone();
            let audio =
                r.uri().path().starts_with("/audio") || r.uri().path().starts_with("/film/");
            let respond = move || {
                reply.respond(serve(&root, r).unwrap_or_else(|| {
                    Response::builder()
                        .status(404)
                        .body(Cow::<[u8]>::Owned(Vec::new()))
                        .unwrap()
                }))
            };
            if audio {
                std::thread::spawn(respond);
            } else {
                respond()
            }
        })
        .with_ipc_handler(move |req| {
            if req.body().len() < 8192 {
                if let Ok(v) = serde_json::from_str(req.body()) {
                    let _ = proxy.send_event(Msg::Action(v));
                }
            }
        })
        .with_url("rift://localhost/")
        .build(window)
        .map_err(|e| format!("WebView2 konnte nicht starten. {e}"))
}
fn normal(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.file_attributes() & 0x400 == 0)
}
fn serve(dir: &Path, req: Request<Vec<u8>>) -> Option<Reply> {
    let path = req.uri().path();
    let mut res = Response::builder()
        .header("X-Content-Type-Options", "nosniff")
        .header("Cache-Control", "no-store");
    if path == "/" {
        return res.header("Content-Type","text/html; charset=utf-8")
            .header("Content-Security-Policy","default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; media-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-src 'none'")
            .body(Cow::Borrowed(PAGE)).ok();
    }
    let (kind, name) = path.strip_prefix('/')?.split_once('/')?;
    if !library::valid(name) || !normal(dir) || !normal(&dir.join(name)) {
        return None;
    }
    if kind == "film" {
        use std::{os::windows::process::CommandExt, process::Command};
        let duration = req.uri().query()?.strip_prefix("d=")?.parse::<f64>().ok()?;
        if !(0.005..=130.0).contains(&duration) {
            return None;
        }
        let filter=format!("fps={:.6}:start_time=0:round=up,scale=128:72:force_original_aspect_ratio=decrease,pad=128:72:(ow-iw)/2:(oh-ih)/2,tile=10x1",10.0/duration);
        let result = Command::new(crate::mux::locate()?)
            .creation_flags(0x08000000)
            .args([
                "-nostdin",
                "-v",
                "error",
                "-protocol_whitelist",
                "file",
                "-skip_frame",
                "nokey",
                "-threads",
                "2",
                "-f",
                "mov",
                "-i",
            ])
            .arg(dir.join(name))
            .args([
                "-map",
                "0:v:0",
                "-vf",
                &filter,
                "-frames:v",
                "1",
                "-c:v",
                "mjpeg",
                "-q:v",
                "4",
                "-f",
                "image2pipe",
                "pipe:1",
            ])
            .output()
            .ok()?;
        if !result.status.success() || result.stdout.is_empty() {
            return None;
        }
        return res
            .header("Content-Type", "image/jpeg")
            .body(Cow::Owned(result.stdout))
            .ok();
    }
    if let Some(s) = kind.strip_prefix("audio") {
        // Explicit editor preview only. One channel at 24 kHz keeps peak RAM
        // down and the WAV/MP4 originals are never modified.
        use std::{os::windows::process::CommandExt, process::Command};
        let track = s.parse::<u32>().ok()?;
        if track > 3 {
            return None;
        }
        let result = Command::new(crate::mux::locate()?)
            .creation_flags(0x08000000)
            .args([
                "-nostdin",
                "-v",
                "error",
                "-protocol_whitelist",
                "file",
                "-f",
                "mov",
                "-i",
            ])
            .arg(dir.join(name))
            .args([
                "-t",
                "125",
                "-map",
                &format!("0:a:{track}"),
                "-ac",
                "1",
                "-ar",
                "24000",
                "-f",
                "f32le",
                "pipe:1",
            ])
            .output()
            .ok()?;
        if !result.status.success() || result.stdout.is_empty() {
            return None;
        }
        return res
            .header("Content-Type", "application/octet-stream")
            .body(Cow::Owned(result.stdout))
            .ok();
    }
    if kind == "thumb" {
        let cache = dir.join(".rift");
        let p = cache.join(format!("{name}.jpg"));
        if !normal(&cache) || !normal(&p) || fs::metadata(&p).ok()?.len() > 2_000_000 {
            return None;
        }
        return res
            .header("Content-Type", "image/jpeg")
            .body(Cow::Owned(fs::read(p).ok()?))
            .ok();
    }
    if kind != "media" {
        return None;
    }
    let mut f = File::open(dir.join(name)).ok()?;
    let size = f.metadata().ok()?.len();
    res = res
        .header("Content-Type", "video/mp4")
        .header("Accept-Ranges", "bytes");
    let range = req.headers().get("Range").and_then(|v| v.to_str().ok());
    let Some((a, b)) = bounds(range.unwrap_or("bytes=0-"), size) else {
        return res
            .status(416)
            .header("Content-Range", format!("bytes */{size}"))
            .body(Cow::Owned(Vec::new()))
            .ok();
    };
    if range.is_some() || b + 1 < size {
        res = res
            .status(206)
            .header("Content-Range", format!("bytes {a}-{b}/{size}"));
    }
    res = res.header("Content-Length", b - a + 1);
    let mut buf = Vec::new();
    if req.method() != "HEAD" {
        f.seek(SeekFrom::Start(a)).ok()?;
        f.take(b - a + 1).read_to_end(&mut buf).ok()?;
    }
    res.body(Cow::Owned(buf)).ok()
}
fn bounds(header: &str, len: u64) -> Option<(u64, u64)> {
    if len == 0 {
        return None;
    }
    let (left, right) = header.strip_prefix("bytes=")?.split_once('-')?;
    let lo = if left.is_empty() {
        len.saturating_sub(right.parse().ok()?)
    } else {
        left.parse().ok()?
    };
    let hi = if left.is_empty() || right.is_empty() {
        len - 1
    } else {
        (len - 1).min(right.parse().ok()?)
    };
    (lo <= hi).then_some((lo, hi.min(lo.saturating_add(4 * 1024 * 1024 - 1))))
}
#[test]
fn ranges() {
    assert_eq!(bounds("bytes=36-", 90), Some((36, 89)));
    assert_eq!(bounds("bytes=-12", 90), Some((78, 89)));
    assert_eq!(bounds("bytes=0-99999999", 90), Some((0, 89)));
    assert_eq!(bounds("bytes=36-35", 90), None);
    assert_eq!(bounds("bytes=90-", 90), None);
    assert_eq!(bounds("bytes=0-", 0), None);
}
