//! Single stable channel for the private repository and its eventual public
//! releases. Only signed, compatible, newer app binaries can reach install.
#[path = "update_http.rs"]
mod http;
#[path = "update_install.rs"]
mod install;
#[cfg(test)]
#[path = "update_tests.rs"]
mod tests;
#[path = "update_verify.rs"]
mod verify;

use crate::{Msg, Proxy};
use http::{Client, Endpoint};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};
use verify::Manifest;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX_EXE: usize = 32 * 1024 * 1024;
const MAX_MANIFEST: usize = 4096;
const MAX_METADATA: usize = 1024 * 1024;
const INTERVAL: Duration = Duration::from_secs(6 * 3600);
const DELAY: Duration = Duration::from_secs(15);
type Result<T> = std::result::Result<T, Failure>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Failure {
    Missing,
    Access,
    Offline,
    Limit,
    Incomplete,
    Invalid,
    Runtime,
    Install,
}
impl Failure {
    fn code(self) -> &'static str {
        match self {
            Self::Missing | Self::Incomplete => "incomplete",
            Self::Access => "access",
            Self::Offline => "offline",
            Self::Limit => "limit",
            Self::Invalid => "invalid",
            Self::Runtime => "runtime",
            Self::Install => "install",
        }
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn version(s: &str) -> Option<[u16; 3]> {
    let parts: Vec<_> = s.split('.').collect();
    let mut numbers = [0; 3];
    if parts.len() != 3 {
        return None;
    }
    for (part, field) in parts.iter().zip(&mut numbers) {
        if part.is_empty()
            || (part.starts_with('0') && part.len() > 1)
            || !part.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        *field = part.parse().ok()?;
    }
    Some(numbers)
}

#[derive(Deserialize, Debug)]
struct Asset {
    id: u64,
    name: String,
    size: usize,
    state: String,
    digest: Option<String>,
}
impl Asset {
    fn load(&self, client: &Client) -> Result<Vec<u8>> {
        let bytes = client.get(Endpoint::Asset(self.id), self.size)?;
        self.validate(&bytes)?;
        Ok(bytes)
    }
    fn validate(&self, bytes: &[u8]) -> Result<()> {
        if bytes.len() != self.size
            || self
                .digest
                .as_ref()
                .is_some_and(|d| *d != format!("sha256:{}", digest(bytes)))
        {
            return Err(Failure::Invalid);
        }
        Ok(())
    }
}

#[derive(Deserialize, Debug)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
struct Selection {
    version: String,
    metadata: Asset,
    binary: Asset,
}
fn select(bytes: &[u8], current: &str) -> Result<Option<Selection>> {
    let release: Release = serde_json::from_slice(bytes).map_err(|_| Failure::Invalid)?;
    let v = release.tag_name.strip_prefix('v').ok_or(Failure::Invalid)?;
    let new = version(v).ok_or(Failure::Invalid)?;
    if release.draft || release.prerelease {
        return Err(Failure::Invalid);
    }
    if new <= version(current).ok_or(Failure::Invalid)? {
        return Ok(None);
    }
    let mut assets = release.assets;
    let mut asset = |ext: &str, min: usize, max: usize| {
        let name = format!("Rift-{v}-windows-x64.{ext}");
        let i = assets
            .iter()
            .position(|a| a.name == name)
            .ok_or(Failure::Incomplete)?;
        let a = assets.swap_remove(i);
        if a.state != "uploaded"
            || a.id == 0
            || !(min..=max).contains(&a.size)
            || assets.iter().any(|b| b.name == name || b.id == a.id)
        {
            return Err(Failure::Invalid);
        }
        Ok(a)
    };
    Ok(Some(Selection {
        version: v.to_string(),
        metadata: asset("json", 1, MAX_MANIFEST)?,
        binary: asset("exe", 4096, MAX_EXE)?,
    }))
}

pub(crate) struct Offer {
    manifest: Manifest,
    binary: Asset,
    client: Client,
}
pub(crate) struct Package {
    manifest: Manifest,
    bytes: Vec<u8>,
}
pub(crate) enum Output {
    NonePublished,
    Current,
    Available(Box<Offer>),
    Ready(Package),
}

fn latest(client: &Client) -> Result<Option<Vec<u8>>> {
    match client.get(Endpoint::Latest, MAX_METADATA) {
        Ok(data) => Ok(Some(data)),
        Err(Failure::Missing) => {
            // A private repo and a repo with no published releases both
            // produce 404. Confirm read access instead of reporting success.
            match client.get(Endpoint::List, MAX_METADATA) {
                Ok(data) if serde_json::from_slice::<Vec<Value>>(&data).is_ok() => Ok(None),
                Ok(_) => Err(Failure::Invalid),
                Err(Failure::Missing) => Err(Failure::Access),
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}

fn check() -> Result<Output> {
    check_with(Client::detect(), Manifest::parse)
}

fn check_with(
    mut client: Client,
    verify_manifest: impl FnOnce(&[u8], &str) -> Result<Manifest>,
) -> Result<Output> {
    let release = match latest(&client) {
        Err(Failure::Access | Failure::Offline) if matches!(client, Client::Private(_)) => {
            client = Client::Public;
            latest(&client)?
        }
        r => r?,
    };
    let Some(json) = release else {
        return Ok(Output::NonePublished);
    };
    let Some(selected) = select(&json, CURRENT)? else {
        return Ok(Output::Current);
    };
    let metadata = selected.metadata.load(&client)?;
    let manifest = verify_manifest(&metadata, &selected.version)?;
    if manifest.size != selected.binary.size
        || selected
            .binary
            .digest
            .as_ref()
            .is_some_and(|d| *d != format!("sha256:{}", manifest.sha256))
    {
        return Err(Failure::Invalid);
    }
    Ok(Output::Available(Box::new(Offer {
        manifest,
        binary: selected.binary,
        client,
    })))
}

fn download(offer: Offer) -> Result<Output> {
    let bytes = offer.binary.load(&offer.client)?;
    if !offer.manifest.matches(&bytes) {
        return Err(Failure::Invalid);
    }
    Ok(Output::Ready(Package {
        manifest: offer.manifest,
        bytes,
    }))
}

// Read-only diagnostics. Neither command can replace files or start the GUI.
pub fn diagnose() -> std::result::Result<(), String> {
    use std::io::Write;
    let status = match check().map_err(|e| e.code().to_string())? {
        Output::NonePublished => "no-release".into(),
        Output::Current => "current".into(),
        Output::Available(o) => format!("available {}", o.manifest.version),
        Output::Ready(_) => unreachable!(),
    };
    let _ = writeln!(std::io::stdout(), "Rift {CURRENT} {status}");
    Ok(())
}

pub fn verify_local() -> std::result::Result<(), String> {
    let directory = env::args_os().nth(2).ok_or("missing asset folder")?;
    let dir = Path::new(&directory);
    let load = |ext: &str, max: usize| {
        let path = dir.join(format!("Rift-{CURRENT}-windows-x64.{ext}"));
        let meta = path.symlink_metadata().map_err(|_| "missing asset")?;
        if !meta.is_file() || meta.len() > max as u64 {
            return Err("unexpected asset");
        }
        fs::read(path).map_err(|_| "unreadable asset")
    };
    let manifest = Manifest::parse(&load("json", MAX_MANIFEST)?, CURRENT).map_err(|e| e.code())?;
    if !manifest.matches(&load("exe", MAX_EXE)?) {
        return Err("file mismatch".into());
    }
    Ok(())
}

enum State {
    Idle,
    Checking,
    Downloading(String),
    Done(Result<Output>),
}

pub struct Updater {
    state: State,
    generation: u64,
    next: Instant,
    last: Option<String>,
    auto: bool,
    enabled: bool,
}

impl Updater {
    pub fn new(auto: bool, enabled: bool, root: &Path) -> Self {
        let failed = enabled && root.join("update-failed").is_file();
        Self {
            state: if failed {
                State::Done(Err(Failure::Install))
            } else {
                State::Idle
            },
            generation: 0,
            next: Instant::now() + if failed { INTERVAL } else { DELAY },
            last: None,
            auto,
            enabled,
        }
    }

    pub fn configure(&mut self, auto: bool) {
        if self.auto != auto {
            self.auto = auto;
            self.clear();
            self.next = Instant::now() + DELAY;
        }
    }

    fn clear(&mut self) {
        // Ignore late network replies after opt-out. The only copy of a
        // pending package is in memory. Dropping it cancels installation.
        self.generation += 1;
        self.state = State::Idle;
    }

    fn can_check(&self) -> bool {
        self.enabled
            && !matches!(
                self.state,
                State::Checking | State::Downloading(_) | State::Done(Ok(Output::Ready(_)))
            )
    }

    pub fn tick(&mut self, proxy: &Proxy, idle: bool) {
        if self.auto && idle && self.can_check() && Instant::now() >= self.next {
            self.request(proxy, "check_update");
        }
    }

    pub fn request(&mut self, proxy: &Proxy, action: &str) {
        if !self.enabled {
            return;
        }
        let offer = match action {
            "check_update" if self.can_check() => {
                self.state = State::Checking;
                None
            }
            "prepare_update" if matches!(self.state, State::Done(Ok(Output::Available(_)))) => {
                let State::Done(Ok(Output::Available(offer))) =
                    std::mem::replace(&mut self.state, State::Idle)
                else {
                    unreachable!()
                };
                self.state = State::Downloading(offer.manifest.version.clone());
                Some(*offer)
            }
            "skip_update" if matches!(self.state, State::Done(Ok(Output::Ready(_)))) => {
                self.clear();
                self.next = Instant::now() + INTERVAL;
                return;
            }
            _ => return,
        };
        self.generation += 1;
        let generation = self.generation;
        let proxy = proxy.clone();
        thread::spawn(move || {
            let result = offer.map_or_else(check, download);
            let _ = proxy.send_event(Msg::Update(generation, result));
        });
    }

    pub fn accept(&mut self, proxy: &Proxy, generation: u64, result: Result<Output>) {
        if self.generation != generation || !self.enabled {
            return;
        }
        self.next = Instant::now() + INTERVAL;
        self.last = Some(chrono::Local::now().format("%H:%M").to_string());
        self.state = State::Done(result);
        if self.auto {
            self.request(proxy, "prepare_update");
        }
    }

    pub fn info(&self) -> Value {
        let (status, latest, size) = match &self.state {
            State::Idle => ("idle", "", 0),
            State::Checking => ("checking", "", 0),
            State::Downloading(v) => ("downloading", v.as_str(), 0),
            State::Done(Ok(Output::NonePublished)) => ("empty", "", 0),
            State::Done(Ok(Output::Current)) => ("current", "", 0),
            State::Done(Ok(Output::Available(o))) => {
                ("available", o.manifest.version.as_str(), o.manifest.size)
            }
            State::Done(Ok(Output::Ready(p))) => {
                ("ready", p.manifest.version.as_str(), p.manifest.size)
            }
            State::Done(Err(e)) => (e.code(), "", 0),
        };
        json!({"status":status,"latest":latest,"size":size,"last":self.last,"enabled":self.enabled})
    }

    pub fn finish(&mut self, root: &Path) {
        if !self.enabled {
            return;
        }
        let State::Done(Ok(Output::Ready(package))) =
            std::mem::replace(&mut self.state, State::Idle)
        else {
            return;
        };
        let marker = root.join("update-failed");
        if install::install(package).is_ok() {
            let _ = fs::remove_file(marker);
        } else {
            let _ = fs::File::create_new(marker);
        }
    }
}
