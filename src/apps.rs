//! On-demand Windows audio picker. Only executable basenames and process IDs
//! leave this module. No window text, file paths or command lines are read.
use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::{
    core::Interface,
    Win32::{Foundation::RPC_E_CHANGED_MODE, Media::Audio::*, System::Com::*},
};
use windows_sys::Win32::{
    Foundation::{HWND, INVALID_HANDLE_VALUE, LPARAM},
    System::Diagnostics::ToolHelp::*,
    UI::WindowsAndMessaging::*,
};

struct Process {
    name: String,
    parent: u32,
}

fn processes() -> HashMap<u32, Process> {
    let mut processes = HashMap::new();
    // SAFETY: ToolHelp returns an owned snapshot on success. The iterator
    // copies each entry into the initialized, correctly sized structure.
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle == INVALID_HANDLE_VALUE {
            return processes;
        }
        let snapshot = OwnedHandle::from_raw_handle(handle);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snapshot.as_raw_handle(), &mut entry);
        while ok != 0 {
            let len = entry
                .szExeFile
                .iter()
                .position(|&x| x == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if entry.th32ProcessID != 0 && name.to_ascii_lowercase().ends_with(".exe") {
                processes.insert(
                    entry.th32ProcessID,
                    Process {
                        name,
                        parent: entry.th32ParentProcessID,
                    },
                );
            }
            ok = Process32NextW(snapshot.as_raw_handle(), &mut entry);
        }
    }
    processes
}

unsafe extern "system" fn window(hwnd: HWND, data: LPARAM) -> i32 {
    // EnumWindows calls synchronously, with the pointer supplied by list().
    if IsWindowVisible(hwnd) != 0
        && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
    {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != 0 {
            (*(data as *mut HashSet<u32>)).insert(pid);
        }
    }
    1
}

struct Apartment(bool);
impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: balanced on this thread, after all COM objects drop.
            unsafe { CoUninitialize() };
        }
    }
}

fn active_audio(pids: &mut HashSet<u32>) -> windows::core::Result<()> {
    // Include applications routed to any active playback device, even when
    // minimized to the tray. This only inspects session state, never samples.
    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        if hr != RPC_E_CHANGED_MODE {
            hr.ok()?;
        }
        let _apartment = Apartment(hr.is_ok());
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..devices.GetCount()? {
            // A device or session may disappear mid-scan. Keep other results.
            let Ok(sessions) = devices
                .Item(i)
                .and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None))
                .and_then(|m| m.GetSessionEnumerator())
            else {
                continue;
            };
            for j in 0..sessions.GetCount().unwrap_or_default() {
                let Ok(session) = sessions.GetSession(j) else {
                    continue;
                };
                if session.GetState().ok() != Some(AudioSessionStateActive) {
                    continue;
                }
                if let Ok(pid) = session
                    .cast::<IAudioSessionControl2>()
                    .and_then(|s| s.GetProcessId())
                {
                    if pid != 0 {
                        pids.insert(pid);
                    }
                }
            }
        }
    }
    Ok(())
}

fn choices(processes: &HashMap<u32, Process>, pids: HashSet<u32>, own: u32) -> Vec<(String, u32)> {
    let mut roots = HashSet::new();
    let mut result = Vec::new();
    for mut pid in pids {
        let Some(mut app) = processes.get(&pid) else {
            continue;
        };
        // Chrome and Electron audio is commonly rendered by a child. Walk
        // same-name parents only, never the launcher that started a game.
        // Bound the walk in case a parent exited and its PID was reused.
        for _ in 0..32 {
            let Some(parent) = processes.get(&app.parent) else {
                break;
            };
            if app.parent == pid || !parent.name.eq_ignore_ascii_case(&app.name) {
                break;
            }
            pid = app.parent;
            app = parent;
        }
        if pid == own || app.parent == own || !roots.insert(pid) {
            continue;
        }
        if matches!(
            app.name.to_ascii_lowercase().as_str(),
            "explorer.exe"
                | "shellexperiencehost.exe"
                | "startmenuexperiencehost.exe"
                | "searchhost.exe"
                | "textinputhost.exe"
                | "applicationframehost.exe"
                | "svchost.exe"
                | "runtimebroker.exe"
                | "dwm.exe"
                | "audiodg.exe"
                | "systemsettings.exe"
        ) {
            continue;
        }
        result.push((app.name.clone(), pid));
    }
    result.sort_by_cached_key(|(name, pid)| (name.to_lowercase(), *pid));
    result
}

pub fn list() -> Vec<(String, u32)> {
    let mut pids = HashSet::<u32>::new();
    // SAFETY: pids is exclusively borrowed for the synchronous enumeration.
    unsafe { EnumWindows(Some(window), std::ptr::addr_of_mut!(pids) as LPARAM) };
    let _ = active_audio(&mut pids);
    choices(&processes(), pids, std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_children_collapse_to_distinct_application_roots() {
        let tree = [
            (10, "explorer.exe", 0),
            (12, "chrome.exe", 10),
            (13, "Chrome.exe", 12),
            (14, "chrome.exe", 13),
            (15, "chrome.exe", 10),
            (20, "Discord.exe", 10),
            (21, "Discord.exe", 20),
            (30, "launcher.exe", 10),
            (31, "game.exe", 30),
            (40, "Rift.exe", 10),
            (41, "msedgewebview2.exe", 40),
            (42, "msedgewebview2.exe", 41),
        ]
        .into_iter()
        .map(|(pid, name, parent)| {
            (
                pid,
                Process {
                    name: name.into(),
                    parent,
                },
            )
        })
        .collect();
        let pids = HashSet::from([10, 12, 14, 15, 21, 31, 40, 42, 99]);
        assert_eq!(
            choices(&tree, pids, 40),
            vec![
                ("chrome.exe".into(), 12),
                ("chrome.exe".into(), 15),
                ("Discord.exe".into(), 20),
                ("game.exe".into(), 31)
            ]
        );
    }
}
