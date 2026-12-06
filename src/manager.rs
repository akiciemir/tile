use std::collections::{BTreeMap, HashMap};

use crate::config::{Color, Config, Corners, Mode, RuleAction};
use crate::keys::Action;
use crate::layout::geom::neighbor;
use crate::layout::zones::{builtin_layouts, find_layout, zone_rects};
use crate::layout::{Dir, Layout, Rect, WindowId};
use crate::rules::{self, WindowInfo};

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub handle: isize,
    pub work: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub id: WindowId,
    pub info: WindowInfo,
    pub rect: Rect,
    pub monitor: usize,
    pub can_tile: bool,
    pub maximized: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Opened(Snapshot),
    Closed(WindowId),
    Minimized(WindowId),
    Restored(Snapshot),
    Focused(WindowId),
    UserMoved {
        id: WindowId,
        rect: Rect,
        cursor: (i32, i32),
    },
    Maximized(WindowId),
    Unmaximized(Snapshot),
    TitleChanged(Snapshot),
    Monitors(Vec<Monitor>),
    PlaceFailed(WindowId),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Place { id: WindowId, rect: Rect },
    Focus(WindowId),
    Border { id: WindowId, color: Color },
    Corners { id: WindowId, corners: Corners },
    Opacity { id: WindowId, alpha: u8 },
    Reset(WindowId),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Tiled(usize),
    Floating,
    Ignored,
    Free,
    Zoned(usize, usize),
    Maximized,
    Minimized,
}

#[derive(Clone, Debug)]
struct Win {
    snap: Snapshot,
    state: State,
    user_float: bool,
    denied: bool,
}

impl State {
    fn visible(self) -> bool {
        matches!(
            self,
            State::Tiled(_) | State::Floating | State::Free | State::Zoned(..)
        )
    }
}

/// Window manager state. It never calls Win32: events and actions go in, commands
/// for the Win32 layer come out.
pub struct Manager {
    config: Config,
    monitors: Vec<Monitor>,
    layouts: Vec<Layout>,
    wins: BTreeMap<WindowId, Win>,
    focused: Option<WindowId>,
    fullscreen: Option<WindowId>,
    fs_prev: Option<(WindowId, Rect)>,
    last_rect: HashMap<WindowId, Rect>,
    profile: usize,
}

fn profile_index(c: &Config) -> usize {
    c.manual
        .profiles
        .iter()
        .position(|p| p.name == c.manual.profile)
        .unwrap_or(0)
}

fn non_empty(monitors: Vec<Monitor>) -> Vec<Monitor> {
    if monitors.is_empty() {
        vec![Monitor {
            handle: 0,
            work: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            },
        }]
    } else {
        monitors
    }
}

impl Manager {
    pub fn new(config: Config, monitors: Vec<Monitor>) -> Self {
        let monitors = non_empty(monitors);
        let layouts = monitors
            .iter()
            .map(|_| Layout::new(config.auto.layout, &config.auto))
            .collect();
        let profile = profile_index(&config);
        Manager {
            config,
            monitors,
            layouts,
            wins: BTreeMap::new(),
            focused: None,
            fullscreen: None,
            fs_prev: None,
            last_rect: HashMap::new(),
            profile,
        }
    }

    /// Applies a reloaded config: mode switches, layout kind changes, new gaps, colors
    /// and opacity all take effect at once. Maximized and user-floated windows stay as they are.
    pub fn set_config(&mut self, c: Config) -> Vec<Cmd> {
        let old_mode = self.config.mode;
        let old_kind = self.config.auto.layout;
        self.config = c;
        self.profile = profile_index(&self.config);
        self.forget_rects();
        let kind = self.config.auto.layout;
        match (old_mode, self.config.mode) {
            (Mode::Auto, Mode::Manual) => {
                for l in &mut self.layouts {
                    *l = Layout::new(kind, &self.config.auto);
                }
                self.fullscreen = None;
                for w in self.wins.values_mut() {
                    if matches!(w.state, State::Tiled(_)) {
                        w.state = State::Free;
                    }
                }
                self.apply_apps();
            }
            (Mode::Manual, Mode::Auto) => {
                for l in &mut self.layouts {
                    *l = Layout::new(kind, &self.config.auto);
                }
                self.fs_prev = None;
                let ids: Vec<WindowId> = self
                    .wins
                    .iter()
                    .filter(|(_, w)| {
                        matches!(w.state, State::Free | State::Zoned(..))
                            && !w.user_float
                            && !w.denied
                    })
                    .map(|(id, _)| *id)
                    .collect();
                for id in ids {
                    let m = self.clamp_monitor(self.wins[&id].snap.monitor);
                    self.wins.get_mut(&id).expect("listed above").state = State::Tiled(m);
                    self.tile_into(id, m);
                }
            }
            (Mode::Auto, Mode::Auto) => {
                for m in 0..self.layouts.len() {
                    let ids = self.layouts[m].ids();
                    if old_kind != kind {
                        let area = self.area(m);
                        self.layouts[m] = Layout::rebuild(
                            kind,
                            &self.config.auto,
                            &ids,
                            area,
                            self.config.gaps.inner,
                        );
                    } else if let Layout::Master(master) = &mut self.layouts[m] {
                        master.ratio = self.config.auto.master_ratio;
                        master.count = self.config.auto.master_count;
                    }
                }
            }
            (Mode::Manual, Mode::Manual) => self.apply_apps(),
        }
        let mut cmds = self.relayout();
        let ids: Vec<WindowId> = self.wins.keys().copied().collect();
        for id in ids {
            if self.wins[&id].state != State::Ignored {
                cmds.push(Cmd::Corners {
                    id,
                    corners: self.config.border.corners,
                });
                cmds.extend(self.style(id));
            }
        }
        cmds
    }

    /// Sends every managed rect again; used shortly after a window opens, when its
    /// open animation may have skewed the first placement.
    pub fn resend(&mut self) -> Vec<Cmd> {
        self.forget_rects();
        self.relayout()
    }

