//! Window-based game recognition. Only a basename and a display name leave this
//! module. The OBS adapter checks the title of the verified game window only.
use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
};
use windows_sys::Win32::{
    Foundation::{
        GetLastError, ERROR_INSUFFICIENT_BUFFER, HWND, INVALID_HANDLE_VALUE, LPARAM, RECT,
    },
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    System::{Diagnostics::ToolHelp::*, Threading::*},
    UI::WindowsAndMessaging::*,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub name: String,
    pub exe: String,
    pub pid: u32,
    pub hwnd: usize,
}

// Game executables, not their launchers. Multiple graphics backends and
// editions can have different basenames even within a single installation.
const GAMES: &[(&str, &str)] = &[
    ("cs2.exe", "Counter-Strike 2"),
    ("csgo.exe", "Counter-Strike: Global Offensive"),
    ("VALORANT-Win64-Shipping.exe", "VALORANT"),
    ("FortniteClient-Win64-Shipping.exe", "Fortnite"),
    ("League of Legends.exe", "League of Legends"),
    ("Minecraft.Windows.exe", "Minecraft Bedrock"),
    ("Minecraft.WindowsBeta.exe", "Minecraft Preview"),
    ("RobloxPlayerBeta.exe", "Roblox"),
    ("RocketLeague.exe", "Rocket League"),
    ("GTA5.exe", "Grand Theft Auto V"),
    ("GTA5_Enhanced.exe", "Grand Theft Auto V Enhanced"),
    ("GTAIV.exe", "Grand Theft Auto IV"),
    ("FiveM_GTAProcess.exe", "FiveM"),
    ("RDR2.exe", "Red Dead Redemption 2"),
    ("RedM_RDR2Process.exe", "RedM"),
    ("Overwatch.exe", "Overwatch"),
    ("RainbowSix.exe", "Rainbow Six Siege"),
    ("RainbowSix_Vulkan.exe", "Rainbow Six Siege"),
    ("RainbowSix_DX11.exe", "Rainbow Six Siege"),
    ("RainbowSix_DX12.exe", "Rainbow Six Siege"),
    ("r5apex.exe", "Apex Legends"),
    ("r5apex_dx12.exe", "Apex Legends"),
    ("TslGame.exe", "PUBG: Battlegrounds"),
    ("dota2.exe", "Dota 2"),
    ("Marvel-Win64-Shipping.exe", "Marvel Rivals"),
    ("cod.exe", "Call of Duty"),
    ("ModernWarfare.exe", "Call of Duty: Modern Warfare"),
    ("BlackOpsColdWar.exe", "Call of Duty: Black Ops Cold War"),
    ("bf1.exe", "Battlefield 1"),
    ("bf4.exe", "Battlefield 4"),
    ("bf6.exe", "Battlefield 6"),
    ("bfv.exe", "Battlefield V"),
    ("BF2042.exe", "Battlefield 2042"),
    ("STARWARSBattlefrontII.exe", "Star Wars Battlefront II"),
    ("EscapeFromTarkov.exe", "Escape from Tarkov"),
    ("RustClient.exe", "Rust"),
    ("DayZ_x64.exe", "DayZ"),
    ("Arma3_x64.exe", "Arma 3"),
    ("arma3.exe", "Arma 3"),
    ("DeadByDaylight-Win64-Shipping.exe", "Dead by Daylight"),
    ("SoTGame.exe", "Sea of Thieves"),
    ("left4dead2.exe", "Left 4 Dead 2"),
    ("tf_win64.exe", "Team Fortress 2"),
    ("gmod.exe", "Garry's Mod"),
    ("Phasmophobia.exe", "Phasmophobia"),
    ("Lethal Company.exe", "Lethal Company"),
    ("Content Warning.exe", "Content Warning"),
    ("Among Us.exe", "Among Us"),
    ("PEAK.exe", "PEAK"),
    ("REPO.exe", "R.E.P.O."),
    ("Schedule I.exe", "Schedule I"),
    ("Terraria.exe", "Terraria"),
    ("tModLoader.exe", "Terraria · tModLoader"),
    ("Stardew Valley.exe", "Stardew Valley"),
    ("factorio.exe", "Factorio"),
    ("RimWorldWin64.exe", "RimWorld"),
    ("GeometryDash.exe", "Geometry Dash"),
    ("Geometry Dash.exe", "Geometry Dash"),
    ("GeometryDash64.exe", "Geometry Dash"),
    ("osu!.exe", "osu!"),
    ("Hades.exe", "Hades"),
    ("Hades2.exe", "Hades II"),
    ("Celeste.exe", "Celeste"),
    ("hollow_knight.exe", "Hollow Knight"),
    ("Hollow Knight Silksong.exe", "Hollow Knight: Silksong"),
    ("Cuphead.exe", "Cuphead"),
    ("Balatro.exe", "Balatro"),
    ("valheim.exe", "Valheim"),
    ("Palworld-Win64-Shipping.exe", "Palworld"),
    ("Subnautica.exe", "Subnautica"),
    ("SonsOfTheForest.exe", "Sons of the Forest"),
    ("TheForest.exe", "The Forest"),
    ("Raft.exe", "Raft"),
    ("7DaysToDie.exe", "7 Days to Die"),
    ("ProjectZomboid64.exe", "Project Zomboid"),
    ("Satisfactory.exe", "Satisfactory"),
    ("FactoryGame-Win64-Shipping.exe", "Satisfactory"),
    ("FactoryGameSteam-Win64-Shipping.exe", "Satisfactory"),
    ("Helldivers2.exe", "Helldivers 2"),
    ("Warframe.x64.exe", "Warframe"),
    ("Destiny2.exe", "Destiny 2"),
    ("MonsterHunterWorld.exe", "Monster Hunter: World"),
    ("MonsterHunterWilds.exe", "Monster Hunter Wilds"),
    ("PathOfExile.exe", "Path of Exile"),
    ("PathOfExileSteam.exe", "Path of Exile"),
    ("PathOfExile_x64.exe", "Path of Exile"),
    ("PathOfExile2.exe", "Path of Exile 2"),
    ("PathOfExileSteam2.exe", "Path of Exile 2"),
    ("Diablo IV.exe", "Diablo IV"),
    ("Hearthstone.exe", "Hearthstone"),
    ("Wow.exe", "World of Warcraft"),
    ("WowClassic.exe", "World of Warcraft Classic"),
    ("WowClassicT.exe", "World of Warcraft Classic"),
    ("Gw2-64.exe", "Guild Wars 2"),
    ("ffxiv_dx11.exe", "Final Fantasy XIV"),
    ("GenshinImpact.exe", "Genshin Impact"),
    ("YuanShen.exe", "Genshin Impact"),
    ("ZenlessZoneZero.exe", "Zenless Zone Zero"),
    ("StarRail.exe", "Honkai: Star Rail"),
    ("eldenring.exe", "Elden Ring"),
    ("nightreign.exe", "Elden Ring Nightreign"),
    ("DarkSoulsIII.exe", "Dark Souls III"),
    ("sekiro.exe", "Sekiro"),
    ("Cyberpunk2077.exe", "Cyberpunk 2077"),
    ("witcher3.exe", "The Witcher 3"),
    ("bg3.exe", "Baldur's Gate 3"),
    ("bg3_dx11.exe", "Baldur's Gate 3"),
    ("HogwartsLegacy.exe", "Hogwarts Legacy"),
    ("SkyrimSE.exe", "Skyrim Special Edition"),
    ("Fallout4.exe", "Fallout 4"),
    ("Starfield.exe", "Starfield"),
    ("StarCitizen.exe", "Star Citizen"),
    ("NoMansSky.exe", "No Man's Sky"),
    ("NMS.exe", "No Man's Sky"),
    ("WorldOfTanks.exe", "World of Tanks"),
    ("WorldOfWarships.exe", "World of Warships"),
    ("eurotrucks2.exe", "Euro Truck Simulator 2"),
    ("amtrucks.exe", "American Truck Simulator"),
    ("BeamNG.drive.x64.exe", "BeamNG.drive"),
    ("ForzaHorizon4.exe", "Forza Horizon 4"),
    ("ForzaHorizon5.exe", "Forza Horizon 5"),
    ("ForzaHorizon6.exe", "Forza Horizon 6"),
    ("FIFA23.exe", "FIFA 23"),
    ("FC24.exe", "EA Sports FC 24"),
    ("FC25.exe", "EA Sports FC 25"),
    ("FC26.exe", "EA Sports FC 26"),
    ("TS4_x64.exe", "The Sims 4"),
    ("TS4_DX9_x64.exe", "The Sims 4"),
    ("Cities.exe", "Cities: Skylines"),
    ("Cities2.exe", "Cities: Skylines II"),
    ("CivilizationVI.exe", "Civilization VI"),
    ("CivilizationVI_DX12.exe", "Civilization VI"),
    ("AoE2DE_s.exe", "Age of Empires II"),
];

