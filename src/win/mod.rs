pub mod events;
pub mod keyboard_hook;
pub mod monitors;
pub mod queue;
pub mod style;
pub mod windows;

use crate::manager::{Cmd, Event};
use style::Styler;
use windows::hwnd;

/// Runs manager commands; placements Windows refused come back as events.
pub fn execute(cmds: Vec<Cmd>, styler: &mut Styler) -> Vec<Event> {
    let mut failed = Vec::new();
    for cmd in &cmds {
        match cmd {
            Cmd::Place { id, rect } => {
                if !windows::place(hwnd(*id), *rect) {
                    failed.push(Event::PlaceFailed(*id));
                }
            }
            Cmd::Focus(id) => windows::focus(hwnd(*id)),
            Cmd::Reset(id) => styler.reset(*id),
            Cmd::Border { .. } | Cmd::Corners { .. } | Cmd::Opacity { .. } => styler.apply(cmd),
        }
    }
    failed
}