    pub fn mode(&self) -> Mode {
        self.config.mode
    }

    pub fn startup(&mut self, windows: Vec<Snapshot>) -> Vec<Cmd> {
        let mut styles = Vec::new();
        for s in windows {
            styles.extend(self.open(s));
        }
        let mut cmds = self.relayout();
        cmds.extend(styles);
        cmds
    }

    pub fn shutdown(&mut self) -> Vec<Cmd> {
        self.wins
            .iter()
            .filter(|(_, w)| w.state != State::Ignored)
            .map(|(id, _)| Cmd::Reset(*id))
            .collect()
    }

    pub fn handle(&mut self, ev: Event) -> Vec<Cmd> {
        match ev {
            Event::Opened(s) => {
                let styles = self.open(s);
                let mut cmds = self.relayout();
                cmds.extend(styles);
                cmds
            }
            Event::TitleChanged(s) => {
                if let Some(w) = self.wins.get_mut(&s.id) {
                    w.snap.info = s.info;
                    return Vec::new();
                }
                self.handle(Event::Opened(s))
            }
            Event::Closed(id) => {
                if self.wins.remove(&id).is_none() {
                    return Vec::new();
                }
                self.detach(id);
                self.last_rect.remove(&id);
                if self.focused == Some(id) {
                    self.focused = None;
                }
                self.relayout()
            }
            Event::Minimized(id) => self.park(id, State::Minimized),
            Event::Maximized(id) => self.park(id, State::Maximized),
            Event::Restored(s) | Event::Unmaximized(s) => self.reenter(s),
            Event::Focused(id) => {
                let old = self.focused.replace(id);
                if old == Some(id) {
                    return Vec::new();
                }
                let mut cmds = old.map(|o| self.style(o)).unwrap_or_default();
                cmds.extend(self.style(id));
                cmds
            }
            Event::UserMoved { id, rect, cursor } => self.user_moved(id, rect, cursor),
            Event::PlaceFailed(id) => {
                let Some(w) = self.wins.get_mut(&id) else {
                    return Vec::new();
                };
                w.denied = true;
                if matches!(w.state, State::Tiled(_) | State::Zoned(..)) {
                    w.state = State::Floating;
                }
                self.detach(id);
                self.last_rect.remove(&id);
                self.relayout()
            }
            Event::Monitors(list) => self.set_monitors(list),
        }
    }

    pub fn action(&mut self, a: Action) -> Vec<Cmd> {
        match a {
            Action::Focus(d) => self.focus_dir(d),
            Action::Move(d) => match self.config.mode {
                Mode::Auto => self.move_auto(d),
                Mode::Manual => self.move_manual(d),
            },
            Action::Resize(d) => match self.current().and_then(|id| self.tiled_monitor(id)) {
                Some(_) => self.resize_auto(d),
                None => self.resize_px(d),
            },
            Action::ToggleFloat => self.toggle_float(),
            Action::Fullscreen => self.toggle_fullscreen(),
            Action::Zone(n) => self.zone(usize::from(n.max(1)) - 1),
            Action::ProfileNext => {
                if self.config.mode != Mode::Manual || self.config.manual.profiles.is_empty() {
                    return Vec::new();
                }
                self.profile = (self.profile + 1) % self.config.manual.profiles.len();
                self.apply_apps();
                self.relayout()
            }
            Action::Retile => {
                self.forget_rects();
                if self.config.mode == Mode::Manual {
                    self.apply_apps();
                }
                self.relayout()
            }
            Action::Pause | Action::Reload => Vec::new(),
        }
    }

    fn area(&self, m: usize) -> Rect {
        self.monitors[m].work.inset(self.config.gaps.outer)
    }

    fn clamp_monitor(&self, m: usize) -> usize {
        m.min(self.monitors.len() - 1)
    }

    fn monitor_at(&self, (x, y): (i32, i32)) -> Option<usize> {
        self.monitors.iter().position(|m| m.work.contains(x, y))
    }

    fn decide(&self, snap: &Snapshot) -> State {
        let rule = rules::find(&self.config.rules, &snap.info);
        let action = rule.and_then(|r| r.action);
        match action {
            Some(RuleAction::Ignore) => return State::Ignored,
            Some(RuleAction::Float) => return State::Floating,
            _ => {}
        }
        if snap.maximized {
            return State::Maximized;
        }
        if !snap.can_tile && action != Some(RuleAction::Tile) {
            return State::Floating;
        }
        let monitor = rule
            .and_then(|r| r.monitor)
            .map(|n| n - 1)
            .filter(|&m| m < self.monitors.len())
            .unwrap_or_else(|| self.clamp_monitor(snap.monitor));
        match self.config.mode {
            Mode::Auto => State::Tiled(monitor),
            Mode::Manual => self.app_zone(&snap.info.exe).unwrap_or(State::Free),
        }
    }

    fn app_zone(&self, exe: &str) -> Option<State> {
        let profile = self.config.manual.profiles.get(self.profile)?;
        let app = profile
            .apps
            .iter()
            .find(|a| a.exe.eq_ignore_ascii_case(exe))?;
        Some(State::Zoned(
            self.clamp_monitor(app.monitor - 1),
            app.zone - 1,
        ))
    }

    /// Profile app assignments win over where a window was put by hand.
    fn apply_apps(&mut self) {
        let targets: Vec<(WindowId, State)> = self
            .wins
            .iter()
            .filter(|(_, w)| matches!(w.state, State::Free | State::Zoned(..)) && !w.denied)
            .filter_map(|(id, w)| self.app_zone(&w.snap.info.exe).map(|s| (*id, s)))
            .collect();
        for (id, state) in targets {
            self.wins.get_mut(&id).expect("listed above").state = state;
        }
    }

    /// Drops the record of sent rects so the next relayout sends everything again;
    /// windows keep their last known position for direction lookups.
    fn forget_rects(&mut self) {
        for (id, rect) in self.last_rect.drain() {
            if let Some(w) = self.wins.get_mut(&id) {
                w.snap.rect = rect;
            }
        }
    }