const JAVA_NAME: &str = "Minecraft: Java Edition";

pub fn catalog() -> Vec<(String, String)> {
    let mut list: Vec<_> = GAMES
        .iter()
        .copied()
        .chain([("javaw.exe", JAVA_NAME)])
        .map(|(exe, name)| (exe.to_owned(), name.to_owned()))
        .collect();
    list.sort_by_cached_key(|(exe, name)| (name.to_lowercase(), exe.to_lowercase()));
    list
}

fn known(exe: &str) -> Option<&'static str> {
    let lower = exe.to_ascii_lowercase();
    if matches!(lower.as_str(), "javaw.exe" | "java.exe") {
        return Some(JAVA_NAME);
    }
    // FiveM and RedM embed the selected game build number in the filename.
    for (prefix, suffix, name) in [
        ("fivem_b", "_gtaprocess.exe", "FiveM"),
        ("redm_b", "_rdr2process.exe", "RedM"),
    ] {
        if lower
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            return Some(name);
        }
    }
    GAMES
        .iter()
        .find_map(|&(file, name)| file.eq_ignore_ascii_case(exe).then_some(name))
}

fn basename(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or_default()
}

pub fn title(exe: &str) -> String {
    let file = basename(exe);
    if let Some(name) = known(file) {
        return name.to_owned();
    }
    file.rsplit_once('.')
        .filter(|(_, suffix)| suffix.eq_ignore_ascii_case("exe"))
        .map_or(file, |(stem, _)| stem)
        .to_owned()
}

