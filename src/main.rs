#![cfg_attr(not(test), windows_subsystem = "windows")]
mod apps;
mod audio;
mod capture_runtime;
mod export;
mod game_capture;
mod games;
mod glyph;
mod guard;
mod library;
mod mux;
mod notice;
mod obs;
mod system;
mod update;
mod verify24;
mod video;
mod view;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
use system::{Keys, Tray};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::WindowExtWindows,
    window::{Icon, Theme, Window, WindowBuilder},
};
type Proxy = EventLoopProxy<Msg>;
type ResultS<T> = Result<T, String>;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    lang: String,
    audio_mode: String,
    extra: Vec<String>,
    blocked: Vec<String>,
    alerts: bool,
    auto_update: bool,
    login: bool,
    background: bool,
    onboarded: bool,
    display: u32,
    fps: u32,
    height: u32,
    mbps: u32,
    rate_version: u32,
    seconds: u32,
    cursor: bool,
    desktop: bool,
    mic: bool,
    key: u32,
    copy: bool,
    sound: bool,
    names: [String; 3],
    devices: [String; 2],
    app_mode: bool,
    apps: [String; 2],
    app_ids: [u32; 2],
    gains: [u32; 3],
    separate: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: "de".into(),
            audio_mode: "game".into(),
            extra: vec![],
            blocked: vec![],
            alerts: true,
            auto_update: true,
            login: false,
            background: true,
            onboarded: false,
            display: 0,
            fps: 60,
            height: 0,
            mbps: 0,
            rate_version: 1,
            seconds: 30,
            cursor: true,
            desktop: true,
            mic: false,
            key: 8,
            copy: false,
            sound: false,
            names: Default::default(),
            devices: Default::default(),
            app_mode: false,
            apps: Default::default(),
            app_ids: [0, 0],
            gains: [100, 100, 100],
            separate: true,
        }
    }
}
impl Settings {
    // Pre-0.3 profiles used a fixed 18 Mbit/s for every resolution and FPS.
    // Only migrate that old default. Explicit choices (including 18 made in
    // this release) survive reload. No write on startup.
    fn stored(value: &Value) -> Option<Self> {
        let mut cfg: Self = serde_json::from_value(value.clone()).ok()?;
        if value.get("rate_version").is_none() && cfg.mbps == 18 {
            cfg.mbps = 0;
        }
        cfg.valid().then_some(cfg)
    }
    fn valid(&self) -> bool {
        matches!(self.lang.as_str(), "de" | "en")
            && matches!(
                self.audio_mode.as_str(),
                "game" | "discord" | "pc" | "custom" | "off"
            )
            && self.extra.len() <= 256
            && self.blocked.len() <= 256
            && self.extra.iter().chain(&self.blocked).all(|s| {
                s.to_ascii_lowercase().ends_with(".exe")
                    && s.len() < 256
                    && !s.contains(['/', '\\', ':'])
            })
            && matches!(self.fps, 30 | 60 | 120)
            && matches!(self.height, 0 | 720 | 1080 | 1440)
            && matches!(
                self.mbps,
                0 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 18 | 25 | 35 | 50 | 80
            )
            && matches!(self.seconds, 15 | 30 | 45 | 60 | 90 | 120)
            && self.gains.iter().all(|v| *v <= 200)
            && self.devices.iter().all(|d| d.len() < 1024)
            && self
                .names
                .iter()
                .all(|s| s.chars().count() <= 32 && !s.chars().any(|c| c.is_control()))
            && self.apps.iter().all(|s| {
                s.len() <= 256 && !s.chars().any(|c| c.is_control() || matches!(c, '/' | '\\'))
            })
            && (self.apps[0].is_empty() || !self.apps[0].eq_ignore_ascii_case(&self.apps[1]))
            && self.display <= 7
            && system::key(self.key).is_some()
    }
    fn capture_changed(&self, n: &Settings) -> bool {
        self.display != n.display
            || self.fps != n.fps
            || self.seconds != n.seconds
            || self.height != n.height
            || self.mbps != n.mbps
            || self.cursor != n.cursor
            || self.devices != n.devices
            || self.mic != n.mic
            || self.audio_mode != n.audio_mode
            || self.names != n.names
            || self.apps != n.apps
            || self.app_ids != n.app_ids
    }
    fn video(&self, demo: bool) -> video::Config {
        video::Config {
            hwnd: None,
            fullscreen: None,
            display: self.display,
            fps: self.fps,
            height: self.height,
            mbps: self.mbps,
            adaptive: self.mbps == 0,
            seconds: self.seconds,
            cursor: self.cursor,
            demo,
        }
    }
}

