//! Checks for the explicitly enabled fullscreen display fallback. An output
//! index belongs to a DXGI adapter, never to the order returned by GDI.
use std::mem::size_of;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ERROR_NOT_FOUND};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{
        ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFOEXW, MONITOR_DEFAULTTONULL,
    },
    UI::WindowsAndMessaging::{
        GetAncestor, GetClientRect, GetDesktopWindow, GetForegroundWindow, GetShellWindow,
        GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, GA_ROOT,
    },
};

#[link(name = "user32")]
extern "system" {
    fn SetThreadDpiAwarenessContext(context: isize) -> isize;
}

struct PhysicalPixels(isize);

impl PhysicalPixels {
    fn enter() -> Option<Self> {
        // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2. Coordinates reported by
        // Win32 and DXGI must be in the same units even across mixed-DPI displays.
        let previous = unsafe { SetThreadDpiAwarenessContext(-4) };
        (previous != 0).then(|| Self(previous))
    }
}

impl Drop for PhysicalPixels {
    fn drop(&mut self) {
        unsafe {
            SetThreadDpiAwarenessContext(self.0);
        }
    }
}

type Bounds = [i32; 4];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Display {
    handle: usize,
    bounds: Bounds,
    device: [u16; 32],
}

// Ignore storage beyond the terminating NUL. The APIs use fixed-size arrays
// and need not agree on the padding following the device name.
fn device_key(mut name: [u16; 32]) -> [u16; 32] {
    if let Some(end) = name.iter().position(|&c| c == 0) {
        name[end..].fill(0);
    }
    name
}

fn covers(client: Bounds, screen: Bounds) -> bool {
    client[0] < client[2]
        && client[1] < client[3]
        && screen[0] < screen[2]
        && screen[1] < screen[3]
        && client.iter().zip(screen).all(|(a, b)| a.abs_diff(b) <= 2)
}

fn foreground_owner(window: HWND, pid: u32) -> bool {
    if window.is_null() || pid == 0 || pid == std::process::id() {
        return false;
    }
    // User32 validates these borrowed handles. Never change focus or attach
    // to the game's input queue.
    unsafe {
        let mut actual = 0;
        if GetForegroundWindow() != window
            || IsWindow(window) == 0
            || IsWindowVisible(window) == 0
            || IsIconic(window) != 0
            || GetAncestor(window, GA_ROOT) != window
            || window == GetDesktopWindow()
            || GetWindowThreadProcessId(window, &mut actual) == 0
            || actual != pid
        {
            return false;
        }
        let shell = GetShellWindow();
        let mut shell_pid = 0;
        if !shell.is_null()
            && (shell == window
                || GetWindowThreadProcessId(shell, &mut shell_pid) == 0
                || shell_pid == pid)
        {
            return false;
        }
    }
    true
}

fn fullscreen(hwnd: usize, pid: u32) -> Option<Display> {
    let window = hwnd as HWND;
    if !foreground_owner(window, pid) {
        return None;
    }
    unsafe {
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONULL);
        if monitor.is_null() {
            return None;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let mut client = RECT::default();
        if GetMonitorInfoW(monitor, std::ptr::addr_of_mut!(info).cast()) == 0
            || info.szDevice[0] == 0
            || GetClientRect(window, &mut client) == 0
        {
            return None;
        }
        // Outer bounds include the title bar and invisible resize borders.
        let mut top = POINT {
            x: client.left,
            y: client.top,
        };
        let mut bottom = POINT {
            x: client.right,
            y: client.bottom,
        };
        let r = info.monitorInfo.rcMonitor;
        let bounds = [r.left, r.top, r.right, r.bottom];
        if ClientToScreen(window, &mut top) == 0
            || ClientToScreen(window, &mut bottom) == 0
            || !covers([top.x, top.y, bottom.x, bottom.y], bounds)
            || MonitorFromWindow(window, MONITOR_DEFAULTTONULL) != monitor
            || !foreground_owner(window, pid)
        {
            return None;
        }
        Some(Display {
            handle: monitor as usize,
            bounds,
            device: device_key(info.szDevice),
        })
    }
}

// Require the output handle, GDI name and physical coordinates to agree.
// Cloned outputs or partially changed mappings cannot be selected safely.
fn unique_output(wanted: Display, outputs: &[(u32, Display)]) -> Option<u32> {
    let mut matched = None;
    for (index, output) in outputs {
        if output.handle == wanted.handle
            || output.bounds == wanted.bounds
            || output.device == wanted.device
        {
            if *output != wanted || matched.is_some() {
                return None;
            }
            matched = Some(*index);
        }
    }
    matched
}