fn shell(exe: &str) -> bool {
    matches!(
        exe,
        "explorer.exe"
            | "shellexperiencehost.exe"
            | "startmenuexperiencehost.exe"
            | "searchhost.exe"
            | "searchapp.exe"
            | "textinputhost.exe"
            | "applicationframehost.exe"
            | "svchost.exe"
            | "runtimebroker.exe"
            | "dwm.exe"
            | "systemsettings.exe"
            | "sihost.exe"
            | "lockapp.exe"
            | "taskmgr.exe"
    )
}

// Match full path components, never a generic "Games" folder or fullscreen.
fn from_game_library(path: &str, exe: &str) -> bool {
    if matches!(
        exe,
        "chrome.exe"
            | "msedge.exe"
            | "msedgewebview2.exe"
            | "firefox.exe"
            | "brave.exe"
            | "opera.exe"
            | "opera_gx.exe"
            | "vivaldi.exe"
            | "chromium.exe"
            | "waterfox.exe"
            | "steam.exe"
            | "steamservice.exe"
            | "epicwebhelper.exe"
            | "eaapp.exe"
            | "eadesktop.exe"
            | "origin.exe"
            | "upc.exe"
            | "ubisoftconnect.exe"
            | "battle.net.exe"
            | "galaxyclient.exe"
            | "leagueclient.exe"
            | "leagueclientux.exe"
            | "leagueclientuxrender.exe"
            | "valorant.exe"
            | "riotclientservices.exe"
            | "riotclientux.exe"
            | "riotclientuxrender.exe"
            | "discord.exe"
            | "overwolf.exe"
            | "gamebar.exe"
            | "nvidia share.exe"
            | "obs64.exe"
            | "obs32.exe"
            | "blender.exe"
            | "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "notepad.exe"
            | "conhost.exe"
            | "unrealeditor.exe"
            | "unity.exe"
            | "srcds.exe"
            | "start_protected_game.exe"
            | "launchgtaiv.exe"
            | "playgtav.exe"
            | "fivem.exe"
            | "redm.exe"
            | "settings.exe"
            | "config.exe"
            | "crashpad_handler.exe"
            | "steamerrorreporter.exe"
            | "playnite.desktopapp.exe"
            | "playnite.fullscreenapp.exe"
    ) || [
        "launcher",
        "launchhelper",
        "updater",
        "patcher",
        "install",
        "unins0",
        "setup",
        "overlay",
        "anticheat",
        "anti-cheat",
        "_eac",
        "_be.exe",
        "battleye",
        "crash",
        "reporter",
        "bootstrap",
        "webhelper",
        "cefhelper",
        "browser",
        "redist",
        "dedicatedserver",
        "wallpaper",
        "splashscreen",
        "benchmark",
    ]
    .iter()
    .any(|key| exe.contains(key))
    {
        return false;
    }
    let path = path.replace('/', "\\").to_ascii_lowercase();
    let parts: Vec<_> = path.split('\\').collect();
    if parts.iter().any(|part| {
        matches!(
            *part,
            "riot client"
                | "riot vanguard"
                | "launcher"
                | "engine"
                | "steamworks shared"
                | "steamvr"
                | "wallpaper_engine"
                | "wallpaper engine"
                | "obs studio"
                | "obs-studio"
                | "blender"
                | "lossless scaling"
                | "3dmark"
                | "sourcefilmmaker"
                | "soundpad"
                | "lively wallpaper"
                | "virtual desktop"
                | "sharex"
                | "vrchat sdk"
                | "dedicated server"
                | "easyanticheat"
                | "battleye"
                | "_commonredist"
                | "redist"
                | "tools"
                | "editor"
        )
    }) {
        return false;
    }
    parts.windows(4).any(|p| {
        matches!(
            (p[0], p[1]),
            ("steamapps", "common") | ("ubisoft game launcher", "games")
        ) && !p[2].is_empty()
            && !p[3].is_empty()
    }) || parts.windows(3).any(|p| {
        matches!(
            p[0],
            "epic games" | "riot games" | "gog games" | "ea games" | "origin games"
        ) && !p[1].is_empty()
            && !p[2].is_empty()
    }) || parts
        .windows(4)
        .any(|p| p[0] == "xboxgames" && p[2] == "content")
}

