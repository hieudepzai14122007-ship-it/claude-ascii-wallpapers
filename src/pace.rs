//! How fast to draw, from what is open on this display and where the user is working.

use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::BOOL;

/// Milliseconds between frames. Windows rounds them up to its 15.6 ms tick: about 21 and 10 a second.
pub const FULL_MS: u32 = 40;
pub const SLOW_MS: u32 = 90;

/// Milliseconds between frames, or `None` to stand still: full speed while the desktop is in use,
/// slow while an app is, and still if this display has a window on it then.
fn pace(app_in_use: bool, has_window: bool) -> Option<u32> {
    match (app_in_use, has_window) {
        (false, _) => Some(FULL_MS),
        (true, false) => Some(SLOW_MS),
        (true, true) => None,
    }
}

/// An app's window the user can see, not the desktop, the taskbar, a widget or an overlay.
unsafe fn is_app(hwnd: HWND) -> bool {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT) != 0 {
            return false;
        }
        // Set for windows on another virtual desktop and for suspended Store apps.
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
        let mut class = [0u16; 16];
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) as usize;
        cloaked == 0 && !["Progman", "WorkerW"].contains(&String::from_utf16_lossy(&class[..n]).as_str())
    }
}

/// Whether `window` is on `display`. A maximized window reaches 8 pixels into the next display.
fn is_on(window: &RECT, display: &RECT) -> bool {
    window.right.min(display.right) - window.left.max(display.left) > 32
        && window.bottom.min(display.bottom) - window.top.max(display.top) > 32
}

/// The pace for the wallpaper window `hwnd`.
///
/// # Safety
/// `hwnd` must be a live window.
pub unsafe fn current(hwnd: HWND) -> Option<u32> {
    unsafe extern "system" fn look(hwnd: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` is the pointer passed below, alive for the whole enumeration.
        unsafe {
            let (display, has_window) = &mut *(found as *mut (RECT, bool));
            let mut rect: RECT = std::mem::zeroed();
            *has_window = is_app(hwnd) && GetWindowRect(hwnd, &mut rect) != 0 && is_on(&rect, display);
            !*has_window as BOOL
        }
    }
    unsafe {
        let front = GetForegroundWindow();
        let app_in_use = front != null_mut() && is_app(front);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info);
        let mut found = (info.rcMonitor, false);
        if app_in_use {
            EnumWindows(Some(look), &raw mut found as LPARAM);
        }
        pace(app_in_use, found.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_display_goes_on_slowly() {
        assert_eq!(pace(false, true), Some(FULL_MS));
        assert_eq!(pace(true, false), Some(SLOW_MS));
        assert_eq!(pace(true, true), None);
        let (left, main) = (RECT { left: -1366, top: 110, right: 0, bottom: 878 }, RECT { left: 0, top: 0, right: 1920, bottom: 1080 });
        let maximized = RECT { left: -8, top: 28, right: 1928, bottom: 1088 };
        assert!(is_on(&maximized, &main) && !is_on(&maximized, &left));
        assert!(is_on(&RECT { left: -200, top: 300, right: 400, bottom: 600 }, &left));
    }

    /// Lists what counts as an app window now: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn list_windows() {
        unsafe extern "system" fn show(hwnd: HWND, _: LPARAM) -> BOOL {
            unsafe {
                if is_app(hwnd) {
                    let (mut r, mut class, mut title): (RECT, _, _) = (std::mem::zeroed(), [0u16; 64], [0u16; 40]);
                    GetWindowRect(hwnd, &mut r);
                    let c = GetClassNameW(hwnd, class.as_mut_ptr(), 64) as usize;
                    let t = GetWindowTextW(hwnd, title.as_mut_ptr(), 40) as usize;
                    println!("{} | {} | {},{} {}x{}", String::from_utf16_lossy(&class[..c]), String::from_utf16_lossy(&title[..t]), r.left, r.top, r.right - r.left, r.bottom - r.top);
                }
                1
            }
        }
        let start = std::time::Instant::now();
        unsafe { EnumWindows(Some(show), 0) };
        println!("took {:?}", start.elapsed());
    }
}
