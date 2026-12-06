pub type WindowId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

impl Rect {
    pub fn inset(self, px: i32) -> Rect {
        Rect {
            x: self.x + px,
            y: self.y + px,
            w: (self.w - 2 * px).max(1),
            h: (self.h - 2 * px).max(1),
        }
    }

    pub fn split(self, side_by_side: bool, ratio: f32, gap: i32) -> (Rect, Rect) {
        let total = if side_by_side { self.w } else { self.h };
        let avail = (total - gap).max(2);
        let first = ((avail as f32 * ratio).round() as i32).clamp(1, avail - 1);
        let second = avail - first;
        if side_by_side {
            (
                Rect { w: first, ..self },
                Rect {
                    x: self.x + first + gap,
                    w: second,
                    ..self
                },
            )
        } else {
            (
                Rect { h: first, ..self },
                Rect {
                    y: self.y + first + gap,
                    h: second,
                    ..self
                },
            )
        }
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn center(self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
}

/// Closest candidate in `dir`: ones overlapping `from` on the cross axis win, then the
/// smallest gap along `dir`, then the smallest cross-axis center offset.
pub fn neighbor(from: Rect, candidates: &[(WindowId, Rect)], dir: Dir) -> Option<WindowId> {
    const TOL: i32 = 2;
    let (fx, fy) = from.center();
    candidates
        .iter()
        .filter(|(_, c)| *c != from)
        .filter_map(|&(id, c)| {
            let (cx, cy) = c.center();
            let (gap, overlap, cross) = match dir {
                Dir::Right if c.x >= from.x + from.w - TOL => (
                    c.x - (from.x + from.w),
                    c.y < from.y + from.h && from.y < c.y + c.h,
                    (cy - fy).abs(),
                ),
                Dir::Left if c.x + c.w <= from.x + TOL => (
                    from.x - (c.x + c.w),
                    c.y < from.y + from.h && from.y < c.y + c.h,
                    (cy - fy).abs(),
                ),
                Dir::Down if c.y >= from.y + from.h - TOL => (
                    c.y - (from.y + from.h),
                    c.x < from.x + from.w && from.x < c.x + c.w,
                    (cx - fx).abs(),
                ),
                Dir::Up if c.y + c.h <= from.y + TOL => (
                    from.y - (c.y + c.h),
                    c.x < from.x + from.w && from.x < c.x + c.w,
                    (cx - fx).abs(),
                ),
                _ => return None,
            };
            Some(((!overlap, gap.max(0), cross), id))
        })
        .min()
        .map(|(_, id)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_side_by_side_with_gap() {
        let (a, b) = Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: 500,
        }
        .split(true, 0.5, 10);
        assert_eq!(
            a,
            Rect {
                x: 0,
                y: 0,
                w: 495,
                h: 500
            }
        );
        assert_eq!(
            b,
            Rect {
                x: 505,
                y: 0,
                w: 495,
                h: 500
            }
        );
    }

    #[test]
    fn split_stacked_ratio() {
        let (a, b) = Rect {
            x: 0,
            y: 0,
            w: 100,
            h: 1000,
        }
        .split(false, 0.3, 0);
        assert_eq!((a.h, b.y, b.h), (300, 300, 700));
    }

    #[test]
    fn inset_never_negative() {
        assert_eq!(
            Rect {
                x: 0,
                y: 0,
                w: 10,
                h: 10
            }
            .inset(20)
            .w,
            1
        );
    }

    #[test]
    fn neighbor_prefers_overlapping() {
        let from = Rect {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
        };
        let c = [
            (
                1,
                Rect {
                    x: 110,
                    y: 300,
                    w: 100,
                    h: 100,
                },
            ),
            (
                2,
                Rect {
                    x: 400,
                    y: 0,
                    w: 100,
                    h: 100,
                },
            ),
        ];
        assert_eq!(neighbor(from, &c, Dir::Right), Some(2));
        assert_eq!(neighbor(from, &c, Dir::Left), None);
    }

    #[test]
    fn neighbor_crosses_monitors() {
        let from = Rect {
            x: 1800,
            y: 0,
            w: 100,
            h: 1000,
        };
        let c = [(
            7,
            Rect {
                x: 1920,
                y: 0,
                w: 1280,
                h: 1000,
            },
        )];
        assert_eq!(neighbor(from, &c, Dir::Right), Some(7));
    }

    #[test]
    fn contains_and_center() {
        let r = Rect {
            x: 10,
            y: 10,
            w: 100,
            h: 50,
        };
        assert!(r.contains(10, 10) && !r.contains(110, 30));
        assert_eq!(r.center(), (60, 35));
    }
}
