pub mod dwindle;
pub mod geom;
pub mod master;
pub mod zones;

pub use dwindle::Dwindle;
pub use geom::{Dir, Rect, WindowId};
pub use master::Master;

use crate::config::{AutoCfg, LayoutKind};

#[derive(Clone, Debug, PartialEq)]
pub enum Layout {
    Dwindle(Dwindle),
    Master(Master),
}

impl Layout {
    pub fn new(kind: LayoutKind, cfg: &AutoCfg) -> Layout {
        match kind {
            LayoutKind::Dwindle => Layout::Dwindle(Dwindle::new()),
            LayoutKind::Master => Layout::Master(Master::new(cfg.master_ratio, cfg.master_count)),
        }
    }

    /// Same windows in the same order under another layout kind.
    pub fn rebuild(
        kind: LayoutKind,
        cfg: &AutoCfg,
        ids: &[WindowId],
        area: Rect,
        gap: i32,
    ) -> Layout {
        let mut l = Layout::new(kind, cfg);
        let mut prev = None;
        for &id in ids {
            match &mut l {
                Layout::Dwindle(d) => d.insert(id, prev, area, gap, cfg.split_ratio),
                Layout::Master(m) => m.push(id),
            }
            prev = Some(id);
        }
        l
    }

    pub fn kind(&self) -> LayoutKind {
        match self {
            Layout::Dwindle(_) => LayoutKind::Dwindle,
            Layout::Master(_) => LayoutKind::Master,
        }
    }

    pub fn insert(
        &mut self,
        id: WindowId,
        near: Option<WindowId>,
        area: Rect,
        gap: i32,
        cfg: &AutoCfg,
    ) {
        match self {
            Layout::Dwindle(d) => d.insert(id, near, area, gap, cfg.split_ratio),
            Layout::Master(m) => m.insert(id),
        }
    }

    pub fn remove(&mut self, id: WindowId) -> bool {
        match self {
            Layout::Dwindle(d) => d.remove(id),
            Layout::Master(m) => m.remove(id),
        }
    }

    pub fn swap(&mut self, a: WindowId, b: WindowId) {
        match self {
            Layout::Dwindle(d) => d.swap(a, b),
            Layout::Master(m) => m.swap(a, b),
        }
    }

    pub fn resize(&mut self, id: WindowId, dir: Dir, step: f32) -> bool {
        match self {
            Layout::Dwindle(d) => d.resize(id, dir, step),
            Layout::Master(m) => m.resize(id, dir, step),
        }
    }

    pub fn layout(&self, area: Rect, gap: i32) -> Vec<(WindowId, Rect)> {
        match self {
            Layout::Dwindle(d) => d.layout(area, gap),
            Layout::Master(m) => m.layout(area, gap),
        }
    }

    pub fn ids(&self) -> Vec<WindowId> {
        match self {
            Layout::Dwindle(d) => d.ids(),
            Layout::Master(m) => m.ids(),
        }
    }

    pub fn contains(&self, id: WindowId) -> bool {
        self.ids().contains(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.ids().is_empty()
    }
}
