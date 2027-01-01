use crate::{glyph::glyph, Msg, Proxy};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};
use std::{ffi::OsStr, os::windows::ffi::OsStrExt, path::Path, ptr};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, JobObjects::*, Memory::*, Threading::*},
    UI::WindowsAndMessaging::*,
};

pub const TITLE: &str = "Rift  •  Game Clips";
fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
pub fn error(msg: &str) {
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            wide(msg).as_ptr(),
            wide("Rift").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

// Keep these handles until process exit. A second launch restores the existing
// window even if it is in the tray. Children are terminated on a crash as well.
pub fn acquire() -> bool {
    unsafe {
        let mutex = CreateMutexW(
            ptr::null(),
            0,
            wide(r"Local\Rift.Replay.Single.V1").as_ptr(),
        );
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let win = FindWindowW(ptr::null(), wide(TITLE).as_ptr());
            if !win.is_null() {
                ShowWindow(win, SW_RESTORE);
                SetForegroundWindow(win);
            }
            return false;
        }
        true
    }
}
pub fn protect_children() -> bool {
    unsafe {
        let handle = CreateJobObjectW(ptr::null(), ptr::null());
        if handle.is_null() {
            return false;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            ptr::addr_of!(info).cast(),
            std::mem::size_of_val(&info) as u32,
        ) == 0
            || AssignProcessToJobObject(handle, GetCurrentProcess()) == 0
        {
            CloseHandle(handle);
            return false;
        }
        true
    }
}
pub fn copy_file(hwnd: isize, path: &Path) -> Result<(), String> {
    // Windows CF_HDROP, a DROPFILES header followed by double-NUL UTF-16.
    let mut name = wide(path);
    name.push(0);
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, 20 + name.len() * 2);
        if handle.is_null() {
            return Err("Zu wenig Speicher.".into());
        }
        let data = GlobalLock(handle).cast::<u8>();
        if data.is_null() {
            GlobalFree(handle);
            return Err("Kopieren fehlgeschlagen.".into());
        }
        data.cast::<u32>().write(20);
        data.add(16).cast::<u32>().write(1);
        ptr::copy_nonoverlapping(name.as_ptr(), data.add(20).cast(), name.len());
        GlobalUnlock(handle);
        for _ in 0..5 {
            if OpenClipboard(hwnd as HWND) != 0 {
                let ok = EmptyClipboard() != 0 && !SetClipboardData(15, handle).is_null();
                CloseClipboard();
                if ok {
                    return Ok(());
                }
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(6));
        }
        GlobalFree(handle);
    }
    Err("Zwischenablage ist belegt. Versuch es noch einmal.".into())
}
pub fn icon(active: bool) -> Icon {
    Icon::from_rgba(glyph(32, active), 32, 32).unwrap()
}
pub struct Tray {
    pub tray: TrayIcon,
    show: MenuItem,
    toggle: MenuItem,
    save: MenuItem,
    folder: MenuItem,
    quit: MenuItem,
    english: bool,
    last: Option<(bool, bool, String, bool)>,
    game_status: Option<String>,
    paused: bool,
}
impl Tray {
    pub fn new(proxy: Proxy) -> Result<Self, String> {
        let menu = Menu::new();
        let show = MenuItem::new("Rift öffnen", true, None);
        let toggle = MenuItem::new("Automatik pausieren", true, None);
        let save = MenuItem::new("Clip speichern", false, None);
        let folder = MenuItem::new("Clip-Ordner", true, None);
        let quit = MenuItem::new("Beenden", true, None);
        menu.append_items(&[
            &show,
            &PredefinedMenuItem::separator(),
            &toggle,
            &save,
            &folder,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .map_err(|e| e.to_string())?;
        let ids = [
            (&show, "show"),
            (&toggle, "toggle"),
            (&save, "save"),
            (&folder, "folder"),
            (&quit, "quit"),
        ]
        .map(|(item, op)| (item.id().clone(), op));
        let p = proxy.clone();
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            if let Some((_, action)) = ids.iter().find(|(id, _)| *id == e.id) {
                let _ = p.send_event(Msg::action(action));
            }
        }));
        TrayIconEvent::set_event_handler(Some(move |event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                let _ = proxy.send_event(Msg::action("show"));
            }
        }));
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Rift · Warte auf ein Spiel")
            .with_icon(icon(false))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tray,
            show,
            toggle,
            save,
            folder,
            quit,
            english: false,
            last: None,
            game_status: None,
            paused: false,
        })
    }
    pub fn set_english(&mut self, english: bool) {
        if self.english == english {
            return;
        }
        self.english = english;
        self.show
            .set_text(if english { "Open Rift" } else { "Rift öffnen" });
        self.folder.set_text(if english {
            "Open clips folder"
        } else {
            "Clip-Ordner"
        });
        self.quit.set_text(if english { "Quit" } else { "Beenden" });
        self.refresh_text();
    }
    pub fn update(
        &mut self,
        active: bool,
        ready: bool,
        key: &str,
        busy: bool,
        paused: bool,
        game_status: Option<&str>,
    ) {
        if self.game_status.as_deref() != game_status {
            self.last = None;
            self.game_status = game_status.map(str::to_string);
        }
        if self.paused != paused {
            self.last = None;
            self.paused = paused;
        }
        if let Some((a, r, k, b)) = &self.last {
            if (*a, *r, k.as_str(), *b) == (active, ready, key, busy) {
                return;
            }
        }
        self.last = Some((active, ready, key.to_owned(), busy));
        self.refresh_text();
        self.save.set_enabled(ready && !busy);
        let _ = self.tray.set_icon(Some(icon(active)));
    }
    fn refresh_text(&self) {
        let (active, ready, key, busy) = match &self.last {
            Some((a, r, k, b)) => (*a, *r, k.as_str(), *b),
            None => (false, false, "", false),
        };
        let text = |de, en| if self.english { en } else { de };
        self.toggle.set_text(if self.paused {
            text("Automatik fortsetzen", "Resume auto capture")
        } else {
            text("Aufnahme pausieren", "Pause capture")
        });
        self.save.set_text(if busy {
            text("Speichert …", "Saving…")
        } else {
            text("Clip speichern", "Save clip")
        });
        let mode = if !active {
            if self.paused {
                text("Pausiert", "Paused")
            } else {
                text("Warte auf ein Spiel", "Waiting for a game")
            }
        } else if ready {
            text("Clip bereit", "Ready to clip")
        } else {
            text("Aufnahme startet …", "Starting recording…")
        };
        let tip = if let Some(status) = &self.game_status {
            format!("Rift · {status}")
        } else if self.last.is_none() {
            format!("Rift · {mode}")
        } else {
            let shortcut = match key {
                "Hotkey belegt" | "Shortcut in use" => text("Hotkey belegt", "Shortcut in use"),
                "" | "Kein Hotkey" | "Nicht belegt" | "No shortcut" => {
                    text("Kein Hotkey", "No shortcut")
                }
                _ => key,
            };
            format!("Rift · {mode} · {shortcut}")
        };
        let _ = self.tray.set_tooltip(Some(tip));
    }
}

