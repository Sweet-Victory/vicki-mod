//! The mod's menu: F5 (or RB + D-pad Right on an Xbox pad) opens and closes it. It is a small
//! window of its own laid over the game window (topmost, never focused, mouse passes through),
//! drawn with plain Windows drawing, so it is the same on every runtime and never touches the
//! game's picture. Up/Down choose a row, Left/Right (or Enter / A) change it; every change
//! applies at once and is written to vicky-swap.ini.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateFontW, CreateSolidBrush, DeleteObject, EndPaint, FillRect,
    InvalidateRect, PAINTSTRUCT, SelectObject, SetBkMode, SetTextColor, TextOutW, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_DOWN, VK_F5, VK_LEFT, VK_RETURN, VK_RIGHT, VK_UP,
};
use windows_sys::Win32::UI::Input::XboxController::{
    XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_DPAD_DOWN, XINPUT_GAMEPAD_DPAD_LEFT, XINPUT_GAMEPAD_DPAD_RIGHT,
    XINPUT_GAMEPAD_DPAD_UP, XINPUT_GAMEPAD_RIGHT_SHOULDER, XINPUT_STATE, XInputGetState,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumWindows, GetClientRect,
    GetForegroundWindow, GetWindowThreadProcessId, HWND_TOPMOST, IsWindowVisible, LWA_ALPHA, MSG,
    PM_REMOVE, PeekMessageW, RegisterClassW, SW_HIDE, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    SetLayeredWindowAttributes, SetWindowPos, ShowWindow, TranslateMessage, WM_PAINT, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::settings::{self, Wardrobe};

static OPEN: AtomicBool = AtomicBool::new(false);
static ROW: AtomicUsize = AtomicUsize::new(0);
static OVERLAY: AtomicUsize = AtomicUsize::new(0);

pub fn is_open() -> bool {
    OPEN.load(Relaxed)
}

const ROWS: usize = 3;
const WIDTH: i32 = 460;
const ROW_H: i32 = 34;
const TOP: i32 = 58;
const HEIGHT: i32 = TOP + ROWS as i32 * ROW_H + 64;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn look_name(n: usize) -> String {
    match n {
        0 => "0  (her own outfit)".into(),

        n => n.to_string(),
    }
}

fn row_text(row: usize) -> (&'static str, String) {
    match row {
        0 => ("Vicky mod", if settings::restore() { "OFF  (Lucia)".into() } else { "ON  (Vicky)".into() }),
        1 => ("Look", look_name(settings::look())),
        _ => ("Wardrobe", match settings::wardrobe() { Wardrobe::Off => "OFF".into(), Wardrobe::Auto => "AUTO".into(), Wardrobe::On => "ON".into() }),
    }
}

/// Left (-1) or right (+1) on a row.
fn change(row: usize, step: i32) {
    match row {
        0 => {
            settings::set_restore(!settings::restore());
            crate::log(&format!("menu: Vicky mod {}", if settings::restore() { "OFF" } else { "ON" }));
        }
        1 => {
            let n = (settings::look() as i32 + step).rem_euclid(15) as usize;
            settings::set_look(n);
            crate::log(&format!("menu: look {n}"));
        }
        _ => {
            let order = [Wardrobe::Off, Wardrobe::Auto, Wardrobe::On];
            let i = order.iter().position(|w| *w == settings::wardrobe()).unwrap_or(0) as i32;
            let w = order[(i + step).rem_euclid(3) as usize];
            settings::set_wardrobe(w);
            crate::log(&format!("menu: wardrobe {w:?}"));
        }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let dc = unsafe { BeginPaint(hwnd, &mut ps) };
    let fill = |r: RECT, c: u32| unsafe {
        let b = CreateSolidBrush(c);
        FillRect(dc, &r, b);
        DeleteObject(b);
    };
    fill(RECT { left: 0, top: 0, right: WIDTH, bottom: HEIGHT }, rgb(14, 14, 18));
    fill(RECT { left: 0, top: 0, right: WIDTH, bottom: 46 }, rgb(176, 38, 98));
    let face = wide("Segoe UI\0");
    let big = unsafe { CreateFontW(26, 0, 0, 0, 700, 0, 0, 0, 0, 0, 0, 5, 0, face.as_ptr()) };
    let normal = unsafe { CreateFontW(21, 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 5, 0, face.as_ptr()) };
    let small = unsafe { CreateFontW(16, 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 5, 0, face.as_ptr()) };
    unsafe { SetBkMode(dc, TRANSPARENT as i32) };
    let text = |x: i32, y: i32, s: &str, color: u32, font| unsafe {
        SelectObject(dc, font);
        SetTextColor(dc, color);
        let w = wide(s);
        TextOutW(dc, x, y, w.as_ptr(), w.len() as i32);
    };
    text(16, 9, "VICKY MOD", rgb(255, 255, 255), big);
    text(WIDTH - 150, 15, "F5 to close", rgb(255, 220, 235), small);
    let selected = ROW.load(Relaxed);
    for row in 0..ROWS {
        let y = TOP + row as i32 * ROW_H;
        if row == selected {
            fill(RECT { left: 8, top: y - 3, right: WIDTH - 8, bottom: y + ROW_H - 5 }, rgb(58, 46, 66));
        }
        let (name, value) = row_text(row);
        let c = if row == selected { rgb(255, 255, 255) } else { rgb(190, 190, 200) };
        text(20, y, name, c, normal);
        text(190, y, &format!("<  {value}  >"), c, normal);
    }
    text(16, HEIGHT - 52, "Up/Down: choose   Left/Right or Enter: change", rgb(150, 150, 160), small);
    text(16, HEIGHT - 30, "Xbox pad: D-pad and A;  RB + D-pad Right opens/closes", rgb(150, 150, 160), small);
    unsafe {
        DeleteObject(big);
        DeleteObject(normal);
        DeleteObject(small);
        EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_PAINT {
        unsafe { paint(hwnd) };
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// The game's window: the largest visible top-level window of this process that is not ours.
fn game_window() -> HWND {
    struct Find {
        pid: u32,
        ours: usize,
        best: HWND,
        area: i64,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> i32 {
        let f = unsafe { &mut *(lparam as *mut Find) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if pid == f.pid && hwnd as usize != f.ours && unsafe { IsWindowVisible(hwnd) } != 0 {
            let mut r: RECT = unsafe { std::mem::zeroed() };
            unsafe { GetClientRect(hwnd, &mut r) };
            let area = i64::from(r.right - r.left) * i64::from(r.bottom - r.top);
            if area > f.area {
                f.area = area;
                f.best = hwnd;
            }
        }
        1
    }
    let mut f = Find { pid: unsafe { GetCurrentProcessId() }, ours: OVERLAY.load(Relaxed), best: std::ptr::null_mut(), area: 0 };
    unsafe { EnumWindows(Some(each), &mut f as *mut Find as LPARAM) };
    f.best
}

fn foreground_is_ours() -> bool {
    let w = unsafe { GetForegroundWindow() };
    if w.is_null() {
        return false;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(w, &mut pid) };
    pid == unsafe { GetCurrentProcessId() }
}

/// The menu's thread: makes the window, then every 16 ms reads the keys and the pad.
pub fn run() {
    let class = wide("VickySwapMenu\0");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: unsafe { GetModuleHandleW(std::ptr::null()) },
        lpszClassName: class.as_ptr(),
        ..unsafe { std::mem::zeroed() }
    };
    unsafe { RegisterClassW(&wc) };
    let title = wide("Vicky mod\0");
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            WIDTH,
            HEIGHT,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            wc.hInstance,
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        crate::log("menu: its window could not be made");
        return;
    }
    OVERLAY.store(hwnd as usize, Relaxed);
    unsafe { SetLayeredWindowAttributes(hwnd, 0, 235, LWA_ALPHA) };
    crate::log("menu ready: F5 (or RB + D-pad Right on an Xbox pad) opens it");

    let mut keys_before = [false; 6];
    let mut pad_before: u16 = 0;
    let mut shown = false;
    loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let front = foreground_is_ours();
        // The keyboard: edges of F5, the arrows and Enter (our own reads, not the hidden ones).
        let vks = [VK_F5, VK_UP, VK_DOWN, VK_LEFT, VK_RIGHT, VK_RETURN];
        let mut pressed = [false; 6];
        for (i, vk) in vks.iter().enumerate() {
            let down = unsafe { GetAsyncKeyState(i32::from(*vk)) } as u16 & 0x8000 != 0;
            pressed[i] = front && down && !keys_before[i];
            keys_before[i] = down;
        }
        // The first Xbox pad that answers.
        let mut pad: u16 = 0;
        for user in 0..4 {
            let mut st: XINPUT_STATE = unsafe { std::mem::zeroed() };
            if unsafe { XInputGetState(user, &mut st) } == 0 {
                pad = st.Gamepad.wButtons;
                break;
            }
        }
        let pad_new = pad & !pad_before;
        pad_before = pad;
        let pad_on = |b: u16| front && pad_new & b != 0;
        let toggle = pressed[0] || (front && pad & XINPUT_GAMEPAD_RIGHT_SHOULDER != 0 && pad_new & XINPUT_GAMEPAD_DPAD_RIGHT != 0);
        let mut dirty = false;
        if toggle {
            let open = !OPEN.load(Relaxed);
            OPEN.store(open, Relaxed);
            dirty = true;
        } else if OPEN.load(Relaxed) {
            let row = ROW.load(Relaxed);
            if pressed[1] || pad_on(XINPUT_GAMEPAD_DPAD_UP) {
                ROW.store((row + ROWS - 1) % ROWS, Relaxed);
                dirty = true;
            }
            if pressed[2] || pad_on(XINPUT_GAMEPAD_DPAD_DOWN) {
                ROW.store((row + 1) % ROWS, Relaxed);
                dirty = true;
            }
            if pressed[3] || pad_on(XINPUT_GAMEPAD_DPAD_LEFT) {
                change(row, -1);
                dirty = true;
            }
            if pressed[4] || pressed[5] || pad_on(XINPUT_GAMEPAD_DPAD_RIGHT) || pad_on(XINPUT_GAMEPAD_A) {
                change(row, 1);
                dirty = true;
            }
        }
        // Shown while open and the game is in front; placed over the game window's top left.
        let want = OPEN.load(Relaxed) && front;
        if want {
            let game = game_window();
            let mut p = POINT { x: 40, y: 40 };
            if !game.is_null() {
                unsafe { ClientToScreen(game, &mut p) };
            }
            unsafe { SetWindowPos(hwnd, HWND_TOPMOST, p.x, p.y, WIDTH, HEIGHT, SWP_NOACTIVATE | SWP_SHOWWINDOW) };
            if dirty || !shown {
                unsafe { InvalidateRect(hwnd, std::ptr::null(), 1) };
            }
        } else if shown {
            unsafe { ShowWindow(hwnd, SW_HIDE) };
        }
        shown = want;
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