struct Recording {
    video: video::Video,
    tracks: [Option<(audio::Audio, String)>; 3],
    warnings: Vec<String>,
}
impl Recording {
    fn start(
        cfg: Settings,
        tool: PathBuf,
        demo: bool,
        game: Option<games::Game>,
        automatic: bool,
    ) -> ResultS<Self> {
        let mut c = cfg.video(demo);
        c.hwnd = game.as_ref().map(|g| g.hwnd);
        if game.as_ref().is_some_and(|g| !games::alive(g)) {
            return Err("Spielfenster geschlossen.".into());
        }
        if let Some(g) = game
            .as_ref()
            .filter(|g| automatic && games::screen_sized(g))
        {
            if !games::focused(g) {
                return Err(video::FOCUS_LOST.into());
            }
            if games::fullscreen_candidate(g, &cfg.extra, &cfg.blocked) {
                if let Some((output, monitor)) = guard::target(g.hwnd, g.pid) {
                    c.fullscreen = Some(video::Fullscreen {
                        hwnd: g.hwnd,
                        pid: g.pid,
                        monitor,
                        output,
                        // The native GLFW window in Geometry Dash provides
                        // no WGC window frames on the affected setup.
                        window_first: !g.exe.eq_ignore_ascii_case("GeometryDash.exe"),
                    });
                }
            }
        }
        let video = video::Video::start(&tool, c)?;
        let mut rec = Self {
            video,
            tracks: [None, None, None],
            warnings: vec![],
        };
        if demo {
            return Ok(rec);
        }
        let en = cfg.lang == "en";
        let mode = cfg.audio_mode.as_str();
        let apps = if matches!(mode, "custom" | "discord") {
            apps::list()
        } else {
            vec![]
        };
        for i in 0..3 {
            let (label, result) = if i == 2 {
                if !cfg.mic {
                    continue;
                }
                (
                    if en { "Microphone" } else { "Mikrofon" }.to_owned(),
                    audio::Audio::device(true, &cfg.devices[1], cfg.seconds),
                )
            } else if mode == "pc" {
                if i != 0 {
                    continue;
                }
                (
                    if en { "PC audio" } else { "PC-Ton" }.to_owned(),
                    audio::Audio::device(false, &cfg.devices[0], cfg.seconds),
                )
            } else if matches!(mode, "game" | "discord") && i == 0 {
                let Some(g) = game.as_ref() else {
                    rec.warnings.push(
                        if en {
                            "No game audio in desktop mode. Select PC audio in Audio."
                        } else {
                            "Kein Spielton im Bildschirmmodus. Wähle unter Audio den PC-Ton."
                        }
                        .into(),
                    );
                    continue;
                };
                (
                    if en { "Game" } else { "Spiel" }.to_owned(),
                    audio::Audio::application(g.pid, cfg.seconds),
                )
            } else if mode == "custom" || mode == "discord" {
                let is_chat = mode == "discord";
                let name = if is_chat {
                    "Discord.exe"
                } else {
                    cfg.apps[i].as_str()
                };
                if name.is_empty() {
                    continue;
                }
                let candidates: Vec<u32> = apps
                    .iter()
                    .filter(|(n, _)| {
                        n.eq_ignore_ascii_case(name)
                            || (is_chat
                                && matches!(
                                    n.to_ascii_lowercase().as_str(),
                                    "discordcanary.exe" | "discordptb.exe"
                                ))
                    })
                    .map(|(_, pid)| *pid)
                    .collect();
                let pid = if candidates.len() == 1 || is_chat {
                    candidates.first().copied()
                } else {
                    candidates.into_iter().find(|pid| *pid == cfg.app_ids[i])
                };
                let Some(pid) = pid else {
                    rec.warnings.push(if is_chat{
                        if en{"Discord.exe not running. Waiting for Discord…".into()}else{"Discord.exe läuft nicht. Rift wartet auf Discord …".into()}
                    }else if en{format!("{name} unavailable. Open it and reapply your audio settings.")}else{format!("{name} nicht verfügbar. Öffne die App und übernimm die Audioeinstellungen erneut.")});
                    continue;
                };
                (
                    name.strip_suffix(".exe").unwrap_or(name).to_owned(),
                    audio::Audio::application(pid, cfg.seconds),
                )
            } else {
                continue;
            };
            let label = if cfg.names[i].trim().is_empty() {
                label
            } else {
                cfg.names[i].trim().to_owned()
            };
            match result {
                Ok(track) => rec.tracks[i] = Some((track, label)),
                Err(err) => rec.warnings.push(format!("{label} nicht verfügbar. {err}")),
            }
        }
        Ok(rec)
    }
}
enum Msg {
    Action(Value),
    Update(u64, Result<update::Output, update::Failure>),
    Key(u32),
    Started(u64, ResultS<Recording>),
    Apps(Value),
    Games(Value),
    Chat(u64, Option<audio::Audio>),
    Restore,
    Listed(Value),
    Done {
        edit: bool,
        event: Option<(String, f64)>,
        result: ResultS<PathBuf>,
        time: Duration,
    },
}
impl Msg {
    fn action(op: &str) -> Self {
        Self::Action(json!({"op":op}))
    }
}
struct App {
    window: Window,
    web: Option<wry::WebView>,
    context: Option<wry::WebContext>,
    tray: Tray,
    keys: Keys,
    proxy: Proxy,
    cfg: Settings,
    updater: update::Updater,
    root: PathBuf,
    dir: PathBuf,
    tool: Option<PathBuf>,
    session: Option<Recording>,
    starting: bool,
    saving: u8,
    paused: bool,
    ticket: u64,
    game: Option<games::Game>,
    failed: Option<Instant>,
    next_scan: Instant,
    hidden_since: Option<Instant>,
    fullscreen_peak: Option<(f64, usize, bool, &'static str)>,
    exporting: bool,
    scanning: bool,
    rescan: bool,
    closing: bool,
    initialized: bool,
    issue: String,
    saved: String,
    demo: bool,
    check: bool,
    report: Option<Value>,
    probe: Option<u32>,
    chat_poll: Instant,
    chat_pending: bool,
    start: Instant,
    first_frame: Option<Duration>,
    arm_time: Instant,
}
impl App {
    fn new(
        window: Window,
        proxy: Proxy,
        root: PathBuf,
        dir: PathBuf,
        demo: bool,
        check: bool,
        start: Instant,
    ) -> ResultS<Self> {
        let stored = fs::read(root.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        let mut cfg = stored
            .as_ref()
            .and_then(Settings::stored)
            .unwrap_or_default();
        // A 0.1 profile was created before automatic window capture existed.
        // Confirm the new behavior once before arming any saved audio sources.
        if stored
            .as_ref()
            .is_some_and(|v| v.get("audio_mode").is_none())
        {
            cfg.onboarded = false;
            cfg.audio_mode = if cfg.app_mode {
                "custom"
            } else if cfg.desktop {
                "game"
            } else {
                "off"
            }
            .into();
        }
        let mut tray = Tray::new(proxy.clone())?;
        tray.set_english(cfg.lang == "en");
        let isolated =
            env::args().any(|a| a == "--verify-game" || (check && a == "--isolated-keys"));
        let keys = Keys::new(proxy.clone(), isolated)?;
        let mut issue = String::new();
        if keys.toggle.is_none() && !isolated {
            issue.push_str(" Strg + Umschalt + F8 ist belegt.")
        }
        let tool = mux::locate();
        if tool.is_none() {
            issue="FFmpeg oder FFprobe fehlt. Entpacke Rift Portable vollständig und starte Rift neu.".into();
        }
        let updates_enabled =
            !demo && !check && !isolated && !env::args().any(|a| a == "--bench-tray");
        let updater = update::Updater::new(cfg.auto_update, updates_enabled, &root);
        Ok(Self {
            window,
            proxy,
            root,
            dir,
            tray,
            keys,
            cfg,
            updater,
            tool,
            session: None,
            starting: false,
            saving: 0,
            paused: false,
            ticket: 0,
            game: None,
            failed: None,
            next_scan: Instant::now(),
            hidden_since: None,
            fullscreen_peak: None,
            exporting: false,
            scanning: false,
            rescan: false,
            closing: false,
            initialized: false,
            issue,
            saved: String::new(),
            context: None,
            web: None,
            demo,
            check,
            report: None,
            probe: None,
            chat_poll: Instant::now(),
            chat_pending: false,
            start,
            first_frame: None,
            arm_time: Instant::now(),
        })
    }
    fn show(&mut self) -> ResultS<()> {
        if self.web.is_none() {
            let mut context = wry::WebContext::new(Some(self.root.join("WebView")));
            let web = view::build(&self.window, &mut context, &self.dir, self.proxy.clone())?;
            self.context = Some(context);
            self.web = Some(web);
        }
        self.window.set_minimized(false);
        self.window.set_visible(true);
        self.window.set_focus();
        Ok(())
    }
    fn hide(&mut self) {
        self.initialized = false;
        self.window.set_visible(false);
        self.web = None;
        self.context = None;
    }
    fn send(&self, event: &str, v: Value) {
        if let Some(web) = &self.web {
            let _ = web.evaluate_script(&format!("window.rift?.('{event}',{v})"));
        }
    }
    fn message(&self, text: &str, bad: bool) {
        self.send("toast", json!({"text":text,"error":bad}));
        if self.web.is_none() {
            let tip: String = text.chars().take(105).collect();
            let _ = self.tray.tray.set_tooltip(Some(format!("Rift · {tip}")));
        }
    }
    fn fail(&mut self, msg: String) {
        self.issue = msg.clone();
        if self.web.is_none() {
            self.popup("Rift", &msg, true)
        }
        self.message(&msg, true);
    }
    fn list(&mut self) {
        if self.web.is_none() {
            return;
        }
        if self.scanning {
            self.rescan = true;
            return;
        }
        self.scanning = true;
        let dir = self.dir.clone();
        let tool = self
            .tool
            .clone()
            .unwrap_or_else(|| PathBuf::from("ffmpeg.exe"));
        let proxy = self.proxy.clone();
        thread::spawn(move || {
            let _ = proxy.send_event(Msg::Listed(library::scan(&dir, &tool)));
        });
    }

    fn active(&self) -> bool {
        self.starting || self.session.is_some()
    }
    fn popup(&self, title: &str, detail: &str, bad: bool) {
        // A topmost notification can disrupt presentation or end up in the
        // recording. Keep the existing tray, UI and optional sound feedback.
        if self
            .game
            .as_ref()
            .is_some_and(|g| games::focused(g) && games::screen_sized(g))
        {
            return;
        }
        if !self.check && self.probe.is_none() && (self.cfg.alerts || bad) {
            notice::show(self.game.as_ref().map(|g| g.hwnd), title, detail, bad)
        }
    }
    fn stop_capture(&mut self) {
        self.session = None;
        self.game = None;
        self.failed = None;
        self.hidden_since = None;
        self.next_scan = Instant::now();
        self.keys.release();
        self.first_frame = None;
        self.ticket = self.ticket.wrapping_add(1);
        self.starting = false;
    }
    fn start_capture(&mut self, game: Option<games::Game>) -> ResultS<()> {
        if self.active() {
            return Ok(());
        }
        let tool = self.tool.clone().ok_or("FFmpeg wurde nicht gefunden.")?;
        self.issue = self.keys.assign(self.cfg.key).err().unwrap_or_default();
        self.game = game.clone();
        self.fullscreen_peak = None;
        self.starting = true;
        self.ticket = self.ticket.wrapping_add(1);
        let id = self.ticket;
        self.first_frame = None;
        self.arm_time = Instant::now();
        self.chat_pending = false;
        self.chat_poll = Instant::now() + Duration::from_secs(4);
        let proxy = self.proxy.clone();
        let cfg = self.cfg.clone();
        let demo = self.demo;
        let automatic = !demo && self.probe.is_none();
        thread::spawn(move || {
            let _ = proxy.send_event(Msg::Started(
                id,
                Recording::start(cfg, tool, demo, game, automatic),
            ));
        });
        Ok(())
    }
    fn toggle(&mut self) -> ResultS<()> {
        if !self.cfg.onboarded {
            return self.show();
        }
        if self.demo {
            if self.active() {
                self.stop_capture();
                return Ok(());
            }
            return self.start_capture(None);
        }
        if self.paused {
            self.paused = false;
            self.issue.clear();
            self.failed = None;
            self.popup(
                "Rift",
                if self.cfg.lang == "en" {
                    "Looking for games"
                } else {
                    "Spielerkennung aktiv"
                },
                false,
            );
            self.detect();
        } else {
            self.stop_capture();
            self.paused = true;
            self.popup(
                "Rift",
                if self.cfg.lang == "en" {
                    "Capture paused"
                } else {
                    "Aufnahme pausiert"
                },
                false,
            )
        }
        Ok(())
    }
    fn capture_error(&mut self, err: String) {
        let game = self.game.take();
        self.stop_capture();
        self.game = game.filter(games::alive);
        if let Some(g) = &self.game {
            if err == video::FOCUS_LOST
                || !games::drawable(g)
                || (games::screen_sized(g) && !games::focused(g))
            {
                self.issue.clear();
                return;
            }
            self.failed = Some(Instant::now());
        }
        let err = if let Some(detail) = err.strip_prefix(video::FULLSCREEN_FAILED) {
            let code = detail.split_whitespace().last().unwrap_or("STREAM");
            if self.cfg.lang == "en" {
                format!("Fullscreen capture was interrupted. Rift will reconnect automatically. ({code})")
            } else {
                format!("Die Vollbildaufnahme wurde unterbrochen. Rift verbindet sich automatisch neu. ({code})")
            }
        } else if self.game.is_some() && err.contains("Kein aktuelles Videobild.") {
            if self.cfg.lang == "en" {
                "The game isn't sending frames. Return to the game. If the problem persists, try borderless mode.".to_owned()
            } else {
                "Kein Bild vom Spiel. Wechsle zurück ins Spiel. Bleibt das Bild aus, probiere den randlosen Fenstermodus.".to_owned()
            }
        } else {
            err
        };
        self.issue = err.clone();
        // The visible status banner contains the same information. Do not
        // overlay a second toast or change fullscreen presentation.
        if self.web.is_some() {
            return;
        }
        self.message(&err, true);
        self.popup(
            if self.cfg.lang == "en" {
                "Unable to clip"
            } else {
                "Clip nicht möglich"
            },
            &err,
            true,
        )
    }
    fn detect(&mut self) {
        if self.closing || self.demo || self.paused || !self.cfg.onboarded {
            return;
        }
        if self.cfg.audio_mode == "discord"
            && self.session.as_ref().is_some_and(|r| r.tracks[1].is_none())
            && !self.chat_pending
            && Instant::now() >= self.chat_poll
        {
            self.chat_pending = true;
            let tx = self.proxy.clone();
            let id = self.ticket;
            let seconds = self.cfg.seconds;
            thread::spawn(move || {
                let track = apps::list()
                    .into_iter()
                    .find(|(name, _)| {
                        matches!(
                            name.to_ascii_lowercase().as_str(),
                            "discord.exe" | "discordcanary.exe" | "discordptb.exe"
                        )
                    })
                    .and_then(|(_, pid)| audio::Audio::application(pid, seconds).ok());
                let _ = tx.send_event(Msg::Chat(id, track));
            });
        }
        if self.active() && self.game.is_none() {
            return;
        }
        if self.game.as_ref().is_some_and(|g| !games::alive(g)) {
            self.stop_capture();
            self.issue.clear();
        }
        let mut candidate = games::foreground(&self.cfg.extra, &self.cfg.blocked, self.probe);
        let current_ready = self.game.as_ref().is_some_and(games::drawable);
        // Keep a known window across Alt+Tab. Search for a replacement if
        // fullscreen recreated the HWND, or if an overlay owns the focus.
        if candidate.is_none() && !current_ready && Instant::now() >= self.next_scan {
            self.next_scan = Instant::now() + Duration::from_millis(1500);
            candidate = games::background(
                &self.cfg.extra,
                &self.cfg.blocked,
                self.probe,
                self.game.as_ref().map(|g| g.pid),
            );
        }
        if let Some(g) = candidate {
            if let Some(pid) = self.probe {
                if pid != g.pid || !g.exe.eq_ignore_ascii_case("RiftProbeGame.exe") {
                    return;
                }
            }
            if self.game.as_ref() != Some(&g) {
                self.stop_capture();
                self.issue.clear();
                self.fullscreen_peak = None;
                self.game = Some(g);
            }
        }
        let Some(g) = self.game.as_ref() else {
            return;
        };
        if self.probe.is_none()
            && !games::focused(g)
            && (games::screen_sized(g)
                || self
                    .session
                    .as_ref()
                    .is_some_and(|r| r.video.fullscreen.is_some()))
        {
            if self.active() {
                let parked = self.game.take();
                self.stop_capture();
                self.game = parked;
            }
            self.failed = None;
            self.issue.clear();
            return;
        }
        if !games::drawable(g) {
            // Give fast focus switches a short grace period to keep the buffer.
            // After that stop both audio and video, retaining only the identity.
            if self.active() {
                if self.hidden_since.get_or_insert_with(Instant::now).elapsed()
                    < Duration::from_millis(1800)
                {
                    return;
                }
                let parked = self.game.take();
                self.stop_capture();
                self.game = parked;
            }
            self.issue.clear();
            self.failed = None;
            return;
        }
        self.hidden_since = None;
        // GLFW can switch to fullscreen without recreating the HWND.
        if self.probe.is_none()
            && self
                .session
                .as_ref()
                .is_some_and(|r| r.video.fullscreen.is_none())
            && games::fullscreen_candidate(g, &self.cfg.extra, &self.cfg.blocked)
            && guard::target(g.hwnd, g.pid).is_some()
        {
            let game = self.game.take();
            self.stop_capture();
            self.game = game;
        }
        if self.active() || self.tool.is_none() {
            return;
        }
        if self
            .failed
            .is_some_and(|at| at.elapsed() < Duration::from_secs(3))
        {
            return;
        }
        self.failed = None;
        if let Err(e) = self.start_capture(self.game.clone()) {
            self.capture_error(e)
        }
    }
    fn update_settings(&mut self, cfg: Settings) -> ResultS<()> {
        if !cfg.valid() {
            return Err("Ungültige Einstellungen.".into());
        }
        let was_active = self.active();
        let old_key = self.cfg.key;
        let game = self.game.clone();
        self.keys.assign(cfg.key)?;
        if !was_active {
            self.keys.release()
        }
        let changed_login = cfg.login != self.cfg.login && !self.demo;
        let write = || -> ResultS<()> {
            if changed_login {
                system::login(cfg.login)?
            }
            let tmp = self.root.join("settings.tmp");
            let r = fs::write(&tmp, serde_json::to_vec_pretty(&cfg).unwrap())
                .and_then(|_| fs::rename(tmp, self.root.join("settings.json")));
            if let Err(e) = r {
                if changed_login {
                    let _ = system::login(self.cfg.login);
                }
                return Err(e.to_string());
            }
            Ok(())
        };
        if let Err(e) = write() {
            if was_active {
                let _ = self.keys.assign(old_key);
            }
            return Err(e);
        }
        let update_only = cfg.auto_update != self.cfg.auto_update
            && cfg
                == (Settings {
                    auto_update: cfg.auto_update,
                    ..self.cfg.clone()
                });
        let restart = self.cfg.capture_changed(&cfg)
            || (!update_only
                && self.session.as_ref().is_some_and(|r| {
                    !r.warnings.is_empty()
                        || r.tracks.iter().flatten().any(|(t, _)| t.error().is_some())
                }));
        let banned = game
            .as_ref()
            .is_some_and(|g| cfg.blocked.iter().any(|b| b.eq_ignore_ascii_case(&g.exe)));
        if !was_active && self.game.is_some() {
            self.stop_capture();
        }
        self.next_scan = Instant::now();
        self.updater.configure(cfg.auto_update);
        self.cfg = cfg;
        self.tray.set_english(self.cfg.lang == "en");
        self.issue.clear();
        self.failed = None;
        self.send("configured", json!(self.cfg));
        if was_active && (restart || banned) {
            self.stop_capture();
            if !banned
                && game
                    .as_ref()
                    .is_some_and(|g| games::screen_sized(g) && !games::focused(g))
            {
                self.game = game;
                return Ok(());
            }
            if !banned {
                self.start_capture(game)?;
                self.message(
                    if self.cfg.lang == "en" {
                        "Changes applied. New clip buffer started."
                    } else {
                        "Übernommen. Der Clip-Puffer startet neu."
                    },
                    false,
                );
                return Ok(());
            }
        }
        self.message("Einstellungen gespeichert.", false);
        self.detect();
        Ok(())
    }
    fn pulse(&mut self) {
        let mut s = self.session.as_ref().map(|r| r.video.stats());
        if let Some(error) = s.as_ref().and_then(|s| s.error.clone()) {
            if self.game.as_ref().is_some_and(|g| !games::alive(g)) {
                self.stop_capture()
            } else {
                self.capture_error(error)
            }
            s = None;
        }
        let duration = s.as_ref().map_or(0., |s| s.duration);
        let ready = s.as_ref().is_some_and(|s| s.ready) && self.hidden_since.is_none();
        let recovering = s.as_ref().is_some_and(|s| s.recovering) && self.hidden_since.is_none();
        let guarded = self
            .session
            .as_ref()
            .is_some_and(|rec| rec.video.fullscreen.is_some());
        let backend = if guarded {
            match s.as_ref().and_then(|v| v.encoder.split_whitespace().next()) {
                Some("Window") => Some("Window"),
                Some("OBS") => Some("OBS"),
                Some("WGC") => Some("WGC"),
                Some("DXGI") => Some("DXGI"),
                _ => None,
            }
        } else {
            None
        };
        if let Some(api) = backend.filter(|_| ready) {
            self.fullscreen_peak = Some((
                duration,
                s.as_ref().map_or(0, |v| v.bytes),
                self.keys.current.is_some(),
                api,
            ));
        }
        if ready && self.first_frame.is_none() {
            self.first_frame = Some(self.arm_time.elapsed());
            if let Some(game) = &self.game {
                let en = self.cfg.lang == "en";
                let detail = if !self.issue.is_empty() {
                    self.issue.clone()
                } else if let Some(w) = self.session.as_ref().and_then(|r| r.warnings.first()) {
                    w.clone()
                } else if en {
                    format!(
                        "Press F{} to save the last {} s",
                        self.cfg.key, self.cfg.seconds
                    )
                } else {
                    format!(
                        "F{} speichert die letzten {} s",
                        self.cfg.key, self.cfg.seconds
                    )
                };
                self.popup(&game.name, &detail, !self.issue.is_empty());
            }
        }
        let hot = if !self.active() || self.keys.current.is_some() {
            format!("F{}", self.cfg.key)
        } else {
            "Hotkey belegt".into()
        };
        let failed = self.game.is_some() && (self.failed.is_some() || self.tool.is_none());
        let waiting =
            self.game.is_some() && !failed && (self.hidden_since.is_some() || !self.active());
        let game_status = self.game.as_ref().filter(|_| failed || waiting).map(|g| {
            let state = match (failed, self.cfg.lang == "en") {
                (true, true) => "Capture unavailable",
                (true, false) => "Aufnahme nicht verfügbar",
                (false, true) => "Return to game to resume",
                (false, false) => "Zurück ins Spiel zum Fortsetzen",
            };
            format!("{} · {state}", g.name.chars().take(36).collect::<String>())
        });
        self.tray.update(
            self.active(),
            ready,
            &hot,
            self.saving >= 3,
            self.paused,
            game_status.as_deref(),
        );
        if !self.initialized {
            return;
        }
        let mut levels = [0f32; 3];
        let mut connected = [false; 3];
        let mut warnings = Vec::new();
        if let Some(r) = &self.session {
            warnings.extend(r.warnings.clone());
            for (i, t) in r.tracks.iter().enumerate() {
                if let Some((t, label)) = t {
                    levels[i] = t.level();
                    if let Some(e) = t.error() {
                        warnings.push(format!("{label} · {e}"))
                    } else {
                        connected[i] = true;
                    }
                }
            }
        }
        if !self.issue.is_empty() {
            warnings.push(self.issue.clone())
        }
        if self.tool.is_none() && self.issue.is_empty() {
            warnings.push(
                if self.cfg.lang == "en" {
                    "FFmpeg or FFprobe is missing. Extract the entire Rift Portable package and restart Rift."
                } else {
                    "FFmpeg oder FFprobe fehlt. Entpacke Rift Portable vollständig und starte Rift neu."
                }
                .to_string(),
            );
        }
        self.send("status",json!({
            "version":env!("CARGO_PKG_VERSION"),"rates":video::RATE_LADDER,"update":self.updater.info(),
            "activeRate":self.session.as_ref().map(|r|r.video.mbps),
            "waitingForWindow":waiting, "captureFailed":failed, "recovering":recovering,
            "monitorApi":backend.filter(|api|*api!="Window"),"lastFullscreen":self.fullscreen_peak,
            "active":self.active(),"starting":self.starting,"ready":ready,"duration":duration,
            "bytes":s.as_ref().map_or(0,|s|s.bytes),"encoder":s.as_ref().map(|s| &s.encoder),
            "levels":levels,"connected":connected,"cfg":self.cfg,"warnings":warnings,"saving":self.saving>0,"full":self.saving>=3,"game":self.game.as_ref().map(|g|&g.name),"gameExe":self.game.as_ref().map(|g|&g.exe),"paused":self.paused,"exporting":self.exporting,
            "hot":hot,"toggle":self.keys.toggle.is_some(),"isolated":self.keys.isolated(),"demo":self.demo,"saved":self.saved,"available":self.tool.is_some(),
            "first":self.first_frame.map(|d|d.as_millis()),"displays":self.window.available_monitors().count().max(1),
            "nativeHeight":self.session.as_ref().and_then(|r|r.video.native_height).or_else(||self.window.current_monitor().map(|m|m.size().height)).unwrap_or(1080),
        }));
    }
    fn path(&self, v: &Value) -> ResultS<PathBuf> {
        let name = v["file"].as_str().ok_or("Clip fehlt.")?;
        let path = self.dir.join(name);
        if library::valid(name)
            && fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && !m.is_symlink())
        {
            Ok(path)
        } else {
            Err("Clip nicht gefunden.".into())
        }
    }
    fn save(&mut self, sec: Option<u32>) -> ResultS<()> {
        if self.saving >= 3 {
            return Err("Ein Clip wird bereits gespeichert.".into());
        }
        let rec = self
            .session
            .as_ref()
            .ok_or("Noch kein Spielbild verfügbar.")?;
        let tool = self.tool.clone().ok_or("FFmpeg fehlt.")?;
        let snap = rec
            .video
            .snapshot(sec.unwrap_or(self.cfg.seconds).min(self.cfg.seconds))?;
        let separate = self.cfg.separate;
        let tracks = rec
            .tracks
            .iter()
            .zip(self.cfg.gains)
            .filter_map(|(t, gain)| t.as_ref().map(|(a, n)| (a.clone(), n.clone(), gain)))
            .collect();
        let proxy = self.proxy.clone();
        let file = self.dir.join(mux::filename(false));
        let dir = self.dir.clone();
        let title = self
            .game
            .as_ref()
            .map(|g| g.name.clone())
            .unwrap_or(if self.demo { "Test" } else { "Desktop" }.into());
        let display_name = title.clone();
        let seconds = snap.seconds;
        self.saving += 1;
        thread::spawn(move || {
            let t = Instant::now();
            let result = mux::save(&tool, &file, snap, tracks, separate).map(|_| {
                if let Some(f) = file.file_name().and_then(|n| n.to_str()) {
                    let _ = library::set_game(&dir, f, &title);
                }
                file
            });
            let _ = proxy.send_event(Msg::Done {
                edit: false,
                event: Some((display_name, seconds)),
                result,
                time: t.elapsed(),
            });
        });
        Ok(())
    }
    fn export(&mut self, v: &Value) -> ResultS<()> {
        if self.exporting {
            return Err("Ein Export läuft bereits.".into());
        }
        let file = self.path(v)?;
        let tool = self.tool.clone().ok_or("FFmpeg fehlt.")?;
        let edit = export::Edit {
            start: v["start"].as_f64().unwrap_or(-1.),
            end: v["end"].as_f64().unwrap_or(-1.),
            limit_mb: v["limit"].as_u64().unwrap_or(0) as u32,
            volume: v["volume"].as_f64().unwrap_or(1.),
            offsets: serde_json::from_value(v["offsets"].clone()).unwrap_or_default(),
            gains: serde_json::from_value(v["gains"].clone()).unwrap_or(None),
            track: v["track"].as_u64().unwrap_or(0) as u32,
            muted: v["muted"] == true,
            vertical: v["vertical"] == true,
        };
        let proxy = self.proxy.clone();
        let dest = self.dir.join(mux::filename(true));
        let dir = self.dir.clone();
        let tagged = file
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| library::game(&dir, n));
        self.exporting = true;
        thread::spawn(move || {
            let t = Instant::now();
            let result = export::export(&tool, &file, &dest, edit).map(|_| {
                if let Some(tag) = tagged {
                    if let Some(f) = dest.file_name().and_then(|n| n.to_str()) {
                        let _ = library::set_game(&dir, f, &tag);
                    }
                }
                dest
            });
            let _ = proxy.send_event(Msg::Done {
                edit: true,
                event: None,
                result,
                time: t.elapsed(),
            });
        });
        Ok(())
    }

