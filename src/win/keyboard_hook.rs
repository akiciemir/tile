use crate::keys::{Action, Chord};

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use super::queue::{Raw, push};
use super::windows::{MASK_KEY, send_mask_key};
use crate::keys::{ALT, CTRL, SHIFT, WIN};

static MAP: Mutex<Vec<(Chord, Action)>> = Mutex::new(Vec::new());
static PAUSED: AtomicBool = AtomicBool::new(false);
static HELD: AtomicU16 = AtomicU16::new(0);

pub fn lookup(map: &[(Chord, Action)], chord: Chord, paused: bool) -> Option<Action> {
    map.iter()
        .find(|(c, _)| *c == chord)
        .map(|(_, a)| *a)
        .filter(|a| !paused || *a == Action::Pause)
}

pub fn set_map(map: Vec<(Chord, Action)>) {
    *MAP.lock().unwrap_or_else(|e| e.into_inner()) = map;
}

pub fn set_paused(paused: bool) {
    PAUSED.store(paused, Ordering::Relaxed);
}

pub struct KeyboardHook(HHOOK);

impl KeyboardHook {
    pub fn install() -> std::io::Result<KeyboardHook> {
        let module = unsafe { GetModuleHandleW(std::ptr::null()) };
        let h = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), module, 0) };
        if h.is_null() {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(KeyboardHook(h))
        }
    }
}

impl Drop for KeyboardHook {
    fn drop(&mut self) {
        unsafe { UnhookWindowsHookEx(self.0) };
    }
}

fn down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(i32::from(vk)) < 0 }
}

fn held_mods() -> u8 {
    let mut m = 0;
    for (vk, bit) in [(VK_CONTROL, CTRL), (VK_MENU, ALT), (VK_SHIFT, SHIFT)] {
        if down(vk) {
            m |= bit;
        }
    }
    if down(VK_LWIN) || down(VK_RWIN) {
        m |= WIN;
    }
    m
}

// Runs on every key press system-wide: only matching and queueing happen here, since
// Windows silently drops a low-level hook that answers too slowly.
unsafe extern "system" fn callback(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let vk = kb.vkCode as u16;
        let msg = wparam as u32;
        // Our own mask key passes through; other injected keys (AutoHotkey, PowerToys remaps) count.
        let ours = vk == MASK_KEY;
        if !ours && (msg == WM_KEYUP || msg == WM_SYSKEYUP) && HELD.load(Ordering::Relaxed) == vk {
            HELD.store(0, Ordering::Relaxed);
            return 1;
        }
        if !ours && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) {
            let mods = held_mods();
            let action = {
                let map = MAP.lock().unwrap_or_else(|e| e.into_inner());
                lookup(&map, Chord { mods, vk }, PAUSED.load(Ordering::Relaxed))
            };
            if let Some(action) = action {
                let repeat = HELD.swap(vk, Ordering::Relaxed) == vk;
                if !repeat && mods & (WIN | ALT) != 0 {
                    send_mask_key();
                }
                // Holding a resize key keeps resizing; other actions fire once per press.
                if !repeat || matches!(action, Action::Resize(_)) {
                    push(Raw::Key(action));
                }
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{ALT, WIN};
    use crate::layout::Dir;

    #[test]
    fn lookup_respects_pause() {
        let left = Chord {
            mods: WIN,
            vk: 0x25,
        };
        let esc = Chord {
            mods: WIN | ALT,
            vk: 0x1B,
        };
        let map = vec![(left, Action::Focus(Dir::Left)), (esc, Action::Pause)];
        assert_eq!(lookup(&map, left, false), Some(Action::Focus(Dir::Left)));
        assert_eq!(lookup(&map, left, true), None);
        assert_eq!(lookup(&map, esc, true), Some(Action::Pause));
        assert_eq!(
            lookup(
                &map,
                Chord {
                    mods: ALT,
                    vk: 0x25
                },
                false
            ),
            None
        );
    }
}
