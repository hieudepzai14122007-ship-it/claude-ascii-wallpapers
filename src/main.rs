//! Claude ASCII, a live wallpaper for frame-rust ("application" type). One small Win32 window drawn
//! with GDI. frame-rust finds the window, puts it behind the desktop icons and closes it.
#![windows_subsystem = "windows"]

mod pace;

#[cfg(not(any(feature = "aurora", feature = "blackhole", feature = "bonsai", feature = "circuit", feature = "city", feature = "clouds", feature = "deep", feature = "fishing", feature = "house", feature = "island", feature = "library", feature = "lighthouse", feature = "limbus", feature = "observatory", feature = "planet", feature = "railway", feature = "solar", feature = "starmap", feature = "whale")))]
use claude_ascii::art::{Art, COLORS};
#[cfg(feature = "bonsai")]
use claude_ascii::bonsai::{Art, COLORS};
#[cfg(feature = "circuit")]
use claude_ascii::circuit::{Art, COLORS};
#[cfg(feature = "fishing")]
use claude_ascii::fishing::{Art, COLORS};
#[cfg(feature = "blackhole")]
use claude_ascii::blackhole::{Art, COLORS};
#[cfg(feature = "whale")]
use claude_ascii::whale::{Art, COLORS};
#[cfg(feature = "city")]
use claude_ascii::city::{Art, COLORS};
#[cfg(feature = "railway")]
use claude_ascii::railway::{Art, COLORS};
#[cfg(feature = "observatory")]
use claude_ascii::observatory::{Art, COLORS};
#[cfg(feature = "clouds")]
use claude_ascii::clouds::{Art, COLORS};
#[cfg(feature = "deep")]
use claude_ascii::deep::{Art, COLORS};
#[cfg(feature = "solar")]
use claude_ascii::solar::{Art, COLORS};
#[cfg(feature = "starmap")]
use claude_ascii::starmap::{Art, COLORS};
#[cfg(feature = "aurora")]
use claude_ascii::aurora::{Art, COLORS};
#[cfg(feature = "house")]
use claude_ascii::house::{Art, COLORS};
#[cfg(feature = "island")]
use claude_ascii::island::{Art, COLORS};
#[cfg(feature = "library")]
use claude_ascii::library::{Art, COLORS};
#[cfg(feature = "lighthouse")]
use claude_ascii::lighthouse::{Art, COLORS};
#[cfg(feature = "limbus")]
use claude_ascii::limbus::{Art, COLORS};
#[cfg(feature = "planet")]
use claude_ascii::planet::{Art, COLORS};
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::w;

/// The timers: a frame, the end of the wait for a host, and a look at what is on the display.
const FRAME: usize = 1;
const NO_HOST: usize = 2;
const LOOK: usize = 3;
const GLYPHS: i32 = 95;
/// Rows of cells sent to the screen together. A call per cell cost 16 ms a frame.
const BAND: usize = 8;
/// So many columns without a change, and what is behind them is sent on its own.
const GAP: usize = 24;

struct App {
    art: Art,
    /// The cells on the screen; only bands with a change are drawn.
    shown: Vec<u16>,
    /// The pixels of every character in every colour, drawn once.
    atlas: Vec<u32>,
    /// The pixels of one band.
    band: Vec<u32>,
    last: Instant,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static PACE: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Describes 32-bit pixels, top row first.
fn pixels(width: i32, height: i32) -> BITMAPINFO {
    // SAFETY: a plain struct for which zeroes are valid.
    let mut info: BITMAPINFO = unsafe { std::mem::zeroed() };
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width,
        biHeight: -height,
        biPlanes: 1,
        biBitCount: 32,
        ..info.bmiHeader
    };
    info
}

const fn colorref(rgb: u32) -> u32 {
    (rgb & 0xff) << 16 | rgb & 0xff00 | rgb >> 16
}