    fn quit(&mut self) {
        self.closing = true;
        self.session = None;
        if self.saving > 0 || self.exporting {
            self.message("Rift beendet sich nach dem Speichern.", false)
        }
    }
    fn action(&mut self, v: Value) -> ResultS<()> {
        match v["op"].as_str().unwrap_or("") {
            "ready" => {
                self.initialized = true;
                if self.check {
                    if let Some(mut report) = self.report.take() {
                        report["restored"] = json!(true);
                        let _ = fs::write(self.root.join("ui.json"), report.to_string());
                        self.quit();
                        return Ok(());
                    }
                    let _ = fs::write(
                        self.root.join("ready.txt"),
                        format!(
                            "{} {}",
                            self.start.elapsed().as_micros(),
                            system::process_us()
                        ),
                    );
                    let _ = self
                        .web
                        .as_ref()
                        .unwrap()
                        .evaluate_script(include_str!("verify.js"));
                }
                self.list()
            }
            "show" => self.show()?,
            "hide" => self.hide(),
            "quit" => self.quit(),
            "toggle" => self.toggle()?,
            action @ ("check_update" | "prepare_update" | "skip_update") => {
                self.updater.request(&self.proxy, action);
            }
            "desktop" => {
                if self.cfg.onboarded && !self.active() {
                    self.paused = false;
                    self.start_capture(None)?;
                }
            }
            "games" => {
                let p = self.proxy.clone();
                thread::spawn(move || {
                    let data = json!({"windows":games::candidates(),"catalog":games::catalog()});
                    let _ = p.send_event(Msg::Games(data));
                });
            }
            "rename" => {
                library::rename(
                    &self.dir,
                    v["file"].as_str().unwrap_or(""),
                    v["title"].as_str().unwrap_or(""),
                )?;
                self.list()
            }
            "trash" => {
                library::trash(&self.dir, v["file"].as_str().unwrap_or(""))?;
                self.list();
            }
            "tryagain" => {
                self.paused = false;
                self.failed = None;
                self.next_scan = Instant::now();
                self.issue.clear();
                self.detect()
            }
            "save" => self.save(v["seconds"].as_u64().map(|t| t as u32))?,
            "export" => self.export(&v)?,
            "refresh" => self.list(),
            "copy" => {
                system::copy_file(self.window.hwnd(), &self.path(&v)?)?;
                self.message("MP4 kopiert. Mit Strg + V einfügen.", false);
            }
            "folder" => {
                std::process::Command::new("explorer.exe")
                    .arg(&self.dir)
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "favorite" => {
                library::favorite(&self.dir, v["file"].as_str().unwrap_or(""))?;
                self.list()
            }
            "dismiss" => self.issue.clear(),
            "apps" => {
                let p = self.proxy.clone();
                thread::spawn(move || {
                    let _=p.send_event(Msg::Apps(json!({"apps":apps::list(),"outputs":audio::devices(false),"inputs":audio::devices(true)})));
                });
            }
            "settings" => {
                let cfg: Settings =
                    serde_json::from_value(v["cfg"].clone()).map_err(|e| e.to_string())?;
                self.update_settings(cfg)?
            }
            "test_f8" if self.check && self.demo => self.keys.self_test_f8()?,
            "report" if self.check => {
                let mut report = v;
                report["openProcesses"] = json!(system::job_count());
                self.report = Some(report);
                self.hide();
                let p = self.proxy.clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_secs(2));
                    let _ = p.send_event(Msg::Restore);
                });
            }
            _ => {}
        }
        Ok(())
    }
    fn process(&mut self, msg: Msg) {
        match msg {
            Msg::Update(generation, result) => {
                if !self.closing {
                    self.updater.accept(&self.proxy, generation, result);
                }
            }
            Msg::Action(v) => {
                if !self.closing {
                    if let Err(e) = self.action(v) {
                        self.fail(e);
                    }
                }
            }
            Msg::Key(id) => {
                if !self.closing {
                    if self.keys.toggle.is_some_and(|k| k.id() == id) {
                        if let Err(e) = self.toggle() {
                            self.fail(e)
                        }
                    } else if self.keys.current.is_some_and(|k| k.id() == id) && self.active() {
                        if let Err(e) = self.save(None) {
                            self.message(&e, true);
                            self.popup("Rift", &e, true)
                        }
                    }
                }
            }
            Msg::Started(id, r) => {
                if id != self.ticket {
                    return;
                }
                self.starting = false;
                match r {
                    Ok(rec) => {
                        if !self.closing {
                            self.session = Some(rec)
                        }
                    }
                    Err(e) => self.capture_error(e),
                }
            }
            Msg::Games(data) => self.send("games", data),
            Msg::Chat(id, track) => {
                if id == self.ticket {
                    self.chat_pending = false;
                    self.chat_poll = Instant::now() + Duration::from_secs(6);
                    if let (Some(rec), Some(a)) = (&mut self.session, track) {
                        let name = if self.cfg.names[1].is_empty() {
                            "Discord".to_string()
                        } else {
                            self.cfg.names[1].clone()
                        };
                        rec.tracks[1] = Some((a, name));
                        rec.warnings.retain(|w| !w.starts_with("Discord.exe"));
                        self.message(
                            if self.cfg.lang == "en" {
                                "Discord connected"
                            } else {
                                "Discord verbunden"
                            },
                            false,
                        )
                    }
                }
            }
            Msg::Apps(list) => self.send("apps", json!(list)),
            Msg::Restore => {
                if let Some(ref mut report) = self.report {
                    report["hiddenProcesses"] = json!(system::job_count());
                    report["hidden"] = json!(self.web.is_none() && !self.window.is_visible());
                    if let Err(e) = self.show() {
                        self.fail(e);
                        self.quit();
                    }
                }
            }
            Msg::Listed(files) => {
                self.scanning = false;
                self.send("clips", files);
                if self.rescan {
                    self.rescan = false;
                    self.list();
                }
            }
            Msg::Done {
                edit,
                event,
                result,
                time,
            } => {
                if edit {
                    self.exporting = false
                } else {
                    self.saving = self.saving.saturating_sub(1)
                }
                match result {
                    Ok(path) => {
                        let name = path.file_name().unwrap().to_string_lossy().to_string();
                        self.saved = format!(
                            "{} · {} ms",
                            if edit { "Export" } else { "Clip" },
                            time.as_millis()
                        );
                        let label = if self.cfg.lang == "en" {
                            if edit {
                                "Export complete"
                            } else {
                                "Clip saved"
                            }
                        } else if edit {
                            "Export fertig"
                        } else {
                            "Clip gespeichert"
                        };
                        let mut info = format!(
                            "{label} · {:.1} MB",
                            fs::metadata(&path).map_or(0, |m| m.len()) as f64 / 1e6
                        );
                        if self.cfg.copy {
                            info += if system::copy_file(self.window.hwnd(), &path).is_ok() {
                                if self.cfg.lang == "en" {
                                    " · Copied"
                                } else {
                                    " · Kopiert"
                                }
                            } else {
                                if self.cfg.lang == "en" {
                                    " · Copy failed"
                                } else {
                                    " · Kopieren fehlgeschlagen"
                                }
                            };
                        }
                        if self.cfg.sound {
                            #[link(name = "user32")]
                            extern "system" {
                                fn MessageBeep(kind: u32) -> i32;
                            }
                            unsafe {
                                MessageBeep(0);
                            }
                        }
                        if let Some((game, secs)) = event {
                            let detail = format!(
                                "{}  ·  {:.0} s  ·  {:.1} MB",
                                game,
                                secs,
                                fs::metadata(&path).map_or(0, |m| m.len()) as f64 / 1e6
                            );
                            self.popup(label, &detail, false);
                        }
                        self.send("done", json!({"file":name,"edit":edit}));
                        self.message(&info, false);
                        self.list();
                    }
                    Err(e) => {
                        self.issue = e.clone();
                        self.popup("Rift", &e, true);
                        self.message(&e, true)
                    }
                }
            }
        }
        self.pulse()
    }
}