pub struct Keys {
    isolated: bool,
    manager: GlobalHotKeyManager,
    pub current: Option<HotKey>,
    pub toggle: Option<HotKey>,
}
pub fn key(n: u32) -> Option<HotKey> {
    let code = match n {
        5 => Code::F5,
        6 => Code::F6,
        7 => Code::F7,
        8 => Code::F8,
        9 => Code::F9,
        10 => Code::F10,
        11 => Code::F11,
        _ => return None,
    };
    Some(HotKey::new(None, code))
}
impl Keys {
    pub fn isolated(&self) -> bool {
        self.isolated
    }
    // Test only the hotkey delivery path of this application's hidden
    // window. No keyboard events are sent to the desktop or other apps.
    pub fn self_test_f8(&self) -> Result<(), String> {
        let key = self.current.ok_or("Hotkey missing")?;
        if Some(key) != crate::system::key(8) {
            return Err("Expected F8 in the test profile".into());
        }
        unsafe {
            let mut handle = ptr::null_mut();
            loop {
                handle = FindWindowExW(
                    ptr::null_mut(),
                    handle,
                    wide("global_hotkey_app").as_ptr(),
                    ptr::null(),
                );
                if handle.is_null() {
                    return Err("Test hotkey window unavailable".into());
                }
                let mut pid = 0;
                let thread = GetWindowThreadProcessId(handle, &mut pid);
                if pid == std::process::id() && thread == GetCurrentThreadId() {
                    if PostMessageW(handle, WM_HOTKEY, key.id() as usize, 0x77 << 16) == 0 {
                        return Err("WM_HOTKEY failed".into());
                    }
                    return Ok(());
                }
            }
        }
    }
    pub fn release(&mut self) {
        if let Some(key) = self.current.take().filter(|_| !self.isolated) {
            let _ = self.manager.unregister(key);
        }
    }
    pub fn new(proxy: Proxy, isolated: bool) -> Result<Self, String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
        global_hotkey::GlobalHotKeyEvent::set_event_handler(Some(
            move |e: global_hotkey::GlobalHotKeyEvent| {
                if e.state == global_hotkey::HotKeyState::Pressed {
                    let _ = proxy.send_event(Msg::Key(e.id));
                }
            },
        ));
        let toggle = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::F8);
        let toggle = if isolated {
            None
        } else {
            manager.register(toggle).ok().map(|_| toggle)
        };
        Ok(Self {
            isolated,
            manager,
            current: None,
            toggle,
        })
    }
    pub fn assign(&mut self, n: u32) -> Result<(), String> {
        let new = key(n).ok_or("Ungültige Taste.")?;
        if self.isolated {
            self.current = Some(new);
            return Ok(());
        }
        if self.current == Some(new) {
            return Ok(());
        }
        self.manager
            .register(new)
            .map_err(|_| format!("F{n} ist belegt. Wähle eine andere Taste."))?;
        if let Some(old) = self.current.replace(new) {
            let _ = self.manager.unregister(old);
        }
        Ok(())
    }
}
pub fn job_count() -> u32 {
    unsafe {
        let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
        QueryInformationJobObject(
            ptr::null_mut(),
            JobObjectBasicAccountingInformation,
            ptr::addr_of_mut!(info).cast(),
            std::mem::size_of_val(&info) as u32,
            ptr::null_mut(),
        );
        info.ActiveProcesses
    }
}
pub fn process_us() -> u64 {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTimePreciseAsFileTime(now: *mut FILETIME);
    }
    fn ticks(t: FILETIME) -> u64 {
        (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
    }
    unsafe {
        let mut times: [FILETIME; 5] = std::mem::zeroed();
        let p = times.as_mut_ptr();
        if GetProcessTimes(GetCurrentProcess(), p, p.add(1), p.add(2), p.add(3)) == 0 {
            return 0;
        }
        GetSystemTimePreciseAsFileTime(p.add(4));
        ticks(times[4]).saturating_sub(ticks(times[0])) / 10
    }
}

// Only the explicit user switch in Settings changes startup for this user.
// Do not modify the machine-wide startup list or use a background service.
pub fn login(on: bool) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;
    let path = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let name = wide("RiftReplay");
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let line = wide(format!("\"{}\" --tray", exe.display()));
    if on && line.len() > 260 {
        return Err("Pfad für Windows-Autostart zu lang.".into());
    }
    let code = unsafe {
        if on {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                line.as_ptr().cast(),
                (line.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, path.as_ptr(), name.as_ptr())
        }
    };
    if code == 0 || (!on && code == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!(
            "Windows-Autostart konnte nicht geändert werden ({code})."
        ))
    }
}