fn matches_name(names: &[String], file: &str) -> bool {
    names
        .iter()
        .any(|s| s.eq_ignore_ascii_case(file) || (!s.is_ascii() && s.to_lowercase() == file))
}

fn recognize(path: &str, class: &str, extra: &[String], blocked: &[String]) -> bool {
    let file = basename(path).to_lowercase();
    if !file.ends_with(".exe") || shell(&file) || matches_name(blocked, &file) {
        return false;
    }
    if matches_name(extra, &file) {
        return true;
    }
    if class.starts_with("Chrome_WidgetWin")
        || class.starts_with("Mozilla")
        || matches!(class, "#32770" | "ConsoleWindowClass" | "CabinetWClass")
    {
        return false;
    }
    // Java alone identifies a runtime, not a game. Minecraft uses GLFW
    // (modern versions) or LWJGL's own native window class (legacy).
    if matches!(file.as_str(), "javaw.exe" | "java.exe") {
        return matches!(class, "GLFW30" | "LWJGL");
    }
    known(&file).is_some() || from_game_library(path, &file)
}

fn window_pid(hwnd: HWND) -> Option<u32> {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    (pid != 0 && pid != std::process::id()).then_some(pid)
}

// A game can have a hidden owner (no taskbar button) or become iconic
// with a zero-size client when exclusive fullscreen loses focus.
fn root_pid(hwnd: HWND) -> Option<u32> {
    unsafe {
        if hwnd.is_null()
            || IsWindowVisible(hwnd) == 0
            || GetAncestor(hwnd, GA_ROOT) != hwnd
            || hwnd == GetShellWindow()
        {
            return None;
        }
    }
    window_pid(hwnd)
}

fn class_name(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmGetWindowAttribute(hwnd: HWND, attr: u32, value: *mut u32, size: u32) -> i32;
}

// OBS selects a window by executable, class and title, not a process ID.
// Refuse ambiguous selectors instead of silently targeting another instance.
pub fn verified_geometry(hwnd: usize, pid: u32) -> bool {
    let h = hwnd as HWND;
    if unsafe { GetForegroundWindow() } != h
        || root_pid(h) != Some(pid)
        || class_name(h) != "GLFW30"
        || !image(pid).is_some_and(|p| basename(&p).eq_ignore_ascii_case("GeometryDash.exe"))
    {
        return false;
    }
    let mut title = [0u16; 64];
    let len = unsafe { GetWindowTextW(h, title.as_mut_ptr(), title.len() as i32) };
    len > 0
        && title[..len as usize]
            .iter()
            .copied()
            .eq("Geometry Dash".encode_utf16())
        && names(|_| true)
            .into_iter()
            .filter(|(_, name)| name.eq_ignore_ascii_case("GeometryDash.exe"))
            .map(|(id, _)| id)
            .eq([pid])
        && windows()
            .into_iter()
            .filter(|(w, id)| *id == pid && class_name(*w as HWND) == "GLFW30")
            .eq([(hwnd, pid)])
}

