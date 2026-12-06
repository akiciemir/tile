// HWND is an opaque handle that Windows validates; it is never dereferenced here.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, GetLastError, HWND, LPARAM, RECT,
};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GWL_STYLE, GetClassNameW, GetWindow, GetWindowLongPtrW,
    GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed,
    SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOZORDER, SetForegroundWindow,
    SetWindowPos, WS_CAPTION, WS_CHILD, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_THICKFRAME,
};
use windows_sys::core::BOOL;

use super::monitors::{index_of_window, rect};
use crate::layout::{Rect, WindowId};
use crate::manager::{Monitor, Snapshot};
use crate::rules::WindowInfo;

// Unassigned virtual key; tapping it keeps Start closed when Win is released and
// counts as input, which lets SetForegroundWindow through the foreground lock.
pub const MASK_KEY: u16 = 0xE8;

const SHELL_CLASSES: [&str; 8] = [
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Progman",
    "WorkerW",
    "Windows.UI.Core.CoreWindow",
    "ApplicationManager_ImmersiveShellWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
];

pub fn hwnd(id: WindowId) -> HWND {
    id as usize as HWND
}

pub fn id(h: HWND) -> WindowId {
    h as usize as WindowId
}

fn read(h: HWND, f: unsafe extern "system" fn(HWND, *mut u16, i32) -> i32) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { f(h, buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn pid(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, &mut pid) };
    pid
}

fn exe_name(pid: u32) -> String {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(process) };
    if ok == 0 {
        return String::new();
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn cloaked(h: HWND) -> bool {
    let mut v: u32 = 0;
    let hr = unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut v as *mut u32 as _, 4) };
    hr == 0 && v != 0
}

fn window_rect(h: HWND) -> Option<RECT> {
    let mut r: RECT = unsafe { std::mem::zeroed() };
    (unsafe { GetWindowRect(h, &mut r) } != 0).then_some(r)
}

/// The visible frame, without the invisible resize borders.
fn frame(h: HWND) -> Option<RECT> {
    let mut r: RECT = unsafe { std::mem::zeroed() };
    let hr = unsafe {
        DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut r as *mut RECT as _,
            size_of::<RECT>() as u32,
        )
    };
    if hr == 0 { Some(r) } else { window_rect(h) }
}

pub fn snapshot(h: HWND, monitors: &[Monitor]) -> Option<Snapshot> {
    if h.is_null() || unsafe { IsWindowVisible(h) } == 0 || unsafe { IsIconic(h) } != 0 {
        return None;
    }
    let style = unsafe { GetWindowLongPtrW(h, GWL_STYLE) } as u32;
    let ex = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
    if style & WS_CAPTION != WS_CAPTION
        || style & WS_CHILD != 0
        || ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0
    {
        return None;
    }
    if cloaked(h) {
        return None;
    }
    let title = read(h, GetWindowTextW);
    let class = read(h, GetClassNameW);
    if title.is_empty() || SHELL_CLASSES.contains(&class.as_str()) {
        return None;
    }
    let pid = pid(h);
    if pid == unsafe { GetCurrentProcessId() } {
        return None;
    }
    let owner = unsafe { GetWindow(h, GW_OWNER) };
    Some(Snapshot {
        id: id(h),
        info: WindowInfo {
            exe: exe_name(pid),
            class,
            title,
        },
        rect: rect(frame(h)?),
        monitor: index_of_window(h, monitors),
        can_tile: style & WS_THICKFRAME != 0 && owner.is_null() && ex & WS_EX_TOPMOST == 0,
        maximized: unsafe { IsZoomed(h) } != 0,
    })
}

pub fn frame_rect(h: HWND) -> Option<Rect> {
    frame(h).map(rect)
}

pub fn is_maximized(h: HWND) -> bool {
    unsafe { IsZoomed(h) != 0 }
}

pub fn enumerate(monitors: &[Monitor]) -> Vec<Snapshot> {
    unsafe extern "system" fn each(h: HWND, data: LPARAM) -> BOOL {
        unsafe { &mut *(data as *mut Vec<HWND>) }.push(h);
        1
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { EnumWindows(Some(each), &mut all as *mut _ as LPARAM) };
    all.into_iter()
        .filter_map(|h| snapshot(h, monitors))
        .collect()
}

/// Moves the window so its visible frame lands on `visible`. False only when Windows
/// denies access, which means the window runs elevated.
pub fn place(h: HWND, visible: Rect) -> bool {
    let (Some(wr), Some(fr)) = (window_rect(h), frame(h)) else {
        return true;
    };
    let (l, t) = (fr.left - wr.left, fr.top - wr.top);
    let (r, b) = (wr.right - fr.right, wr.bottom - fr.bottom);
    let target = (
        visible.x - l,
        visible.y - t,
        visible.w + l + r,
        visible.h + t + b,
    );
    if target == (wr.left, wr.top, wr.right - wr.left, wr.bottom - wr.top) {
        return true;
    }
    let flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS;
    let ok = unsafe { SetWindowPos(h, null_mut(), target.0, target.1, target.2, target.3, flags) };
    ok != 0 || unsafe { GetLastError() } != ERROR_ACCESS_DENIED
}

pub fn send_mask_key() {
    let input = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: MASK_KEY,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [input(0), input(KEYEVENTF_KEYUP)];
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
}

pub fn focus(h: HWND) {
    send_mask_key();
    unsafe { SetForegroundWindow(h) };
}
