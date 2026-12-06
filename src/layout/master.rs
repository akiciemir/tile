use super::geom::{Dir, Rect, WindowId};

#[derive(Clone, Debug, PartialEq)]
pub struct Master {
    ids: Vec<WindowId>,
    pub ratio: f32,
    pub count: usize,
}

fn stack(r: Rect, k: usize, gap: i32) -> Vec<Rect> {
    let k = k.max(1) as i32;
    let avail = (r.h - gap * (k - 1)).max(k);
    let each = avail / k;
    (0..k)
        .map(|i| {
            let h = if i == k - 1 {
                avail - each * (k - 1)
            } else {
                each
            };
            Rect {
                y: r.y + i * (each + gap),
                h,
                ..r
            }
        })
        .collect()
}

impl Master {
    pub fn new(ratio: f32, count: usize) -> Self {
        Master {
            ids: Vec::new(),
            ratio,
            count: count.max(1),
        }
    }

    pub fn ids(&self) -> Vec<WindowId> {
        self.ids.clone()
    }

    pub fn contains(&self, id: WindowId) -> bool {
        self.ids.contains(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn insert(&mut self, id: WindowId) {
        let at = self.count.min(self.ids.len());
        self.ids.insert(at, id);
    }

    /// Appends at the end, used when rebuilding so the order is kept.
    pub fn push(&mut self, id: WindowId) {
        self.ids.push(id);
    }

    pub fn remove(&mut self, id: WindowId) -> bool {
        let before = self.ids.len();
        self.ids.retain(|&x| x != id);
        self.ids.len() != before
    }

    /// Exchanges the two ids; when only one is here it is replaced by the other,
    /// which is how a swap across two monitors' layouts works.
    pub fn swap(&mut self, a: WindowId, b: WindowId) {
        for x in &mut self.ids {
            if *x == a {
                *x = b;
            } else if *x == b {
                *x = a;
            }
        }
    }

    /// Only the master/stack boundary moves: Right grows the window, Left shrinks it.
    pub fn resize(&mut self, id: WindowId, dir: Dir, step: f32) -> bool {
        let Some(pos) = self.ids.iter().position(|&x| x == id) else {
            return false;
        };
        if self.ids.len() <= self.count || matches!(dir, Dir::Up | Dir::Down) {
            return false;
        }
        let grow = dir == Dir::Right;
        let is_master = pos < self.count;
        let delta = if grow == is_master { step } else { -step };
        self.ratio = (self.ratio + delta).clamp(0.1, 0.9);
        true
    }

    pub fn layout(&self, area: Rect, gap: i32) -> Vec<(WindowId, Rect)> {
        let n = self.ids.len();
        if n == 0 {
            return Vec::new();
        }
        if n <= self.count {
            return self.ids.iter().copied().zip(stack(area, n, gap)).collect();
        }
        let (left, right) = area.split(true, self.ratio, gap);
        let masters = stack(left, self.count, gap);
        let rest = stack(right, n - self.count, gap);
        self.ids
            .iter()
            .copied()
            .zip(masters.into_iter().chain(rest))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const A: Rect = Rect {
        x: 0,
        y: 0,
        w: 1000,
        h: 600,
    };

    fn rects(m: &Master) -> HashMap<WindowId, Rect> {
        m.layout(A, 0).into_iter().collect()
    }

    #[test]
    fn master_takes_ratio() {
        let mut m = Master::new(0.55, 1);
        for id in 1..=3 {
            m.insert(id);
        }
        let l = rects(&m);
        assert_eq!(
            l[&1],
            Rect {
                x: 0,
                y: 0,
                w: 550,
                h: 600
            }
        );
        assert_eq!(
            l[&3],
            Rect {
                x: 550,
                y: 0,
                w: 450,
                h: 300
            }
        );
        assert_eq!(
            l[&2],
            Rect {
                x: 550,
                y: 300,
                w: 450,
                h: 300
            }
        );
    }

    #[test]
    fn new_window_tops_the_stack() {
        let mut m = Master::new(0.55, 1);
        m.insert(1);
        m.insert(2);
        m.insert(3);
        assert_eq!(m.ids(), vec![1, 3, 2]);
    }

    #[test]
    fn single_master_fills() {
        let mut m = Master::new(0.55, 1);
        m.insert(1);
        assert_eq!(m.layout(A, 8), vec![(1, A)]);
    }

    #[test]
    fn resize_master_grows_ratio() {
        let mut m = Master::new(0.55, 1);
        m.insert(1);
        m.insert(2);
        assert!(m.resize(1, Dir::Right, 0.05));
        assert!((m.ratio - 0.6).abs() < 1e-6);
        assert!(m.resize(2, Dir::Right, 0.05));
        assert!((m.ratio - 0.55).abs() < 1e-6);
        assert!(!m.resize(2, Dir::Up, 0.05));
    }

    #[test]
    fn remove_and_swap() {
        let mut m = Master::new(0.5, 1);
        m.insert(1);
        m.insert(2);
        m.swap(1, 2);
        assert_eq!(m.ids(), vec![2, 1]);
        assert!(m.remove(2));
        assert_eq!(m.layout(A, 0), vec![(1, A)]);
        m.swap(1, 9);
        assert_eq!(m.ids(), vec![9]);
    }

    #[test]
    fn rebuild_keeps_order() {
        use crate::config::{AutoCfg, LayoutKind};
        use crate::layout::Layout;
        let cfg = AutoCfg::default();
        let mut l = Layout::new(LayoutKind::Dwindle, &cfg);
        for id in 1..=3 {
            l.insert(id, None, A, 0, &cfg);
        }
        let m = Layout::rebuild(LayoutKind::Master, &cfg, &l.ids(), A, 0);
        assert_eq!(m.ids(), vec![1, 2, 3]);
        assert_eq!(m.kind(), LayoutKind::Master);
    }
}