    fn zone_rects_of(&self, m: usize) -> Vec<Rect> {
        let builtin = builtin_layouts();
        let name = self
            .config
            .manual
            .profiles
            .get(self.profile)
            .and_then(|p| p.monitors.get(&(m + 1).to_string()))
            .map(String::as_str)
            .unwrap_or("halves");
        let layout = find_layout(&self.config.manual.layouts, &builtin, name)
            .or_else(|| find_layout(&[], &builtin, "halves"))
            .expect("halves is built in");
        zone_rects(layout, self.monitors[m].work, &self.config.gaps)
    }

    fn zone_rect(&self, m: usize, z: usize) -> Rect {
        let rects = self.zone_rects_of(m);
        rects[z.min(rects.len() - 1)]
    }

    fn relayout_manual(&mut self) -> Vec<Cmd> {
        let zoned: Vec<(WindowId, usize, usize)> = self
            .wins
            .iter()
            .filter_map(|(id, w)| match w.state {
                State::Zoned(m, z) if self.fs_prev.is_none_or(|(f, _)| f != *id) => {
                    Some((*id, m, z))
                }
                _ => None,
            })
            .collect();
        let mut cmds = Vec::new();
        for (id, m, z) in zoned {
            let rect = self.zone_rect(m, z);
            cmds.extend(self.place(id, rect));
        }
        cmds
    }

    fn zone(&mut self, z: usize) -> Vec<Cmd> {
        if self.config.mode != Mode::Manual {
            return Vec::new();
        }
        let Some(id) = self.current() else {
            return Vec::new();
        };
        let w = &self.wins[&id];
        if w.denied {
            return Vec::new();
        }
        let m = self
            .monitor_at(self.rect_of(id).center())
            .unwrap_or(self.clamp_monitor(w.snap.monitor));
        let w = self.wins.get_mut(&id).expect("current window is managed");
        w.state = State::Zoned(m, z);
        w.user_float = false;
        let mut cmds = self.relayout();
        cmds.extend(self.style(id));
        cmds
    }

    fn move_manual(&mut self, d: Dir) -> Vec<Cmd> {
        let Some(id) = self.current() else {
            return Vec::new();
        };
        if self.wins[&id].denied {
            return Vec::new();
        }
        let current = match self.wins[&id].state {
            State::Zoned(m, z) => Some((m, z)),
            _ => None,
        };
        let mut zones = Vec::new();
        for m in 0..self.monitors.len() {
            for (z, r) in self.zone_rects_of(m).into_iter().enumerate() {
                if current != Some((m, z)) {
                    zones.push(((m * 100 + z) as WindowId, r));
                }
            }
        }
        let Some(key) = neighbor(self.rect_of(id), &zones, d) else {
            return Vec::new();
        };
        let (m, z) = (key as usize / 100, key as usize % 100);
        let w = self.wins.get_mut(&id).expect("current window is managed");
        w.state = State::Zoned(m, z);
        w.snap.monitor = m;
        w.user_float = false;
        let mut cmds = self.relayout();
        cmds.extend(self.style(id));
        cmds
    }

    fn resize_px(&mut self, d: Dir) -> Vec<Cmd> {
        let Some(id) = self.current() else {
            return Vec::new();
        };
        if self.wins[&id].denied {
            return Vec::new();
        }
        let step = self.config.manual.resize_step_px;
        let mut r = self.rect_of(id);
        match d {
            Dir::Right => r.w += step,
            Dir::Left => r.w = (r.w - step).max(100),
            Dir::Down => r.h += step,
            Dir::Up => r.h = (r.h - step).max(100),
        }
        let w = self.wins.get_mut(&id).expect("current window is managed");
        if matches!(w.state, State::Zoned(..)) {
            w.state = State::Free;
        }
        w.snap.rect = r;
        self.place(id, r).into_iter().collect()
    }

    /// Registers a window and returns its style commands; the caller relayouts.
    fn open(&mut self, snap: Snapshot) -> Vec<Cmd> {
        let id = snap.id;
        if self.wins.contains_key(&id) {
            return Vec::new();
        }
        let state = self.decide(&snap);
        self.wins.insert(
            id,
            Win {
                snap,
                state,
                user_float: false,
                denied: false,
            },
        );
        if let State::Tiled(m) = state {
            self.tile_into(id, m);
        }
        if state == State::Ignored {
            return Vec::new();
        }
        let mut cmds = vec![Cmd::Corners {
            id,
            corners: self.config.border.corners,
        }];
        if state == State::Free {
            cmds.extend(self.send_to_rule_monitor(id));
        }
        cmds.extend(self.style(id));
        cmds
    }

    /// Manual mode: a rule with `monitor` moves the window there, same offset inside the work area.
    fn send_to_rule_monitor(&mut self, id: WindowId) -> Option<Cmd> {
        let w = &self.wins[&id];
        let target = rules::find(&self.config.rules, &w.snap.info)?.monitor? - 1;
        let from = self.clamp_monitor(w.snap.monitor);
        if target >= self.monitors.len() || target == from {
            return None;
        }
        let (src, dst) = (self.monitors[from].work, self.monitors[target].work);
        let r = w.snap.rect;
        let rect = Rect {
            x: r.x - src.x + dst.x,
            y: r.y - src.y + dst.y,
            ..r
        };
        let w = self.wins.get_mut(&id).expect("managed");
        w.snap.monitor = target;
        w.snap.rect = rect;
        self.place(id, rect)
    }

    fn tile_into(&mut self, id: WindowId, m: usize) {
        let near = self.focused.filter(|f| self.layouts[m].contains(*f));
        let area = self.area(m);
        self.layouts[m].insert(id, near, area, self.config.gaps.inner, &self.config.auto);
    }

    fn detach(&mut self, id: WindowId) {
        for l in &mut self.layouts {
            l.remove(id);
        }
        if self.fullscreen == Some(id) {
            self.fullscreen = None;
        }
    }