fn cloaked(hwnd: HWND) -> bool {
    const DWMWA_CLOAKED: u32 = 14;
    let mut state = 0;
    unsafe { DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut state, 4) == 0 && state != 0 }
}

fn covers_monitor(hwnd: HWND) -> bool {
    unsafe {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut rect = RECT::default();
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if GetWindowRect(hwnd, &mut rect) == 0 || GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }
        let m = info.rcMonitor;
        rect.left <= m.left + 3
            && rect.top <= m.top + 3
            && rect.right >= m.right - 3
            && rect.bottom >= m.bottom - 3
    }
}

fn client_size(hwnd: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    if unsafe { GetClientRect(hwnd, &mut r) } == 0 {
        return (0, 0);
    }
    (
        r.right.saturating_sub(r.left),
        r.bottom.saturating_sub(r.top),
    )
}

// None excludes utility windows. A zero score means the game is known but
// has no drawable surface. Never hand a minimized 0x0 HWND to the recorder.
fn surface_score(
    iconic: bool,
    size: (i32, i32),
    style: u32,
    owned: bool,
    full: bool,
    trusted: bool,
) -> Option<u64> {
    let tool = style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0;
    if (tool && !(trusted && full)) || (owned && style & WS_EX_APPWINDOW == 0 && !trusted) {
        return None;
    }
    if iconic {
        return trusted.then_some(0);
    }
    let (w, h) = size;
    if w < 160 || h < 90 {
        return None;
    }
    Some(((full as u64) << 63) | (w as u64 * h as u64))
}

fn score(hwnd: HWND, trusted: bool) -> Option<u64> {
    if cloaked(hwnd) {
        return None;
    }
    unsafe {
        let iconic = IsIconic(hwnd) != 0;
        surface_score(
            iconic,
            client_size(hwnd),
            GetWindowLongW(hwnd, GWL_EXSTYLE) as u32,
            !GetWindow(hwnd, GW_OWNER).is_null(),
            !iconic && covers_monitor(hwnd),
            trusted,
        )
    }
}

fn image(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let process = OwnedHandle::from_raw_handle(handle);
        let mut path = vec![0u16; 512];
        loop {
            let mut size = path.len() as u32;
            if QueryFullProcessImageNameW(
                process.as_raw_handle(),
                PROCESS_NAME_WIN32,
                path.as_mut_ptr(),
                &mut size,
            ) != 0
            {
                return String::from_utf16(&path[..size as usize]).ok();
            }
            if GetLastError() != ERROR_INSUFFICIENT_BUFFER || path.len() >= 32768 {
                return None;
            }
            path.resize(32768, 0);
        }
    }
}

// ToolHelp exposes basenames even for many games with restricted process
// handles. Reuse a single snapshot for the on-demand registration picker.
fn names(mut selected: impl FnMut(u32) -> bool) -> HashMap<u32, String> {
    let mut result = HashMap::new();
    unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw == INVALID_HANDLE_VALUE {
            return result;
        }
        let snapshot = OwnedHandle::from_raw_handle(raw);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot.as_raw_handle(), &mut entry);
        while more != 0 {
            if selected(entry.th32ProcessID) {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&x| x == 0)
                    .unwrap_or(entry.szExeFile.len());
                let text = String::from_utf16_lossy(&entry.szExeFile[..len]);
                let file = basename(&text);
                let lower = file.to_ascii_lowercase();
                if lower.ends_with(".exe") && !shell(&lower) {
                    result.insert(entry.th32ProcessID, file.to_owned());
                }
            }
            more = Process32NextW(snapshot.as_raw_handle(), &mut entry);
        }
    }
    result
}

