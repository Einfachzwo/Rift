//! Only contact this application's release endpoints. gh owns all private
//! authentication. No tokens, download URLs or paths come from the WebView.
use super::{Failure, Result};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const API: &str = "repos/Einfachzwo/Rift/releases";
const PINNED_GH: &str = "0f91a3524706cd8dd4842ba269d972952683e5380dbf73c86330195e7a6e8cab";

pub(super) enum Client {
    Private(PathBuf),
    Public,
    #[cfg(test)]
    Fixture(Box<dyn Fn(Endpoint) -> Result<Vec<u8>> + Send>),
}

#[derive(Clone, Copy)]
pub(super) enum Endpoint {
    Latest,
    List,
    Asset(u64),
}

impl Endpoint {
    fn path(self) -> String {
        match self {
            Self::Latest => format!("{API}/latest"),
            Self::List => format!("{API}?per_page=1"),
            Self::Asset(id) => format!("{API}/assets/{id}"),
        }
    }
}

fn cli(folder: &Path) -> Option<PathBuf> {
    // Official machine-wide installation, or an exact approved portable
    // build in our bin directory / alongside the local source workspace.
    // Never launch an arbitrary gh.exe found via PATH or the working folder.
    if let Some(gh) = env::var_os("ProgramFiles")
        .map(|p| PathBuf::from(p).join(r"GitHub CLI\gh.exe"))
        .filter(|p| p.is_absolute() && p.is_file())
    {
        return Some(gh);
    }
    let local = folder.join(r"bin\gh.exe");
    let workspace = folder.parent().map(|p| p.join(r"work\gh-rift\gh.exe"));
    std::iter::once(local).chain(workspace).find(|p| {
        const SIZE: u64 = 42_445_624;
        if !p
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() == SIZE)
        {
            return false;
        }
        let Ok(file) = fs::File::open(p) else {
            return false;
        };
        let mut hash = Sha256::new();
        std::io::copy(&mut file.take(SIZE + 1), &mut hash).is_ok_and(|n| n == SIZE)
            && format!("{:x}", hash.finalize()) == PINNED_GH
    })
}

impl Client {
    pub(super) fn detect() -> Self {
        env::current_exe()
            .ok()
            .and_then(|p| cli(p.parent()?))
            .map_or(Self::Public, Self::Private)
    }

    fn command(&self, endpoint: Endpoint) -> Result<Command> {
        let path = endpoint.path();
        let accept = if matches!(endpoint, Endpoint::Asset(_)) {
            "Accept: application/octet-stream"
        } else {
            "Accept: application/vnd.github+json"
        };
        let mut cmd = match self {
            #[cfg(test)]
            Self::Fixture(_) => unreachable!(),
            Self::Private(gh) => {
                let mut cmd = Command::new(gh);
                cmd.args([
                    "api",
                    "--hostname",
                    "github.com",
                    "--method",
                    "GET",
                    "-H",
                    accept,
                    &path,
                ])
                .env("GH_PROMPT_DISABLED", "1")
                .env("GH_NO_UPDATE_NOTIFIER", "1")
                .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
                .env("GH_NO_TELEMETRY", "1");
                for key in [
                    "GH_DEBUG",
                    "GH_TOKEN",
                    "GITHUB_TOKEN",
                    "GH_HOST",
                    "GH_PAGER",
                    "GH_CONFIG_DIR",
                ] {
                    cmd.env_remove(key);
                }
                cmd
            }
            Self::Public => {
                let root = env::var_os("SystemRoot")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .ok_or(Failure::Offline)?;
                let mut cmd = Command::new(root.join(r"System32\curl.exe"));
                cmd.args([
                    "-q",
                    "--silent",
                    "--fail-with-body",
                    "--location",
                    "--max-redirs",
                    "4",
                    "--proto",
                    "=https",
                    "--proto-redir",
                    "=https",
                    "--connect-timeout",
                    "10",
                    "--max-time",
                    "90",
                    "--user-agent",
                    "Rift-Updates",
                    "--header",
                    accept,
                    &format!("https://api.github.com/{path}"),
                ]);
                cmd
            }
        };
        cmd.creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        Ok(cmd)
    }

    pub(super) fn get(&self, endpoint: Endpoint, max: usize) -> Result<Vec<u8>> {
        #[cfg(test)]
        if let Self::Fixture(fetch) = self {
            let bytes = fetch(endpoint)?;
            return if bytes.len() <= max {
                Ok(bytes)
            } else {
                Err(Failure::Invalid)
            };
        }
        let mut child = self
            .command(endpoint)?
            .spawn()
            .map_err(|_| Failure::Offline)?;
        let stdout = child.stdout.take().ok_or(Failure::Offline)?;
        // Drain stdout while waiting, including binary assets. Never buffer
        // arbitrary output or show child errors (which may contain URLs).
        let reader = thread::spawn(move || {
            let mut data = Vec::new();
            stdout
                .take(max as u64 + 1)
                .read_to_end(&mut data)
                .map(|_| data)
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if start.elapsed() < Duration::from_secs(120) => {
                    thread::sleep(Duration::from_millis(50))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Failure::Offline);
                }
            }
        };
        let data = reader
            .join()
            .map_err(|_| Failure::Offline)?
            .map_err(|_| Failure::Offline)?;
        if data.len() > max {
            return Err(Failure::Invalid);
        }
        if status.success() {
            Ok(data)
        } else {
            Err(classify(&data))
        }
    }
}

fn classify(bytes: &[u8]) -> Failure {
    let v: serde_json::Value = serde_json::from_slice(bytes).unwrap_or_default();
    let message = v["message"].as_str().unwrap_or("").to_ascii_lowercase();
    if message.contains("rate limit") || v["status"] == "429" {
        return Failure::Limit;
    }
    match v["status"].as_str() {
        Some("404") => Failure::Missing,
        Some("401" | "403") => Failure::Access,
        _ if message == "not found" => Failure::Missing,
        _ if message.contains("bad credentials") => Failure::Access,
        _ => Failure::Offline,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_no_release_access_and_transport() {
        assert_eq!(
            classify(br#"{"message":"Not Found","status":"404"}"#),
            Failure::Missing
        );
        assert_eq!(
            classify(br#"{"message":"Bad credentials"}"#),
            Failure::Access
        );
        assert_eq!(
            classify(br#"{"message":"API rate limit exceeded"}"#),
            Failure::Limit
        );
        assert_eq!(classify(b""), Failure::Offline);
    }
    #[test]
    fn only_fixed_endpoints() {
        assert_eq!(
            Endpoint::Asset(42).path(),
            "repos/Einfachzwo/Rift/releases/assets/42"
        );
        assert_eq!(
            Endpoint::Latest.path(),
            "repos/Einfachzwo/Rift/releases/latest"
        );
    }
}
