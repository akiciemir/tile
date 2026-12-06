use std::collections::HashMap;

use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DwmSetWindowAttribute,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetLayeredWindowAttributes, GetWindowLongPtrW, IsHungAppWindow, LWA_ALPHA,
    SetLayeredWindowAttributes, SetWindowLongPtrW, WS_EX_LAYERED,
};

use super::windows::hwnd;
use crate::config::{Color, Corners};
use crate::layout::WindowId;
use crate::manager::Cmd;

#[derive(Default)]
struct Touched {
    border: bool,
    corners: bool,
    alpha: bool,
    added_layered: bool,
}

/// Applies border, corner and opacity commands and remembers what it changed,
/// so every change can be undone on pause, exit or crash.
#[derive(Default)]
pub struct Styler {
    touched: HashMap<WindowId, Touched>,
}

fn set_dwm(id: WindowId, attr: i32, value: u32) {
    // Windows 10 has no border color or corner attributes; the call just fails there.
    unsafe { DwmSetWindowAttribute(hwnd(id), attr as u32, &value as *const u32 as _, 4) };
}

impl Styler {
    pub fn apply(&mut self, cmd: &Cmd) {
        match *cmd {
            Cmd::Border { id, color } => {
                let value = match color {
                    Color::Default => DWMWA_COLOR_DEFAULT,
                    Color::None => DWMWA_COLOR_NONE,
                    Color::Rgb(r, g, b) => u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16,
                };
                let t = self.touched.entry(id).or_default();
                if value == DWMWA_COLOR_DEFAULT && !t.border {
                    return;
                }
                t.border = value != DWMWA_COLOR_DEFAULT;
                set_dwm(id, DWMWA_BORDER_COLOR, value);
            }
            Cmd::Corners { id, corners } => {
                let value = match corners {
                    Corners::Default => 0,
                    Corners::Square => 1,
                    Corners::Round => 2,
                    Corners::Small => 3,
                };
                let t = self.touched.entry(id).or_default();
                if value == 0 && !t.corners {
                    return;
                }
                t.corners = value != 0;
                set_dwm(id, DWMWA_WINDOW_CORNER_PREFERENCE, value);
            }
            Cmd::Opacity { id, alpha } => self.opacity(id, alpha),
            _ => {}
        }
    }

    fn opacity(&mut self, id: WindowId, alpha: u8) {
        let t = self.touched.entry(id).or_default();
        if alpha == 255 && !t.alpha {
            return;
        }
        let h = hwnd(id);
        // Changing the style sends messages to the window and would block on a hung one.
        if unsafe { IsHungAppWindow(h) } != 0 {
            return;
        }
        let ex = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) };
        if ex & WS_EX_LAYERED as isize == 0 {
            if alpha == 255 {
                return;
            }
            unsafe { SetWindowLongPtrW(h, GWL_EXSTYLE, ex | WS_EX_LAYERED as isize) };
            t.added_layered = true;
        } else if !t.added_layered {
            // Windows drawn with UpdateLayeredWindow have no attributes and break if given one.
            let (mut key, mut a, mut flags) = (0, 0, 0);
            if unsafe { GetLayeredWindowAttributes(h, &mut key, &mut a, &mut flags) } == 0 {
                return;
            }
        }
        unsafe { SetLayeredWindowAttributes(h, 0, alpha, LWA_ALPHA) };
        t.alpha = alpha != 255;
        if alpha == 255 && t.added_layered {
            let ex = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) };
            unsafe { SetWindowLongPtrW(h, GWL_EXSTYLE, ex & !(WS_EX_LAYERED as isize)) };
            t.added_layered = false;
        }
    }

    pub fn reset(&mut self, id: WindowId) {
        let Some(t) = self.touched.get(&id) else {
            return;
        };
        let (border, corners) = (t.border, t.corners);
        if border {
            set_dwm(id, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT);
        }
        if corners {
            set_dwm(id, DWMWA_WINDOW_CORNER_PREFERENCE, 0);
        }
        self.opacity(id, 255);
        self.touched.remove(&id);
    }

    pub fn reset_all(&mut self) {
        let ids: Vec<WindowId> = self.touched.keys().copied().collect();
        for id in ids {
            self.reset(id);
        }
    }

    /// The window is gone; nothing to undo.
    pub fn forget(&mut self, id: WindowId) {
        self.touched.remove(&id);
    }
}
