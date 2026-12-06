use super::geom::Rect;
use crate::config::{Gaps, ZoneLayout};

pub fn builtin_layouts() -> Vec<ZoneLayout> {
    let third = 100.0 / 3.0;
    let l = |name: &str, zones: Vec<[f32; 4]>| ZoneLayout {
        name: name.into(),
        zones,
    };
    vec![
        l(
            "halves",
            vec![[0.0, 0.0, 50.0, 100.0], [50.0, 0.0, 50.0, 100.0]],
        ),
        l(
            "thirds",
            vec![
                [0.0, 0.0, third, 100.0],
                [third, 0.0, third, 100.0],
                [2.0 * third, 0.0, third, 100.0],
            ],
        ),
        l(
            "two-thirds-left",
            vec![
                [0.0, 0.0, 2.0 * third, 100.0],
                [2.0 * third, 0.0, third, 100.0],
            ],
        ),
        l(
            "grid-2x2",
            vec![
                [0.0, 0.0, 50.0, 50.0],
                [50.0, 0.0, 50.0, 50.0],
                [0.0, 50.0, 50.0, 50.0],
                [50.0, 50.0, 50.0, 50.0],
            ],
        ),
    ]
}

pub fn find_layout<'a>(
    user: &'a [ZoneLayout],
    builtin: &'a [ZoneLayout],
    name: &str,
) -> Option<&'a ZoneLayout> {
    user.iter().chain(builtin).find(|l| l.name == name)
}

/// Edges touching the monitor keep `outer`, edges between zones get `inner`.
pub fn zone_rects(layout: &ZoneLayout, monitor: Rect, gaps: &Gaps) -> Vec<Rect> {
    let half = gaps.inner / 2;
    let base = monitor.inset(gaps.outer - half);
    // Both edges come from the same rounding so neighbouring zones never leave a seam.
    let at = |origin: i32, size: i32, pct: f32| origin + (size as f32 * pct / 100.0).round() as i32;
    layout
        .zones
        .iter()
        .map(|[x, y, w, h]| {
            let (x0, x1) = (at(base.x, base.w, *x), at(base.x, base.w, x + w));
            let (y0, y1) = (at(base.y, base.h, *y), at(base.y, base.h, y + h));
            Rect {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
            }
            .inset(half)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Rect = Rect {
        x: 0,
        y: 0,
        w: 1000,
        h: 600,
    };

    #[test]
    fn halves_with_gaps() {
        let builtin = builtin_layouts();
        let halves = find_layout(&[], &builtin, "halves").unwrap();
        let r = zone_rects(
            halves,
            A,
            &Gaps {
                inner: 10,
                outer: 20,
            },
        );
        assert_eq!(
            r,
            vec![
                Rect {
                    x: 20,
                    y: 20,
                    w: 475,
                    h: 560
                },
                Rect {
                    x: 505,
                    y: 20,
                    w: 475,
                    h: 560
                }
            ]
        );
    }

    #[test]
    fn builtins_present() {
        let names: Vec<String> = builtin_layouts().into_iter().map(|l| l.name).collect();
        assert_eq!(names, ["halves", "thirds", "two-thirds-left", "grid-2x2"]);
    }

    #[test]
    fn user_layout_overrides_builtin() {
        let user = [ZoneLayout {
            name: "halves".into(),
            zones: vec![[0.0, 0.0, 100.0, 100.0]],
        }];
        let builtin = builtin_layouts();
        assert_eq!(
            find_layout(&user, &builtin, "halves").unwrap().zones.len(),
            1
        );
        assert!(find_layout(&user, &builtin, "nope").is_none());
    }

    #[test]
    fn builtin_name_valid_in_config() {
        assert!(crate::config::parse(r#"{ "manual": { "profiles": [{ "name": "default", "monitors": { "2": "thirds" } }] } }"#).is_ok());
        assert!(crate::config::parse(r#"{ "manual": { "profiles": [{ "name": "default", "monitors": { "1": "nope" } }] } }"#).is_err());
    }
}
