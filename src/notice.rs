//! Short-lived, click-through notification on the game's monitor. The Tao
//! thread already pumps Win32 messages, including our one-shot timer.
use std::{cell::RefCell, ptr::null_mut, sync::OnceLock};
use windows_sys::{
    w,
    Win32::{
        Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

#[link(name = "user32")]
extern "system" {
    fn GetDpiForWindow(hwnd: HWND) -> u32;
}

const CLASS: *const u16 = w!("Rift.Notice.V1");
const TIMEOUT: usize = 1;
static REGISTERED: OnceLock<bool> = OnceLock::new();

struct Notice {
    hwnd: HWND,
    title: Vec<u16>,
    detail: Vec<u16>,
    bad: bool,
    dpi: i32,
}

thread_local! {
    static ACTIVE: RefCell<Option<Notice>> = const { RefCell::new(None) };
}

fn rgb(r: u32, g: u32, b: u32) -> COLORREF {
    r | (g << 8) | (b << 16)
}

unsafe fn draw(dc: HDC, notice: &Notice) {
    let px = |n: i32| (n * notice.dpi + 48) / 96;
    let mut bounds = RECT::default();
    GetClientRect(notice.hwnd, &mut bounds);
    let accent = if notice.bad {
        rgb(255, 119, 119)
    } else {
        rgb(192, 251, 86)
    };
    let background = CreateSolidBrush(rgb(23, 24, 29));
    FillRect(dc, &bounds, background);
    DeleteObject(background);
    let rail = CreateSolidBrush(accent);
    FillRect(
        dc,
        &RECT {
            right: px(5),
            ..bounds
        },
        rail,
    );
    DeleteObject(rail);

    let disc = CreateEllipticRgn(px(18), px(22), px(54), px(58));
    let tint = CreateSolidBrush(if notice.bad {
        rgb(64, 34, 40)
    } else {
        rgb(43, 54, 34)
    });
    FillRgn(dc, disc, tint);
    DeleteObject(tint);
    DeleteObject(disc);
    let pen = CreatePen(PS_SOLID, px(3), accent);
    let old = SelectObject(dc, pen);
    if notice.bad {
        MoveToEx(dc, px(30), px(34), null_mut());
        LineTo(dc, px(42), px(46));
        MoveToEx(dc, px(30), px(46), null_mut());
        LineTo(dc, px(42), px(34));
    } else {
        MoveToEx(dc, px(28), px(40), null_mut());
        LineTo(dc, px(34), px(46));
        LineTo(dc, px(44), px(34));
    }
    SelectObject(dc, old);
    DeleteObject(pen);

    SetBkMode(dc, TRANSPARENT as i32);
    for (text, top, size, weight, color) in [
        (
            &notice.title,
            if notice.detail.is_empty() { 28 } else { 15 },
            17,
            FW_SEMIBOLD,
            rgb(246, 247, 250),
        ),
        (&notice.detail, 40, 14, FW_NORMAL, rgb(178, 181, 194)),
    ] {
        if text.is_empty() {
            continue;
        }
        let font = CreateFontW(
            -px(size),
            0,
            0,
            0,
            weight as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            w!("Segoe UI"),
        );
        let previous = SelectObject(dc, font);
        SetTextColor(dc, color);
        let mut line = RECT {
            left: px(67),
            top: px(top),
            right: bounds.right - px(16),
            bottom: px(top + 24),
        };
        DrawTextW(
            dc,
            text.as_ptr(),
            text.len() as i32,
            &mut line,
            DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
        SelectObject(dc, previous);
        DeleteObject(font);
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            if !dc.is_null() {
                ACTIVE.with_borrow(|slot| {
                    if let Some(item) = slot.as_ref().filter(|n| n.hwnd == hwnd) {
                        draw(dc, item);
                    }
                });
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_TIMER if wp == TIMEOUT => {
            KillTimer(hwnd, TIMEOUT);
            DestroyWindow(hwnd);
            0
        }
        WM_NCDESTROY => {
            let _ = ACTIVE.try_with(|cell| {
                if let Ok(mut slot) = cell.try_borrow_mut() {
                    if slot.as_ref().is_some_and(|n| n.hwnd == hwnd) {
                        *slot = None;
                    }
                }
            });
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn show(target: Option<usize>, title: &str, detail: &str, bad: bool) {
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        if !REGISTERED.get_or_init(|| {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: CLASS,
                ..Default::default()
            }) != 0
        }) {
            return;
        }
        let owner = target
            .map(|h| h as HWND)
            .filter(|h| IsWindow(*h) != 0)
            .unwrap_or_else(|| GetForegroundWindow());
        let monitor = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }
        let area = info.rcWork;
        // Create hidden on the target monitor so its own DPI drives layout.
        // No parent or owner relation to the external game process.
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED,
            CLASS,
            w!("Rift"),
            WS_POPUP,
            area.left,
            area.top,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let px = |n: i32| (n * dpi + 48) / 96;
        let margin = px(20);
        let width = px(358).min(area.right - area.left - 2 * margin);
        let height = px(80);
        if width <= px(100) || SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA) == 0 {
            DestroyWindow(hwnd);
            return;
        }
        // Best effort: some capture paths bypass desktop composition.
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, px(24), px(24));
        if !region.is_null() && SetWindowRgn(hwnd, region, 0) == 0 {
            DeleteObject(region); // On success the system owns it.
        }
        let next = Notice {
            hwnd,
            dpi,
            bad,
            title: title.encode_utf16().collect(),
            detail: detail.encode_utf16().collect(),
        };
        if let Some(old) = ACTIVE.replace(Some(next)) {
            DestroyWindow(old.hwnd);
        }
        if SetTimer(hwnd, TIMEOUT, 2100, None) == 0
            || SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                area.right - margin - width,
                area.top + margin,
                width,
                height,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
            ) == 0
        {
            DestroyWindow(hwnd);
        }
    }
}