impl App {
    /// # Safety
    /// `hwnd` must be a live window of this thread.
    unsafe fn new(hwnd: HWND, width: i32, height: i32) -> Self {
        unsafe {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info);
            let bar = (info.rcMonitor.bottom - info.rcWork.bottom).max(48);
            let seed = std::time::UNIX_EPOCH.elapsed().map_or(7, |d| d.as_nanos() as u64);
            let art = Art::new(width, height, bar, seed);

            let (cw, ch) = (art.cw, art.ch);
            let (atlas_w, atlas_h) = (GLYPHS * cw, COLORS.len() as i32 * ch);
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &pixels(atlas_w, atlas_h), DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bitmap.is_null(), "no memory for the characters");
            let old_bitmap = SelectObject(dc, bitmap);
            let font = CreateFontW(
                -(cw as f32 / 0.586).round() as i32, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0,
                DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32,
                ANTIALIASED_QUALITY as u32, (FIXED_PITCH | FF_MODERN) as u32, w!("Cascadia Mono"),
            );
            let old_font = SelectObject(dc, font);
            let mut metrics: TEXTMETRICW = std::mem::zeroed();
            GetTextMetricsW(dc, &mut metrics);
            SetTextAlign(dc, TA_CENTER);
            SetBkColor(dc, colorref(COLORS[0]));
            for (row, &color) in (0..).zip(&COLORS) {
                SetTextColor(dc, colorref(color));
                for i in 0..GLYPHS {
                    let (left, top) = (i * cw, row * ch);
                    let rect = RECT { left, top, right: left + cw, bottom: top + ch };
                    let char = 32 + i as u16;
                    ExtTextOutW(dc, left + cw / 2, top + (ch - metrics.tmHeight) / 2,
                        ETO_OPAQUE | ETO_CLIPPED, &rect, &char, 1, null());
                }
            }
            SelectObject(dc, old_font);
            DeleteObject(font);
            GdiFlush();
            let atlas = std::slice::from_raw_parts(bits.cast::<u32>(), (atlas_w * atlas_h) as usize).to_vec();
            SelectObject(dc, old_bitmap);
            DeleteObject(bitmap);
            DeleteDC(dc);
            Self {
                shown: vec![u16::MAX; art.cells.len()],
                band: vec![0; art.cols * cw as usize * BAND * ch as usize],
                art,
                atlas,
                last: Instant::now(),
            }
        }
    }

    fn step(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.25); // no jump after a pause
        self.last = Instant::now();
        #[cfg(feature = "limbus")]
        {
            // SAFETY: a plain struct for which zeroes are valid, filled by Windows.
            let time = unsafe {
                let mut time = std::mem::zeroed();
                windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut time);
                time
            };
            self.art.now = f64::from(time.wHour) * 3600. + f64::from(time.wMinute) * 60. + f64::from(time.wSecond);
        }
        self.art.step(dt);
    }

    /// # Safety
    /// `dc` must be a live device context.
    unsafe fn draw(&mut self, dc: HDC) {
        let (cw, ch, cols) = (self.art.cw as usize, self.art.ch as usize, self.art.cols);
        let (stride, atlas_w) = (cols * cw, GLYPHS as usize * cw);
        let bands = self.art.cells.chunks(BAND * cols).zip(self.shown.chunks_mut(BAND * cols));
        for (i, (cells, shown)) in bands.enumerate() {
            // The columns with a change. Those close to each other are sent together, as each call costs too.
            let changed: Vec<usize> =
                (0..cols).filter(|&x| (x..cells.len()).step_by(cols).any(|k| cells[k] != shown[k])).collect();
            shown.copy_from_slice(cells);
            let h = cells.len() / cols * ch; // the last band can be shorter
            let info = pixels(stride as i32, h as i32);
            for run in changed.chunk_by(|a, b| b - a < GAP) {
                let (from, to) = (run[0], run[run.len() - 1]);
                for (row, line) in cells.chunks(cols).enumerate() {
                    for (x, &cell) in (from..).zip(&line[from..=to]) {
                        let glyph = (cell >> 7) as usize * ch * atlas_w + ((cell & 127) as usize - 32) * cw;
                        for y in 0..ch {
                            let (a, b) = (glyph + y * atlas_w, (row * ch + y) * stride + x * cw);
                            self.band[b..b + cw].copy_from_slice(&self.atlas[a..a + cw]);
                        }
                    }
                }
                let (x, y, w) = ((from * cw) as i32, (i * BAND * ch) as i32, ((to + 1 - from) * cw) as u32);
                unsafe {
                    SetDIBitsToDevice(dc, x, y, w, h as u32, x, 0, 0, h as u32,
                        self.band.as_ptr().cast(), &info, DIB_RGB_COLORS);
                }
            }
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: called by Windows with a live window of this thread.
    unsafe {
        match msg {
            WM_SIZE => {
                let (width, height) = ((lp & 0xffff) as i32, (lp >> 16 & 0xffff) as i32);
                if width > 0 && height > 0 {
                    // Its own layer: drawn into the layer of frame-rust's window, it stayed invisible
                    // on the main display of Windows 11.
                    let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as isize);
                    SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
                    let mut app = App::new(hwnd, width, height);
                    app.step();
                    APP.set(Some(app));
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            WM_TIMER => {
                // frame-rust hosts the window as a child. Alone, the program has nothing to show.
                if GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_CHILD == 0 {
                    if wp == NO_HOST {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                }
                if wp == LOOK {
                    // frame-rust writes 2 here to pause and 1 to go on.
                    let paused = GetPropW(hwnd, w!("FrameRust.PauseState.v1")) as usize == 2;
                    let pace = if paused { None } else { pace::current(hwnd) };
                    if PACE.replace(pace) != pace {
                        match pace {
                            Some(ms) => SetTimer(hwnd, FRAME, ms, None),
                            None => KillTimer(hwnd, FRAME) as usize,
                        };
                    }
                } else if wp == FRAME {
                    APP.with_borrow_mut(|app| {
                        if let Some(app) = app {
                            app.step();
                            let dc = GetDC(hwnd);
                            app.draw(dc);
                            ReleaseDC(hwnd, dc);
                        }
                    });
                }
            }
            WM_PAINT => {
                let mut paint: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(hwnd, &mut paint);
                APP.with_borrow_mut(|app| {
                    if let Some(app) = app {
                        app.shown.fill(u16::MAX);
                        app.draw(dc);
                    }
                });
                EndPaint(hwnd, &paint);
            }
            WM_ERASEBKGND => return 1,
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        0
    }
}

fn main() {
    // SAFETY: plain window setup and message loop on one thread; all pointers outlive the calls.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: w!("ClaudeAscii"),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
        // Small and off the screen until frame-rust takes it, so that nothing flashes.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.lpszClassName, w!("Claude ASCII"),
            WS_POPUP, -30000, -30000, 100, 100, null_mut(), null_mut(), instance, null(),
        );
        if hwnd.is_null() {
            return;
        }
        SetPropW(hwnd, w!("FrameRust.CooperativePause.v1"), 1 as _);
        SetTimer(hwnd, LOOK, 500, None);
        SetTimer(hwnd, NO_HOST, 20_000, None);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}