fn inspect(
    hwnd: HWND,
    pid: u32,
    path: &str,
    extra: &[String],
    blocked: &[String],
) -> Option<(Game, u64)> {
    let class = class_name(hwnd);
    if matches!(
        class.as_str(),
        "#32770" | "NVOpenGLPbuffer" | "IME" | "MSCTFIME UI"
    ) || !recognize(path, &class, extra, blocked)
    {
        return None;
    }
    let exe = basename(path);
    let trusted = known(exe).is_some() || matches_name(extra, &exe.to_lowercase());
    let rank = score(hwnd, trusted)?;
    if root_pid(hwnd) != Some(pid) {
        return None;
    }
    Some((
        Game {
            name: title(exe),
            exe: exe.to_owned(),
            pid,
            hwnd: hwnd as usize,
        },
        rank,
    ))
}

pub fn foreground(extra: &[String], blocked: &[String], only: Option<u32>) -> Option<Game> {
    let hwnd = unsafe { GetForegroundWindow() };
    let pid = root_pid(hwnd)?;
    if only.is_some_and(|id| id != pid) {
        return None;
    }
    let path = image(pid).or_else(|| names(|id| id == pid).remove(&pid))?;
    let (game, rank) = inspect(hwnd, pid, &path, extra, blocked)?;
    (rank > 0 && unsafe { GetForegroundWindow() } == hwnd).then_some(game)
}

fn windows() -> Vec<(usize, u32)> {
    unsafe extern "system" fn gather(hwnd: HWND, data: LPARAM) -> i32 {
        if let Some(pid) = root_pid(hwnd) {
            (*(data as *mut Vec<(usize, u32)>)).push((hwnd as usize, pid))
        }
        1
    }
    let mut list = Vec::<(usize, u32)>::new();
    unsafe {
        EnumWindows(Some(gather), std::ptr::addr_of_mut!(list) as LPARAM);
    }
    list
}

// A background match must be an exact catalog or manual match. A path,
// window title or fullscreen dimensions alone can never start capture here.
// If different games tie, wait for focus instead of guessing.
pub fn background(
    extra: &[String],
    blocked: &[String],
    only: Option<u32>,
    previous: Option<u32>,
) -> Option<Game> {
    let list = windows();
    let pids: HashSet<_> = list
        .iter()
        .map(|&(_, pid)| pid)
        .filter(|&p| only.is_none_or(|id| id == p))
        .collect();
    let files = names(|pid| pids.contains(&pid));
    let mut best: Option<(Game, (bool, bool, bool), u64)> = None;
    let mut ambiguous = false;
    for (hwnd, pid) in list {
        let Some(file) = files.get(&pid) else {
            continue;
        };
        let manual = matches_name(extra, &file.to_lowercase());
        if !manual && known(file).is_none() {
            continue;
        }
        let Some((game, rank)) = inspect(hwnd as HWND, pid, file, extra, blocked) else {
            continue;
        };
        let key = (rank > 0, Some(pid) == previous, manual);
        if let Some((other, priority, area)) = &best {
            if key < *priority {
                continue;
            }
            if key == *priority {
                if pid != other.pid {
                    ambiguous = true;
                    continue;
                }
                if rank > *area {
                    best = Some((game, key, rank));
                }
                continue;
            }
        }
        best = Some((game, key, rank));
        ambiguous = false;
    }
    best.map(|s| s.0).filter(|g| !ambiguous && alive(g))
}

pub fn alive(g: &Game) -> bool {
    root_pid(g.hwnd as HWND) == Some(g.pid)
}

pub fn focused(g: &Game) -> bool {
    alive(g) && unsafe { GetForegroundWindow() } == g.hwnd as HWND
}

pub fn screen_sized(g: &Game) -> bool {
    alive(g) && covers_monitor(g.hwnd as HWND)
}

// Require the original process, a recognized game and a real foreground
// surface. A fullscreen browser or a generic desktop is never enough.
fn eligible_game(path: &str, exe: &str, class: &str, extra: &[String], blocked: &[String]) -> bool {
    if !basename(path).eq_ignore_ascii_case(exe)
        || class.is_empty()
        || class.starts_with("Chrome_WidgetWin")
        || class.starts_with("Mozilla")
        || matches!(
            class,
            "#32770" | "ConsoleWindowClass" | "CabinetWClass" | "Progman" | "WorkerW"
        )
    {
        return false;
    }
    if exe.eq_ignore_ascii_case("GeometryDash.exe") && class != "GLFW30" {
        return false;
    }
    if (exe.eq_ignore_ascii_case("java.exe") || exe.eq_ignore_ascii_case("javaw.exe"))
        && !matches!(class, "GLFW30" | "LWJGL")
    {
        return false;
    }
    recognize(path, class, extra, blocked)
}