/// Read the physical dimensions for ddagrab's output index once at startup.
/// Enumerating the UI window's monitor could select the wrong screen.
pub fn desktop_height(output: u32) -> Option<u32> {
    let _dpi = PhysicalPixels::enter()?;
    // SAFETY: DXGI returns owned interfaces and a copied output description.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let adapter = factory.EnumAdapters1(0).ok()?;
        let desc = adapter.EnumOutputs(output).ok()?.GetDesc().ok()?;
        let r = desc.DesktopCoordinates;
        (desc.AttachedToDesktop.as_bool() && r.bottom > r.top).then(|| r.bottom.abs_diff(r.top))
    }
}

/// Resolve one output on adapter 0 at capture startup. Never guess an index
/// from the primary display or from an unrelated monitor enumeration.
pub fn target(hwnd: usize, pid: u32) -> Option<(u32, usize)> {
    let _dpi = PhysicalPixels::enter()?;
    let wanted = fullscreen(hwnd, pid)?;
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let adapter = factory.EnumAdapters1(0).ok()?;
        let mut outputs = Vec::new();
        for i in 0..64 {
            match adapter.EnumOutputs(i) {
                Ok(output) => {
                    let desc = output.GetDesc().ok()?;
                    if !desc.AttachedToDesktop.as_bool() {
                        continue;
                    }
                    let r = desc.DesktopCoordinates;
                    outputs.push((
                        i,
                        Display {
                            handle: desc.Monitor.0 as usize,
                            bounds: [r.left, r.top, r.right, r.bottom],
                            device: device_key(desc.DeviceName),
                        },
                    ));
                }
                Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => {
                    let index = unique_output(wanted, &outputs)?;
                    if !factory.IsCurrent().as_bool() || fullscreen(hwnd, pid)? != wanted {
                        return None;
                    }
                    return Some((index, wanted.handle));
                }
                Err(_) => return None,
            }
        }
    }
    None
}

/// Cheap repeated check during display capture. Stop and discard if this fails.
pub fn dimensions(hwnd: usize, pid: u32, monitor: usize) -> Option<(i32, i32)> {
    let _dpi = PhysicalPixels::enter()?;
    let display = fullscreen(hwnd, pid)?;
    let [l, t, r, b] = display.bounds;
    let w = r.checked_sub(l)? & !3;
    let h = b.checked_sub(t)? & !1;
    (display.handle == monitor && (160..=8192).contains(&w) && (90..=8192).contains(&h))
        .then_some((w, h))
}

pub fn eligible(hwnd: usize, pid: u32, monitor: usize) -> bool {
    if monitor == 0 {
        return false;
    }
    let Some(_dpi) = PhysicalPixels::enter() else {
        return false;
    };
    fullscreen(hwnd, pid).is_some_and(|display| display.handle == monitor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(handle: usize, bounds: Bounds) -> Display {
        Display {
            handle,
            bounds,
            device: [handle as u16; 32],
        }
    }

    #[test]
    fn physical_edges_on_negative_and_offset_screens() {
        let monitor = [-2560, -180, 0, 1260];
        assert!(covers(monitor, monitor));
        assert!(covers([-2558, -182, -2, 1262], monitor));
        for edge in 0..4 {
            for delta in [-3, 3] {
                let mut client = monitor;
                client[edge] += delta;
                assert!(!covers(client, monitor));
            }
        }
    }

    #[test]
    fn excludes_maximized_letterboxed_and_spanning_clients() {
        let screen = [0, 0, 1920, 1080];
        assert!(!covers([0, 32, 1920, 1040], screen));
        assert!(!covers([0, 0, 1920, 1040], screen));
        assert!(!covers([-1920, 0, 1920, 1080], screen));
        assert!(!covers([0, 0, 1280, 720], screen));
        assert!(!covers([0; 4], [0; 4]));
        assert!(!covers([i32::MIN, 0, 1920, 1080], screen));
    }

    #[test]
    fn keeps_dxgi_indices_and_rejects_missing_or_ambiguous_mappings() {
        let left = display(1, [-1920, 0, 0, 1080]);
        let right = display(2, [0, 0, 2560, 1440]);
        let outputs = [(0, right), (3, left)];
        assert_eq!(unique_output(left, &outputs), Some(3));
        assert_eq!(unique_output(right, &outputs), Some(0));
        assert_eq!(unique_output(left, &[(0, right)]), None);
        assert_eq!(unique_output(left, &[]), None);
        assert_eq!(unique_output(left, &[(0, left), (1, left)]), None);
        for invalid in [
            Display {
                handle: right.handle,
                ..left
            },
            Display {
                bounds: right.bounds,
                ..left
            },
            Display {
                device: right.device,
                ..left
            },
        ] {
            assert_eq!(unique_output(left, &[(0, invalid)]), None);
            assert_eq!(unique_output(left, &[(0, left), (1, invalid)]), None);
        }
    }
}
