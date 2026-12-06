use std::cell::RefCell;
use std::collections::HashSet;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, IsZoomed,
    OBJID_WINDOW, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

use super::queue::{Raw, push};

thread_local! {
    static ZOOMED: RefCell<HashSet<isize>> = RefCell::new(HashSet::new());
}

pub struct WinEvents(Vec<HWINEVENTHOOK>);

impl WinEvents {
    pub fn install() -> WinEvents {
        let ranges = [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ];
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let hooks = ranges
            .iter()
            .map(|&(lo, hi)| unsafe {
                SetWinEventHook(lo, hi, std::ptr::null_mut(), Some(callback), 0, 0, flags)
            })
            .filter(|h| !h.is_null())
            .collect();
        WinEvents(hooks)
    }
}

impl Drop for WinEvents {
    fn drop(&mut self) {
        for h in &self.0 {
            unsafe { UnhookWinEvent(*h) };
        }
    }
}

unsafe extern "system" fn callback(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _: u32,
    _: u32,
) {
    if id_object != OBJID_WINDOW || id_child != 0 || hwnd.is_null() {
        return;
    }
    let key = hwnd as isize;
    if event == EVENT_OBJECT_LOCATIONCHANGE {
        // Location changes flood in while anything moves; only maximize flips matter.
        let zoomed = unsafe { IsZoomed(hwnd) } != 0;
        let changed = ZOOMED.with_borrow_mut(|set| {
            if zoomed {
                set.insert(key)
            } else {
                set.remove(&key)
            }
        });
        if !changed {
            return;
        }
    }
    if event == EVENT_OBJECT_DESTROY {
        ZOOMED.with_borrow_mut(|set| set.remove(&key));
    }
    push(Raw::WinEvent(event, key));
}
