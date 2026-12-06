// HWND is an opaque handle that Windows validates; it is never dereferenced here.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow,
};
use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
use windows_sys::core::BOOL;

use crate::layout::Rect;
use crate::manager::Monitor;

pub fn rect(r: RECT) -> Rect {
    Rect {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    }
}

/// Primary first, then left to right, then top to bottom: config numbers follow this order.
pub fn list() -> Vec<Monitor> {
    unsafe extern "system" fn each(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let out = unsafe { &mut *(data as *mut Vec<(bool, Monitor)>) };
        let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if unsafe { GetMonitorInfoW(h, &mut info) } != 0 {
            let primary = info.dwFlags & MONITORINFOF_PRIMARY != 0;
            out.push((
                primary,
                Monitor {
                    handle: h as isize,
                    work: rect(info.rcWork),
                },
            ));
        }
        1
    }
    let mut found: Vec<(bool, Monitor)> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(each),
            &mut found as *mut _ as LPARAM,
        )
    };
    found.sort_by_key(|(primary, m)| (!primary, m.work.x, m.work.y));
    found.into_iter().map(|(_, m)| m).collect()
}

pub fn index_of_window(hwnd: windows_sys::Win32::Foundation::HWND, monitors: &[Monitor]) -> usize {
    let h = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) } as isize;
    monitors.iter().position(|m| m.handle == h).unwrap_or(0)
}