fn setup(dir: &Path) -> ResultS<()> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("Ordner {} konnte nicht geöffnet werden. {e}", dir.display()))
}
fn run(start: Instant) -> ResultS<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let check = flag("--verify-ui");
    let bench = flag("--bench-tray");
    let demo = flag("--demo") || check;
    let probe = if flag("--verify-game") {
        Some(
            args.get(1)
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|p| *p > 0)
                .ok_or("Testfenster fehlt.")?,
        )
    } else {
        None
    };
    let tray = flag("--tray") || probe.is_some();
    let arm = flag("--arm") && probe.is_none();
    if !check && probe.is_none() && !system::acquire() {
        return Ok(());
    }
    let job = system::protect_children();
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let parent = exe.parent().unwrap().to_owned();
    if probe.is_some_and(|pid| !games::fixture(pid, &parent)) {
        return Err("Für den Test ist RiftProbeGame.exe im Testordner erforderlich.".into());
    }
    let root = if check || bench || probe.is_some() {
        parent.join("qa")
    } else {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| parent.clone())
            .join("RiftReplay")
    };
    let dir = if check || bench || probe.is_some() {
        root.join("Clips")
    } else if demo {
        parent.join("Testclips")
    } else {
        parent.join("Clips")
    };
    setup(&root)?;
    setup(&dir)?;
    let event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title(system::TITLE)
        .with_visible(false)
        .with_window_icon(Some(
            Icon::from_rgba(glyph::glyph(64, false), 64, 64).unwrap(),
        ))
        .with_theme(Some(Theme::Dark))
        .with_background_color((13, 14, 20, 255))
        .with_inner_size(if check && flag("--verify-small") {
            LogicalSize::new(810., 580.)
        } else {
            LogicalSize::new(1090., 745.)
        })
        .with_min_inner_size(LogicalSize::new(810., 580.))
        .build(&event_loop)
        .map_err(|e| e.to_string())?;
    let mut app = App::new(
        window,
        event_loop.create_proxy(),
        root,
        dir,
        demo,
        check,
        start,
    )?;
    if let Some(pid) = probe {
        app.cfg = Settings {
            onboarded: true,
            extra: vec!["RiftProbeGame.exe".to_string()],
            audio_mode: if flag("--probe-audio") { "game" } else { "off" }.into(),
            fps: 60,
            ..Default::default()
        };
        app.probe = Some(pid);
    }
    let mut minimized_seen = false;
    let mut recognized = false;
    let mut resumed = false;
    let mut presses = 0;
    let mut last_time = 0.0;
    if bench {
        let d = start.elapsed();
        fs::write(
            app.root.join("tray.txt"),
            format!(
                "{} {} {} {}",
                d.as_micros(),
                system::process_us(),
                app.keys.toggle.is_some(),
                job
            ),
        )
        .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if arm {
        app.start_capture(None)?
    }
    if !tray || (!app.cfg.onboarded && !arm) {
        app.show()?
    }
    let mut next = Instant::now();
    let mut detection = Instant::now();
    event_loop.run(move |event, _, flow| {
        match event {
            Event::UserEvent(msg) => app.process(msg),
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => if app.cfg.onboarded&&app.cfg.background&&!app.demo&&(!app.active()||app.game.is_some()){
                app.hide();
                app.popup("Rift",if app.cfg.lang=="en"{"In the tray · Right-click to quit"}else{"Im Infobereich · Rechtsklick zum Beenden"},false)
            }else{app.quit()},
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } if app.web.is_none() && app.window.is_visible() && !app.closing => {
                if let Err(e) = app.show() {
                    system::error(&e);
                    app.quit()
                }
            }
            Event::MainEventsCleared if Instant::now() >= next => {
                if check && start.elapsed().as_secs() >= 30 {
                    app.quit();
                }
                if Instant::now()>=detection{
                    app.detect();
                    detection=Instant::now()+Duration::from_millis(450);
                }
                app.pulse();
                let idle=app.cfg.onboarded && !app.closing && !app.active() && app.game.is_none()
                    && !app.starting && !app.exporting && app.saving==0;
                app.updater.tick(&app.proxy,idle);
                if probe.is_some(){
                    recognized |= app.game.is_some();
                    minimized_seen |= app.game.as_ref().is_some_and(|g|!games::drawable(g)) && !app.active();
                    if let Some(rec)=&app.session{
                        last_time=rec.video.stats().duration;
                        resumed |= minimized_seen && last_time>0.0;
                        if presses<2&&last_time>1.6+f64::from(presses)*1.8{
                            if let Some(k)=app.keys.current{let _=app.proxy.send_event(Msg::Key(k.id()));presses+=1;}
                        }
                    }
                    if (presses==2&&!app.active()&&app.saving==0)||start.elapsed().as_secs()>=18{
                        let _=fs::write(app.root.join("flow.json"),json!({"recognized":recognized,"minimizedSeen":minimized_seen,"resumed":resumed,"keyEvents":presses,"stopped":!app.active(),"duration":last_time,"issue":app.issue,"saved":app.saved,"elapsed":start.elapsed().as_millis()}).to_string());
                        app.quit();
                    }
                }
                next = Instant::now()
                    + Duration::from_millis(if app.web.is_none() { 480 } else { 240 });
            }
            _ => {}
        }
        if app.closing && app.saving==0 && !app.exporting && !app.starting {
            let _ = app.tray.tray.set_visible(false);
            app.hide();
            app.updater.finish(&app.root);
            *flow = ControlFlow::Exit;
        } else if check || app.active() || (app.cfg.onboarded&&!app.demo&&(!app.paused||app.cfg.auto_update)) {
            *flow = ControlFlow::WaitUntil(next)
        } else {
            *flow = ControlFlow::Wait
        }
    });
}
fn check_motion() -> Result<(), String> {
    let number = |n| std::env::args().nth(n).ok_or("missing motion parameter");
    let pid = number(2)?.parse().map_err(|_| "invalid process ID")?;
    let seconds = number(3)?.parse().map_err(|_| "invalid duration")?;
    let ffmpeg = mux::locate().ok_or("missing FFmpeg")?;
    verify24::run(pid, &ffmpeg, seconds)
}