    fn park(&mut self, id: WindowId, state: State) -> Vec<Cmd> {
        let Some(w) = self.wins.get_mut(&id) else {
            return Vec::new();
        };
        if w.state == State::Ignored {
            return Vec::new();
        }
        w.state = state;
        self.detach(id);
        self.last_rect.remove(&id);
        self.relayout()
    }

    fn reenter(&mut self, snap: Snapshot) -> Vec<Cmd> {
        let id = snap.id;
        let Some(w) = self.wins.get(&id) else {
            return self.handle(Event::Opened(snap));
        };
        if !matches!(w.state, State::Minimized | State::Maximized) {
            return Vec::new();
        }
        let state = if w.user_float || w.denied {
            State::Floating
        } else {
            self.decide(&Snapshot {
                maximized: false,
                ..snap.clone()
            })
        };
        let w = self.wins.get_mut(&id).expect("checked above");
        w.snap = snap;
        w.state = state;
        if let State::Tiled(m) = state {
            self.tile_into(id, m);
        }
        let mut cmds = self.relayout();
        cmds.extend(self.style(id));
        cmds
    }

    fn style(&self, id: WindowId) -> Vec<Cmd> {
        let Some(w) = self.wins.get(&id) else {
            return Vec::new();
        };
        if w.state == State::Ignored {
            return Vec::new();
        }
        let focused = self.focused == Some(id);
        let floating = w.state == State::Floating;
        let (b, o) = (&self.config.border, &self.config.opacity);
        let color = if !b.enabled {
            Color::Default
        } else if focused {
            b.active_color
        } else if floating {
            b.floating_color
        } else {
            b.inactive_color
        };
        let mut cmds = vec![Cmd::Border { id, color }];
        if !o
            .exclude
            .iter()
            .any(|e| e.eq_ignore_ascii_case(&w.snap.info.exe))
        {
            let opacity = if focused {
                o.active
            } else if floating {
                o.floating
            } else {
                o.inactive
            };
            cmds.push(Cmd::Opacity {
                id,
                alpha: (opacity * 255.0).round() as u8,
            });
        }
        cmds
    }

    fn place(&mut self, id: WindowId, rect: Rect) -> Option<Cmd> {
        if self.wins.get(&id).is_none_or(|w| w.denied) || self.last_rect.get(&id) == Some(&rect) {
            return None;
        }
        self.last_rect.insert(id, rect);
        Some(Cmd::Place { id, rect })
    }

    fn relayout(&mut self) -> Vec<Cmd> {
        if self.config.mode == Mode::Manual {
            return self.relayout_manual();
        }
        let mut cmds = Vec::new();
        for m in 0..self.monitors.len() {
            let rects = self.layouts[m].layout(self.area(m), self.config.gaps.inner);
            for (id, mut rect) in rects {
                if self.fullscreen == Some(id) {
                    rect = self.monitors[m].work;
                }
                cmds.extend(self.place(id, rect));
            }
        }
        cmds
    }