pub fn fullscreen_candidate(g: &Game, extra: &[String], blocked: &[String]) -> bool {
    let h = g.hwnd as HWND;
    focused(g)
        && covers_monitor(h)
        && image(g.pid).is_some_and(|p| eligible_game(&p, &g.exe, &class_name(h), extra, blocked))
}

pub fn drawable(g: &Game) -> bool {
    let hwnd = g.hwnd as HWND;
    alive(g) && score(hwnd, true).is_some_and(|v| v > 0)
}

pub fn fixture(pid: u32, dir: &std::path::Path) -> bool {
    image(pid).is_some_and(|p| {
        std::path::Path::new(&p).parent() == Some(dir)
            && basename(&p).eq_ignore_ascii_case("RiftProbeGame.exe")
    })
}

pub fn candidates() -> Vec<String> {
    let pids: HashSet<_> = windows()
        .into_iter()
        .filter(|(hwnd, _)| {
            let h = *hwnd as HWND;
            score(h, true).is_some()
                && !matches!(class_name(h).as_str(), "#32770" | "IME" | "MSCTFIME UI")
        })
        .map(|(_, pid)| pid)
        .collect();
    let mut list: Vec<_> = names(|id| pids.contains(&id)).into_values().collect();
    list.sort_by_cached_key(|file| file.to_lowercase());
    list.dedup_by(|a, b| a.to_lowercase() == b.to_lowercase());
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_does_not_depend_on_a_game_specific_switch() {
        for (file, class) in [
            ("GeometryDash.exe", "GLFW30"),
            ("cs2.exe", "SDL_app"),
            ("javaw.exe", "GLFW30"),
            ("FortniteClient-Win64-Shipping.exe", "UnrealWindow"),
        ] {
            assert!(eligible_game(file, file, class, &[], &[]), "{file}");
            assert!(!eligible_game(
                file,
                file,
                class,
                &[],
                &[file.to_uppercase()]
            ));
        }
        let custom = ["myGame.exe".to_string()];
        assert!(eligible_game(
            "myGame.exe",
            "myGame.exe",
            "SDL_app",
            &custom,
            &[]
        ));
        assert!(!eligible_game(
            "myGame.exe",
            "myGame.exe",
            "SDL_app",
            &custom,
            &custom
        ));
        assert!(!eligible_game("other.exe", "cs2.exe", "SDL_app", &[], &[]));
        assert!(!eligible_game(
            "movie.exe",
            "movie.exe",
            "SDL_app",
            &[],
            &[]
        ));
        assert!(!eligible_game(
            "chrome.exe",
            "chrome.exe",
            "Chrome_WidgetWin_1",
            &["chrome.exe".into()],
            &[]
        ));
        assert!(!eligible_game(
            "explorer.exe",
            "explorer.exe",
            "WorkerW",
            &["explorer.exe".into()],
            &[]
        ));
    }

    #[test]
    fn geometry_dash_is_known_when_fullscreen_loses_focus() {
        let path = r"C:\Program Files (x86)\Steam\steamapps\common\Geometry Dash\GeometryDash.exe";
        for file in [
            path,
            "GEOMETRYDASH.EXE",
            "Geometry Dash.exe",
            "GeometryDash64.exe",
        ] {
            assert!(recognize(file, "GLFW30", &[], &[]));
            assert_eq!(title(file), "Geometry Dash");
            let rule = [basename(file).to_lowercase()];
            assert!(!recognize(file, "GLFW30", &rule, &rule));
        }
        assert_eq!(
            surface_score(true, (0, 0), 0x40018, false, false, true),
            Some(0)
        );
        assert_eq!(
            surface_score(false, (0, 0), 0x40018, false, false, true),
            None
        );
        assert!(surface_score(false, (1920, 1080), 0x40018, false, true, true).unwrap() > 0);
    }

    #[test]
    fn owned_game_surfaces_are_not_taskbar_buttons() {
        let popup = surface_score(false, (640, 360), 0x10000, true, false, true).unwrap();
        let full = surface_score(false, (1280, 720), WS_EX_TOOLWINDOW, true, true, true).unwrap();
        assert!(full > popup);
        assert_eq!(
            surface_score(false, (640, 360), 0, true, false, false),
            None
        );
        assert_eq!(
            surface_score(false, (1280, 720), WS_EX_TOOLWINDOW, true, true, false),
            None
        );
        assert_eq!(
            surface_score(false, (640, 360), WS_EX_NOACTIVATE, true, false, true),
            None
        );
        assert_eq!(surface_score(false, (120, 0), 0, false, false, true), None);
        assert!(!recognize("Unknown.exe", "GLFW30", &[], &[]));
    }

    #[test]
    fn catalog_entries_resolve_consistently() {
        let mut files = HashSet::new();
        for (file, name) in catalog() {
            assert!(files.insert(file.to_lowercase()), "{file}");
            assert!(recognize(&file, "GLFW30", &[], &[]), "{file}");
            assert_eq!(title(&file.to_uppercase()), name);
        }
        assert_eq!(title(r"C:\Games\Indie.2.EXE"), "Indie.2");
    }

    #[test]
    fn manual_rules_are_exact_and_blocking_wins() {
        let custom = ["SpÄtzle.exe".to_string()];
        assert!(recognize(r"D:\Folder\spätzle.EXE", "", &custom, &[]));
        assert!(!recognize("Spätzle.exe", "", &custom, &custom));
        assert!(!recognize("Spätzle.exe.bak", "", &custom, &[]));
        assert!(!recognize("MySpätzle.exe", "", &custom, &[]));
        let block = ["CS2.EXE".into()];
        assert!(!recognize("cs2.exe", "", &[], &block));
        assert!(!recognize(
            r"D:\SteamApps\Common\CS2\cs2.exe",
            "",
            &block,
            &block
        ));
    }

    #[test]
    fn library_names_require_complete_path_components() {
        for path in [
            r"D:\MyLibrary\SteamApps\Common\Demo\Bin\Demo.exe",
            r"C:\Program Files\Epic Games\Demo\Demo.exe",
            "D:/Riot Games/Demo/game/demo.exe",
            r"D:\XboxGames\Demo\Content\LauncherFree\Demo.exe",
            r"D:\Ubisoft Game Launcher\games\Demo\Bin\Demo.exe",
        ] {
            assert!(recognize(path, "", &[], &[]), "{path}");
        }
        for path in [
            r"D:\Games\demo.exe",
            r"D:\notsteamapps\common\demo\Demo.exe",
            r"D:\steamapps\common\demo.exe",
            r"D:\XboxGames\demo\config\demo.exe",
            r"C:\Program Files\Riot Games\Riot Client\Ux.exe",
            r"D:\Epic Games\Launcher\Portal\helper.exe",
            r"D:\SteamApps\Common\Wallpaper Engine\bin64\ui.exe",
            r"D:\Epic Games\Fortnite\FortniteLauncher.exe",
            r"D:\Epic Games\Fortnite\FortniteClient-Win64-Shipping_EAC_EOS.exe",
            r"D:\SteamApps\Common\demo\GameOverlayUI.exe",
            r"D:\SteamApps\Common\demo\chrome.exe",
            r"D:\SteamApps\Common\demo\CrashReportClient.exe",
        ] {
            assert!(!recognize(path, "", &[], &[]), "{path}");
        }
        assert!(!recognize(
            r"D:\Epic Games\Demo\Demo.exe",
            "Chrome_WidgetWin_1",
            &[],
            &[]
        ));
        assert!(!recognize("cs2.exe", "#32770", &[], &[]));
    }

    #[test]
    fn java_requires_a_game_window_and_build_suffixes_are_strict() {
        assert!(!recognize("javaw.exe", "SunAwtFrame", &[], &[]));
        assert!(!recognize("java.exe", "ConsoleWindowClass", &[], &[]));
        assert!(recognize("JAVA.exe", "GLFW30", &[], &[]));
        assert!(recognize("javaw.exe", "LWJGL", &[], &[]));
        assert!(recognize("FiveM_b3095_GTAProcess.exe", "", &[], &[]));
        assert_eq!(title("FiveM_b3095_GTAProcess.exe"), "FiveM");
        assert!(!recognize("FiveM_bFake_GTAProcess.exe", "", &[], &[]));
        assert!(!recognize("FiveM.exe", "", &[], &[]));
    }
}