fn main() {
    let command = std::env::args_os().nth(1);
    let helper = match command.as_deref().and_then(|a| a.to_str()) {
        Some("--check-updates") => Some(update::diagnose()),
        Some("--verify-update") => Some(update::verify_local()),
        Some("--check-runtime") => Some(obs::check_package()),
        Some("--obs-provider") => Some(game_capture::worker()),
        Some("--verify-motion") => Some(check_motion()),
        _ => None,
    };
    if let Some(result) = helper {
        if let Err(e) = result {
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "Rift: {e}");
            std::process::exit(1);
        }
        return;
    }
    let t = Instant::now();
    if let Err(e) = run(t) {
        system::error(&e);
    }
}

#[cfg(test)]
mod fullscreen_tests {
    use super::*;
    #[test]
    fn legacy_rate_and_explicit_profiles_roundtrip() {
        let mut v = json!({"mbps":18,"lang":"en","fps":30,"seconds":120,"mic":true,"audio_mode":"discord","separate":true});
        let cfg = Settings::stored(&v).unwrap();
        assert_eq!((cfg.mbps, cfg.fps, cfg.seconds), (0, 30, 120));
        assert!(cfg.video(false).adaptive && cfg.mic && cfg.separate);
        assert_eq!(cfg.audio_mode, "discord");
        v["mbps"] = json!(12);
        assert_eq!(Settings::stored(&v).unwrap().mbps, 12);
        let mut manual = cfg.clone();
        manual.mbps = 18;
        assert!(cfg.capture_changed(&manual));
        let back = Settings::stored(&serde_json::to_value(manual).unwrap()).unwrap();
        assert_eq!(back.mbps, 18);
        assert!(!back.video(false).adaptive);
    }
    #[test]
    fn old_fullscreen_choice_is_no_longer_required() {
        for enabled in [true, false] {
            let cfg: Settings =
                serde_json::from_value(json!({"geometry_dash_dxgi":enabled,"key":7,"seconds":45}))
                    .unwrap();
            assert!(cfg.valid());
            assert_eq!(cfg.key, 7);
            assert_eq!(cfg.seconds, 45);
            assert!(serde_json::to_value(cfg)
                .unwrap()
                .get("geometry_dash_dxgi")
                .is_none());
        }
    }
}