    fn rect_of(&self, id: WindowId) -> Rect {
        self.last_rect
            .get(&id)
            .copied()
            .or_else(|| self.wins.get(&id).map(|w| w.snap.rect))
            .unwrap_or(Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            })
    }

    fn current(&self) -> Option<WindowId> {
        self.focused
            .filter(|f| self.wins.get(f).is_some_and(|w| w.state.visible()))
    }

    fn rects_where(&self, keep: impl Fn(State) -> bool, except: WindowId) -> Vec<(WindowId, Rect)> {
        self.wins
            .iter()
            .filter(|(id, w)| **id != except && keep(w.state))
            .map(|(id, _)| (*id, self.rect_of(*id)))
            .collect()
    }

    fn focus_dir(&mut self, d: Dir) -> Vec<Cmd> {
        let Some(from) = self.current() else {
            let first = self
                .wins
                .iter()
                .find(|(_, w)| w.state.visible())
                .map(|(id, _)| *id);
            return first.map(|id| vec![Cmd::Focus(id)]).unwrap_or_default();
        };
        let cands = self.rects_where(State::visible, from);
        neighbor(self.rect_of(from), &cands, d)
            .map(|id| vec![Cmd::Focus(id)])
            .unwrap_or_default()
    }

    fn tiled_monitor(&self, id: WindowId) -> Option<usize> {
        match self.wins.get(&id)?.state {
            State::Tiled(m) => Some(m),
            _ => None,
        }
    }

    fn swap_tiled(&mut self, a: WindowId, b: WindowId) {
        let (Some(ma), Some(mb)) = (self.tiled_monitor(a), self.tiled_monitor(b)) else {
            return;
        };
        self.layouts[ma].swap(a, b);
        if mb != ma {
            self.layouts[mb].swap(a, b);
        }
        if let Some(w) = self.wins.get_mut(&a) {
            w.state = State::Tiled(mb);
        }
        if let Some(w) = self.wins.get_mut(&b) {
            w.state = State::Tiled(ma);
        }
    }

    fn move_auto(&mut self, d: Dir) -> Vec<Cmd> {
        let Some(id) = self.current() else {
            return Vec::new();
        };
        let Some(m) = self.tiled_monitor(id) else {
            return Vec::new();
        };
        let tiled = self.rects_where(|s| matches!(s, State::Tiled(_)), id);
        if let Some(other) = neighbor(self.rect_of(id), &tiled, d) {
            self.swap_tiled(id, other);
            return self.relayout();
        }
        let others: Vec<(WindowId, Rect)> = self
            .monitors
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != m)
            .map(|(i, mon)| (i as WindowId, mon.work))
            .collect();
        let Some(n) = neighbor(self.monitors[m].work, &others, d) else {
            return Vec::new();
        };
        let n = n as usize;
        self.detach(id);
        if let Some(w) = self.wins.get_mut(&id) {
            w.state = State::Tiled(n);
            w.snap.monitor = n;
        }
        self.tile_into(id, n);
        self.relayout()
    }

    fn resize_auto(&mut self, d: Dir) -> Vec<Cmd> {
        let Some(id) = self.current() else {
            return Vec::new();
        };
        let Some(m) = self.tiled_monitor(id) else {
            return Vec::new();
        };
        if self.layouts[m].resize(id, d, self.config.auto.resize_step) {
            self.relayout()
        } else {
            Vec::new()
        }
    }

    fn toggle_float(&mut self) -> Vec<Cmd> {
        let Some(id) = self.current() else {
            return Vec::new();
        };
        let (state, denied) = {
            let w = &self.wins[&id];
            (w.state, w.denied)
        };
        if denied {
            return Vec::new();
        }
        match state {
            State::Tiled(_) => {
                self.detach(id);
                let rect = self.last_rect.remove(&id);
                let w = self.wins.get_mut(&id).expect("current window is managed");
                w.snap.rect = rect.unwrap_or(w.snap.rect);
                w.state = State::Floating;
                w.user_float = true;
            }
            State::Free | State::Zoned(..) => {
                let w = self.wins.get_mut(&id).expect("current window is managed");
                w.state = State::Floating;
                w.user_float = true;
            }
            State::Floating if self.config.mode == Mode::Manual => {
                let w = self.wins.get_mut(&id).expect("current window is managed");
                w.state = State::Free;
                w.user_float = false;
            }
            State::Floating => {
                let w = self.wins.get_mut(&id).expect("current window is managed");
                w.user_float = false;
                let m = w.snap.monitor;
                let m = self.clamp_monitor(m);
                self.wins.get_mut(&id).expect("managed").state = State::Tiled(m);
                self.tile_into(id, m);
            }
            _ => return Vec::new(),
        }
        let mut cmds = self.relayout();
        cmds.extend(self.style(id));
        cmds
    }

    fn toggle_fullscreen(&mut self) -> Vec<Cmd> {
        let Some(id) = self.current() else {
            return Vec::new();
        };
        if self.fullscreen == Some(id) {
            self.fullscreen = None;
            return self.relayout();
        }
        if self.tiled_monitor(id).is_some() {
            self.fullscreen = Some(id);
            return self.relayout();
        }
        if let Some((prev, rect)) = self.fs_prev.take()
            && prev == id
        {
            self.last_rect.remove(&id);
            return self.place(id, rect).into_iter().collect();
        }
        let m = self.clamp_monitor(self.wins[&id].snap.monitor);
        self.fs_prev = Some((id, self.rect_of(id)));
        let work = self.monitors[m].work;
        self.place(id, work).into_iter().collect()
    }

    fn user_moved(&mut self, id: WindowId, rect: Rect, cursor: (i32, i32)) -> Vec<Cmd> {
        let monitor = self.monitor_at(rect.center());
        let Some(w) = self.wins.get_mut(&id) else {
            return Vec::new();
        };
        w.snap.rect = rect;
        if let Some(m) = monitor {
            w.snap.monitor = m;
        }
        if matches!(w.state, State::Zoned(..)) {
            w.state = State::Free;
            self.last_rect.remove(&id);
            return Vec::new();
        }
        if self.tiled_monitor(id).is_none() {
            return Vec::new();
        }
        if self.config.auto.drag_to_swap {
            let target = self
                .rects_where(|s| matches!(s, State::Tiled(_)), id)
                .into_iter()
                .find(|(_, r)| r.contains(cursor.0, cursor.1))
                .map(|(other, _)| other);
            if let Some(other) = target {
                self.swap_tiled(id, other);
                return self.relayout();
            }
        }
        self.last_rect.remove(&id);
        self.relayout()
    }

    fn set_monitors(&mut self, list: Vec<Monitor>) -> Vec<Cmd> {
        let list = non_empty(list);
        let remap: Vec<Option<usize>> = self
            .monitors
            .iter()
            .map(|old| list.iter().position(|new| new.handle == old.handle))
            .collect();
        let layouts = list
            .iter()
            .map(|new| {
                match self
                    .monitors
                    .iter()
                    .position(|old| old.handle == new.handle)
                {
                    Some(i) => self.layouts[i].clone(),
                    None => Layout::new(self.config.auto.layout, &self.config.auto),
                }
            })
            .collect();
        self.monitors = list;
        self.layouts = layouts;
        let mut orphans = Vec::new();
        for (id, w) in &mut self.wins {
            let moved = |m: usize| remap.get(m).copied().flatten();
            w.snap.monitor = moved(w.snap.monitor).unwrap_or(0);
            w.state = match w.state {
                State::Tiled(m) => match moved(m) {
                    Some(n) => State::Tiled(n),
                    None => {
                        orphans.push(*id);
                        State::Tiled(0)
                    }
                },
                State::Zoned(m, z) => State::Zoned(moved(m).unwrap_or(0), z),
                s => s,
            };
        }
        for id in orphans {
            self.tile_into(id, 0);
        }
        self.last_rect.clear();
        self.relayout()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Rule, RuleAction};

    const BLUE: Color = Color::Rgb(0x89, 0xb4, 0xfa);

    fn mon() -> Monitor {
        Monitor {
            handle: 1,
            work: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1040,
            },
        }
    }

    fn mon2() -> Monitor {
        Monitor {
            handle: 2,
            work: Rect {
                x: 1920,
                y: 0,
                w: 1920,
                h: 1040,
            },
        }
    }

    fn snap(id: WindowId, exe: &str, monitor: usize) -> Snapshot {
        Snapshot {
            id,
            info: WindowInfo {
                exe: exe.into(),
                class: "C".into(),
                title: "T".into(),
            },
            rect: Rect {
                x: 100 + monitor as i32 * 1920,
                y: 100,
                w: 100,
                h: 100,
            },
            monitor,
            can_tile: true,
            maximized: false,
        }
    }

    fn places(cmds: &[Cmd]) -> Vec<(WindowId, Rect)> {
        cmds.iter()
            .filter_map(|c| match c {
                Cmd::Place { id, rect } => Some((*id, *rect)),
                _ => None,
            })
            .collect()
    }

    fn with_rule(rule: Rule) -> Config {
        Config {
            rules: vec![rule],
            ..Config::default()
        }
    }

    const LEFT: Rect = Rect {
        x: 8,
        y: 8,
        w: 948,
        h: 1024,
    };
    const RIGHT: Rect = Rect {
        x: 964,
        y: 8,
        w: 948,
        h: 1024,
    };

    fn two() -> Manager {
        let mut m = Manager::new(Config::default(), vec![mon()]);
        m.handle(Event::Opened(snap(1, "a.exe", 0)));
        m.handle(Event::Opened(snap(2, "b.exe", 0)));
        m.handle(Event::Focused(1));
        m
    }

    #[test]
    fn opened_windows_tile() {
        let mut m = Manager::new(Config::default(), vec![mon()]);
        let first = m.handle(Event::Opened(snap(1, "a.exe", 0)));
        assert_eq!(
            places(&first),
            vec![(
                1,
                Rect {
                    x: 8,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
        let cmds = m.handle(Event::Opened(snap(2, "b.exe", 0)));
        assert_eq!(places(&cmds), vec![(1, LEFT), (2, RIGHT)]);
    }

    #[test]
    fn float_rule_and_fixed_size_float() {
        let rule = Rule {
            exe: Some("steam.exe".into()),
            action: Some(RuleAction::Float),
            ..Rule::default()
        };
        let mut m = Manager::new(with_rule(rule), vec![mon()]);
        assert!(places(&m.handle(Event::Opened(snap(1, "steam.exe", 0)))).is_empty());
        let fixed = Snapshot {
            can_tile: false,
            ..snap(2, "calc.exe", 0)
        };
        assert!(places(&m.handle(Event::Opened(fixed))).is_empty());
    }

    #[test]
    fn tile_rule_forces_fixed_size_window() {
        let rule = Rule {
            exe: Some("calc.exe".into()),
            action: Some(RuleAction::Tile),
            ..Rule::default()
        };
        let mut m = Manager::new(with_rule(rule), vec![mon()]);
        let fixed = Snapshot {
            can_tile: false,
            ..snap(1, "calc.exe", 0)
        };
        assert_eq!(places(&m.handle(Event::Opened(fixed))).len(), 1);
    }

    #[test]
    fn rule_monitor_without_action_keeps_dialogs_floating() {
        let rule = Rule {
            exe: Some("spotify.exe".into()),
            monitor: Some(2),
            ..Rule::default()
        };
        let mut m = Manager::new(with_rule(rule), vec![mon(), mon2()]);
        let main = m.handle(Event::Opened(snap(1, "spotify.exe", 0)));
        assert_eq!(
            places(&main),
            vec![(
                1,
                Rect {
                    x: 1928,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
        let dialog = Snapshot {
            can_tile: false,
            ..snap(2, "spotify.exe", 0)
        };
        assert!(places(&m.handle(Event::Opened(dialog))).is_empty());
    }

    #[test]
    fn ignore_rule_gets_no_style() {
        let rule = Rule {
            exe: Some("x.exe".into()),
            action: Some(RuleAction::Ignore),
            ..Rule::default()
        };
        let mut m = Manager::new(with_rule(rule), vec![mon()]);
        assert!(m.handle(Event::Opened(snap(1, "x.exe", 0))).is_empty());
        assert!(m.handle(Event::Focused(1)).is_empty());
    }

    #[test]
    fn focus_moves_border() {
        let mut m = two();
        let cmds = m.handle(Event::Focused(2));
        assert!(cmds.contains(&Cmd::Border { id: 2, color: BLUE }));
        assert!(cmds.contains(&Cmd::Border {
            id: 1,
            color: Color::Default
        }));
    }

    #[test]
    fn border_disabled_uses_default() {
        let mut c = Config::default();
        c.border.enabled = false;
        let mut m = Manager::new(c, vec![mon()]);
        m.handle(Event::Opened(snap(1, "a.exe", 0)));
        assert!(m.handle(Event::Focused(1)).contains(&Cmd::Border {
            id: 1,
            color: Color::Default
        }));
    }

    #[test]
    fn move_right_swaps() {
        let mut m = two();
        let cmds = m.action(Action::Move(Dir::Right));
        assert_eq!(places(&cmds), vec![(2, LEFT), (1, RIGHT)]);
    }

    #[test]
    fn focus_right_emits_focus() {
        let mut m = two();
        assert_eq!(m.action(Action::Focus(Dir::Right)), vec![Cmd::Focus(2)]);
    }

    #[test]
    fn move_past_edge_goes_to_next_monitor() {
        let mut m = Manager::new(Config::default(), vec![mon(), mon2()]);
        m.handle(Event::Opened(snap(1, "a.exe", 0)));
        m.handle(Event::Focused(1));
        let cmds = m.action(Action::Move(Dir::Right));
        assert_eq!(
            places(&cmds),
            vec![(
                1,
                Rect {
                    x: 1928,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
    }

    #[test]
    fn resize_grows_focused() {
        let mut m = two();
        let cmds = m.action(Action::Resize(Dir::Right));
        assert_eq!(places(&cmds)[0].1.w, 1043);
    }

    #[test]
    fn toggle_float_releases_and_retakes() {
        let mut m = two();
        let cmds = m.action(Action::ToggleFloat);
        assert_eq!(
            places(&cmds),
            vec![(
                2,
                Rect {
                    x: 8,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
        assert!(cmds.contains(&Cmd::Border { id: 1, color: BLUE }));
        let back = m.action(Action::ToggleFloat);
        assert_eq!(places(&back).len(), 2);
    }

    #[test]
    fn fullscreen_covers_work_area() {
        let mut m = two();
        let cmds = m.action(Action::Fullscreen);
        assert_eq!(places(&cmds), vec![(1, mon().work)]);
        assert_eq!(places(&m.action(Action::Fullscreen)), vec![(1, LEFT)]);
    }

    #[test]
    fn closing_window_refills() {
        let mut m = two();
        let cmds = m.handle(Event::Closed(1));
        assert_eq!(
            places(&cmds),
            vec![(
                2,
                Rect {
                    x: 8,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
    }

    #[test]
    fn minimize_and_restore() {
        let mut m = two();
        assert_eq!(places(&m.handle(Event::Minimized(1))).len(), 1);
        assert_eq!(
            places(&m.handle(Event::Restored(snap(1, "a.exe", 0)))).len(),
            2
        );
    }

    #[test]
    fn maximized_window_left_alone() {
        let mut m = two();
        let cmds = m.handle(Event::Maximized(1));
        assert_eq!(
            places(&cmds),
            vec![(
                2,
                Rect {
                    x: 8,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
        assert!(
            places(&m.action(Action::Retile))
                .iter()
                .all(|(id, _)| *id != 1)
        );
        assert_eq!(
            places(&m.handle(Event::Unmaximized(snap(1, "a.exe", 0)))).len(),
            2
        );
    }

    #[test]
    fn drag_onto_other_window_swaps() {
        let mut m = two();
        let cmds = m.handle(Event::UserMoved {
            id: 1,
            rect: RIGHT,
            cursor: (1500, 500),
        });
        assert_eq!(places(&cmds), vec![(2, LEFT), (1, RIGHT)]);
    }

    #[test]
    fn drag_to_nowhere_snaps_back() {
        let mut m = two();
        let cmds = m.handle(Event::UserMoved {
            id: 1,
            rect: LEFT,
            cursor: (5000, 500),
        });
        assert_eq!(places(&cmds), vec![(1, LEFT)]);
    }

    #[test]
    fn place_failed_floats_window() {
        let mut m = two();
        m.handle(Event::PlaceFailed(1));
        let cmds = m.action(Action::Retile);
        assert_eq!(
            places(&cmds),
            vec![(
                2,
                Rect {
                    x: 8,
                    y: 8,
                    w: 1904,
                    h: 1024
                }
            )]
        );
        m.handle(Event::Focused(1));
        assert!(places(&m.action(Action::ToggleFloat)).is_empty());
    }

    #[test]
    fn lost_monitor_moves_windows_to_primary() {
        let mut m = Manager::new(Config::default(), vec![mon(), mon2()]);
        m.handle(Event::Opened(snap(1, "a.exe", 0)));
        m.handle(Event::Opened(snap(2, "b.exe", 1)));
        let cmds = m.handle(Event::Monitors(vec![mon()]));
        assert!(places(&cmds).contains(&(2, RIGHT)));
    }

    #[test]
    fn title_change_does_not_untile() {
        let rule = Rule {
            title: Some("match".into()),
            action: Some(RuleAction::Float),
            ..Rule::default()
        };
        let mut m = Manager::new(with_rule(rule), vec![mon()]);
        m.handle(Event::Opened(snap(1, "a.exe", 0)));
        let mut later = snap(1, "a.exe", 0);
        later.info.title = "match".into();
        m.handle(Event::TitleChanged(later));
        assert_eq!(places(&m.action(Action::Retile)).len(), 1);
    }

    #[test]
    fn late_title_window_opens_on_title_change() {
        let mut m = Manager::new(Config::default(), vec![mon()]);
        assert_eq!(
            places(&m.handle(Event::TitleChanged(snap(1, "a.exe", 0)))).len(),
            1
        );
    }

    #[test]
    fn unchanged_rect_not_resent() {
        let mut m = two();
        assert!(places(&m.handle(Event::Focused(2))).is_empty());
    }

    #[test]
    fn opacity_respects_exclude() {
        let mut c = Config::default();
        c.opacity.inactive = 0.8;
        c.opacity.exclude = vec!["vlc.exe".into()];
        let mut m = Manager::new(c, vec![mon()]);
        let vlc = m.handle(Event::Opened(snap(1, "vlc.exe", 0)));
        assert!(!vlc.iter().any(|c| matches!(c, Cmd::Opacity { .. })));
        let other = m.handle(Event::Opened(snap(2, "b.exe", 0)));
        assert!(other.contains(&Cmd::Opacity { id: 2, alpha: 204 }));
        let focus = m.handle(Event::Focused(2));
        assert!(focus.contains(&Cmd::Opacity { id: 2, alpha: 255 }));
    }

    #[test]
    fn opened_window_gets_corners() {
        let mut c = Config::default();
        c.border.corners = Corners::Square;
        let mut m = Manager::new(c, vec![mon()]);
        let cmds = m.handle(Event::Opened(snap(1, "a.exe", 0)));
        assert!(cmds.contains(&Cmd::Corners {
            id: 1,
            corners: Corners::Square
        }));
    }

    #[test]
    fn shutdown_resets_styled() {
        let mut m = two();
        assert_eq!(m.shutdown(), vec![Cmd::Reset(1), Cmd::Reset(2)]);
    }

    #[test]
    fn startup_tiles_existing() {
        let mut m = Manager::new(Config::default(), vec![mon()]);
        let cmds = m.startup(vec![snap(1, "a.exe", 0), snap(2, "b.exe", 0)]);
        assert_eq!(places(&cmds), vec![(1, LEFT), (2, RIGHT)]);
    }

    fn manual() -> Config {
        Config {
            mode: Mode::Manual,
            ..Config::default()
        }
    }

    fn one(cfg: Config, monitors: Vec<Monitor>) -> Manager {
        let mut m = Manager::new(cfg, monitors);
        m.handle(Event::Opened(snap(1, "a.exe", 0)));
        m.handle(Event::Focused(1));
        m
    }

    #[test]
    fn manual_new_window_stays_put() {
        let mut m = Manager::new(manual(), vec![mon()]);
        assert!(places(&m.handle(Event::Opened(snap(1, "a.exe", 0)))).is_empty());
    }

    #[test]
    fn zone_action_places_in_zone() {
        let mut m = one(manual(), vec![mon()]);
        assert_eq!(places(&m.action(Action::Zone(2))), vec![(1, RIGHT)]);
    }

    #[test]
    fn zone_number_past_end_uses_last() {
        let mut m = one(manual(), vec![mon()]);
        assert_eq!(places(&m.action(Action::Zone(9))), vec![(1, RIGHT)]);
    }

    #[test]
    fn app_assignment_places_on_open() {
        let cfg = crate::config::parse(
            r#"{ "mode": "manual", "manual": { "profiles": [{ "name": "default", "apps": [{ "exe": "code.exe", "monitor": 1, "zone": 2 }] }] } }"#,
        )
        .unwrap();
        let mut m = Manager::new(cfg, vec![mon()]);
        assert_eq!(
            places(&m.handle(Event::Opened(snap(1, "Code.exe", 0)))),
            vec![(1, RIGHT)]
        );
    }

    #[test]
    fn move_right_goes_to_next_zone() {
        let mut m = one(manual(), vec![mon()]);
        m.action(Action::Zone(1));
        assert_eq!(
            places(&m.action(Action::Move(Dir::Right))),
            vec![(1, RIGHT)]
        );
    }

    #[test]
    fn move_past_last_zone_crosses_monitor() {
        let mut m = one(manual(), vec![mon(), mon2()]);
        m.action(Action::Zone(2));
        let cmds = m.action(Action::Move(Dir::Right));
        assert_eq!(
            places(&cmds),
            vec![(
                1,
                Rect {
                    x: 1928,
                    y: 8,
                    w: 948,
                    h: 1024
                }
            )]
        );
    }

    #[test]
    fn manual_resize_grows_by_step() {
        let mut m = one(manual(), vec![mon()]);
        m.action(Action::Zone(1));
        assert_eq!(
            places(&m.action(Action::Resize(Dir::Right))),
            vec![(
                1,
                Rect {
                    x: 8,
                    y: 8,
                    w: 998,
                    h: 1024
                }
            )]
        );
        let shrink = m.action(Action::Resize(Dir::Up));
        assert_eq!(
            places(&shrink),
            vec![(
                1,
                Rect {
                    x: 8,
                    y: 8,
                    w: 998,
                    h: 974
                }
            )]
        );
    }

    #[test]
    fn drag_frees_zoned_window() {
        let mut m = one(manual(), vec![mon()]);
        m.action(Action::Zone(1));
        m.handle(Event::UserMoved {
            id: 1,
            rect: Rect {
                x: 300,
                y: 300,
                w: 500,
                h: 500,
            },
            cursor: (400, 310),
        });
        assert!(places(&m.action(Action::Retile)).is_empty());
    }

    #[test]
    fn profile_next_replaces_zoned() {
        let cfg = crate::config::parse(
            r#"{ "mode": "manual", "manual": { "profiles": [{ "name": "default", "monitors": { "1": "halves" } }, { "name": "wide", "monitors": { "1": "thirds" } }] } }"#,
        )
        .unwrap();
        let mut m = one(cfg, vec![mon()]);
        m.action(Action::Zone(2));
        let cmds = m.action(Action::ProfileNext);
        assert_eq!(
            places(&cmds),
            vec![(
                1,
                Rect {
                    x: 645,
                    y: 8,
                    w: 630,
                    h: 1024
                }
            )]
        );
    }

    #[test]
    fn mode_switch_keeps_user_float() {
        let mut m = two();
        m.action(Action::ToggleFloat);
        assert!(places(&m.set_config(manual())).is_empty());
        let back = places(&m.set_config(Config::default()));
        assert!(back.iter().all(|(id, _)| *id != 1));
        assert!(back.iter().any(|(id, _)| *id == 2));
    }

    #[test]
    fn maximized_untouched_on_retile() {
        let mut m = Manager::new(manual(), vec![mon()]);
        m.handle(Event::Opened(Snapshot {
            maximized: true,
            ..snap(1, "a.exe", 0)
        }));
        m.handle(Event::Focused(1));
        assert!(places(&m.action(Action::Retile)).is_empty());
        assert!(places(&m.action(Action::Zone(1))).is_empty());
        assert!(places(&m.set_config(Config::default())).is_empty());
    }

    #[test]
    fn config_reload_applies_gaps_and_restyles() {
        let mut m = two();
        let mut c = Config::default();
        c.gaps.inner = 20;
        let cmds = m.set_config(c);
        assert_eq!(
            places(&cmds),
            vec![
                (
                    1,
                    Rect {
                        x: 8,
                        y: 8,
                        w: 942,
                        h: 1024
                    }
                ),
                (
                    2,
                    Rect {
                        x: 970,
                        y: 8,
                        w: 942,
                        h: 1024
                    }
                )
            ]
        );
        assert!(cmds.contains(&Cmd::Border { id: 1, color: BLUE }));
    }

    #[test]
    fn config_reload_switches_layout_kind() {
        let mut m = two();
        let mut c = Config::default();
        c.auto.layout = crate::config::LayoutKind::Master;
        let cmds = m.set_config(c);
        assert_eq!(
            places(&cmds)[0],
            (
                1,
                Rect {
                    x: 8,
                    y: 8,
                    w: 1043,
                    h: 1024
                }
            )
        );
    }

    #[test]
    fn rule_monitor_moves_free_window_in_manual() {
        let rule = Rule {
            exe: Some("a.exe".into()),
            monitor: Some(2),
            ..Rule::default()
        };
        let mut m = Manager::new(
            Config {
                rules: vec![rule],
                ..manual()
            },
            vec![mon(), mon2()],
        );
        let cmds = m.handle(Event::Opened(snap(1, "a.exe", 0)));
        assert_eq!(
            places(&cmds),
            vec![(
                1,
                Rect {
                    x: 2020,
                    y: 100,
                    w: 100,
                    h: 100
                }
            )]
        );
    }

    #[test]
    fn resend_places_every_tiled_window_again() {
        let mut m = two();
        assert_eq!(places(&m.resend()), vec![(1, LEFT), (2, RIGHT)]);
    }
}
