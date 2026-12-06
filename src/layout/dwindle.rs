use super::geom::{Dir, Rect, WindowId};

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Leaf(WindowId),
    Split {
        side_by_side: bool,
        ratio: f32,
        a: Box<Node>,
        b: Box<Node>,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dwindle {
    root: Option<Node>,
}

impl Dwindle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn ids(&self) -> Vec<WindowId> {
        fn walk(n: &Node, out: &mut Vec<WindowId>) {
            match n {
                Node::Leaf(id) => out.push(*id),
                Node::Split { a, b, .. } => {
                    walk(a, out);
                    walk(b, out);
                }
            }
        }
        let mut out = Vec::new();
        if let Some(r) = &self.root {
            walk(r, &mut out);
        }
        out
    }

    pub fn contains(&self, id: WindowId) -> bool {
        self.ids().contains(&id)
    }

    /// Splits the `near` leaf (or the last one). The split direction follows that leaf's
    /// current shape and stays fixed afterwards; the new window takes the second half.
    pub fn insert(
        &mut self,
        id: WindowId,
        near: Option<WindowId>,
        area: Rect,
        gap: i32,
        ratio: f32,
    ) {
        if self.root.is_none() {
            self.root = Some(Node::Leaf(id));
            return;
        }
        let target = near
            .filter(|n| self.ids().contains(n))
            .or_else(|| self.ids().last().copied())
            .expect("non-empty tree has a leaf");
        let shape = self
            .layout(area, gap)
            .into_iter()
            .find(|(w, _)| *w == target)
            .map(|(_, r)| r)
            .unwrap_or(area);
        fn split_leaf(
            n: &mut Node,
            target: WindowId,
            id: WindowId,
            side: bool,
            ratio: f32,
        ) -> bool {
            match n {
                Node::Leaf(x) if *x == target => {
                    *n = Node::Split {
                        side_by_side: side,
                        ratio,
                        a: Box::new(Node::Leaf(target)),
                        b: Box::new(Node::Leaf(id)),
                    };
                    true
                }
                Node::Leaf(_) => false,
                Node::Split { a, b, .. } => {
                    split_leaf(a, target, id, side, ratio) || split_leaf(b, target, id, side, ratio)
                }
            }
        }
        if let Some(root) = &mut self.root {
            split_leaf(root, target, id, shape.w >= shape.h, ratio);
        }
    }

    pub fn remove(&mut self, id: WindowId) -> bool {
        fn without(n: Node, id: WindowId) -> (Option<Node>, bool) {
            match n {
                Node::Leaf(x) if x == id => (None, true),
                Node::Leaf(_) => (Some(n), false),
                Node::Split {
                    side_by_side,
                    ratio,
                    a,
                    b,
                } => {
                    let (na, removed) = without(*a, id);
                    if removed {
                        return match na {
                            None => (Some(*b), true),
                            Some(na) => (
                                Some(Node::Split {
                                    side_by_side,
                                    ratio,
                                    a: Box::new(na),
                                    b,
                                }),
                                true,
                            ),
                        };
                    }
                    let a = Box::new(na.expect("subtree kept when nothing was removed"));
                    let (nb, removed) = without(*b, id);
                    match nb {
                        None => (Some(*a), removed),
                        Some(nb) => (
                            Some(Node::Split {
                                side_by_side,
                                ratio,
                                a,
                                b: Box::new(nb),
                            }),
                            removed,
                        ),
                    }
                }
            }
        }
        let Some(root) = self.root.take() else {
            return false;
        };
        let (root, removed) = without(root, id);
        self.root = root;
        removed
    }

    pub fn swap(&mut self, a: WindowId, b: WindowId) {
        fn walk(n: &mut Node, a: WindowId, b: WindowId) {
            match n {
                Node::Leaf(x) if *x == a => *x = b,
                Node::Leaf(x) if *x == b => *x = a,
                Node::Leaf(_) => {}
                Node::Split { a: l, b: r, .. } => {
                    walk(l, a, b);
                    walk(r, a, b);
                }
            }
        }
        if let Some(root) = &mut self.root {
            walk(root, a, b);
        }
    }

    /// Right and Down grow the window, Left and Up shrink it, on the nearest ancestor
    /// split that runs along that axis.
    pub fn resize(&mut self, id: WindowId, dir: Dir, step: f32) -> bool {
        let side = matches!(dir, Dir::Left | Dir::Right);
        let grow = matches!(dir, Dir::Right | Dir::Down);
        // None: id not below this node. Some(done): found, and whether a split took the step.
        fn walk(n: &mut Node, id: WindowId, side: bool, grow: bool, step: f32) -> Option<bool> {
            match n {
                Node::Leaf(x) => (*x == id).then_some(false),
                Node::Split {
                    side_by_side,
                    ratio,
                    a,
                    b,
                } => {
                    let (done, in_a) = match walk(a, id, side, grow, step) {
                        Some(done) => (done, true),
                        None => (walk(b, id, side, grow, step)?, false),
                    };
                    if done {
                        return Some(true);
                    }
                    if *side_by_side == side {
                        let delta = if grow == in_a { step } else { -step };
                        *ratio = (*ratio + delta).clamp(0.1, 0.9);
                        return Some(true);
                    }
                    Some(false)
                }
            }
        }
        match &mut self.root {
            Some(root) => walk(root, id, side, grow, step) == Some(true),
            None => false,
        }
    }

    pub fn layout(&self, area: Rect, gap: i32) -> Vec<(WindowId, Rect)> {
        fn walk(n: &Node, r: Rect, gap: i32, out: &mut Vec<(WindowId, Rect)>) {
            match n {
                Node::Leaf(id) => out.push((*id, r)),
                Node::Split {
                    side_by_side,
                    ratio,
                    a,
                    b,
                } => {
                    let (ra, rb) = r.split(*side_by_side, *ratio, gap);
                    walk(a, ra, gap, out);
                    walk(b, rb, gap, out);
                }
            }
        }
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            walk(root, area, gap, &mut out);
        }
        out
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

    fn three() -> Dwindle {
        let mut d = Dwindle::new();
        d.insert(1, None, A, 0, 0.5);
        d.insert(2, Some(1), A, 0, 0.5);
        d.insert(3, Some(2), A, 0, 0.5);
        d
    }

    fn rects(d: &Dwindle, gap: i32) -> HashMap<WindowId, Rect> {
        d.layout(A, gap).into_iter().collect()
    }

    #[test]
    fn first_window_fills() {
        let mut d = Dwindle::new();
        d.insert(1, None, A, 10, 0.5);
        assert_eq!(d.layout(A, 10), vec![(1, A)]);
    }

    #[test]
    fn second_splits_side_by_side_then_stacks() {
        let l = rects(&three(), 0);
        assert_eq!(
            l[&1],
            Rect {
                x: 0,
                y: 0,
                w: 500,
                h: 600
            }
        );
        assert_eq!(
            l[&2],
            Rect {
                x: 500,
                y: 0,
                w: 500,
                h: 300
            }
        );
        assert_eq!(
            l[&3],
            Rect {
                x: 500,
                y: 300,
                w: 500,
                h: 300
            }
        );
        assert_eq!(three().ids(), vec![1, 2, 3]);
    }

    #[test]
    fn insert_without_near_splits_last() {
        let mut d = three();
        d.insert(4, None, A, 0, 0.5);
        assert_eq!(
            rects(&d, 0)[&4],
            Rect {
                x: 750,
                y: 300,
                w: 250,
                h: 300
            }
        );
    }

    #[test]
    fn remove_promotes_sibling() {
        let mut d = three();
        assert!(d.remove(2));
        assert_eq!(
            rects(&d, 0)[&3],
            Rect {
                x: 500,
                y: 0,
                w: 500,
                h: 600
            }
        );
        assert!(!d.remove(2));
        assert!(!d.contains(2));
    }

    #[test]
    fn remove_last_empties() {
        let mut d = Dwindle::new();
        d.insert(1, None, A, 0, 0.5);
        d.remove(1);
        assert!(d.is_empty());
        assert!(d.layout(A, 0).is_empty());
    }

    #[test]
    fn swap_exchanges_rects() {
        let mut d = three();
        let before = rects(&d, 0);
        d.swap(1, 2);
        let after = rects(&d, 0);
        assert_eq!(after[&2], before[&1]);
        assert_eq!(after[&1], before[&2]);
    }

    #[test]
    fn resize_clamps() {
        let mut d = Dwindle::new();
        d.insert(1, None, A, 0, 0.5);
        d.insert(2, Some(1), A, 0, 0.5);
        assert!(d.resize(1, Dir::Right, 0.5));
        assert!(d.resize(1, Dir::Right, 0.5));
        assert_eq!(rects(&d, 0)[&1].w, 900);
        assert!(d.resize(2, Dir::Right, 0.1));
        assert_eq!(rects(&d, 0)[&1].w, 800);
    }

    #[test]
    fn resize_without_matching_axis_is_false() {
        let mut d = Dwindle::new();
        d.insert(1, None, A, 0, 0.5);
        assert!(!d.resize(1, Dir::Up, 0.1));
    }

    #[test]
    fn gap_between_windows() {
        let mut d = Dwindle::new();
        d.insert(1, None, A, 10, 0.5);
        d.insert(2, Some(1), A, 10, 0.5);
        let l = rects(&d, 10);
        assert_eq!(l[&2].x - (l[&1].x + l[&1].w), 10);
    }
}
