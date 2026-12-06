use std::collections::BTreeMap;

use crate::layout::Dir;

pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const SHIFT: u8 = 4;
pub const WIN: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Chord {
    pub mods: u8,
    pub vk: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Focus(Dir),
    Move(Dir),
    Resize(Dir),
    ToggleFloat,
    Fullscreen,
    Zone(u8),
    ProfileNext,
    Retile,
    Pause,
    Reload,
}

fn key_code(name: &str) -> Option<u16> {
    let named = match name {
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "space" => 0x20,
        "enter" => 0x0D,
        "escape" => 0x1B,
        "tab" => 0x09,
        "backspace" => 0x08,
        _ => 0,
    };
    if named != 0 {
        return Some(named);
    }
    if let [c] = name.as_bytes()
        && c.is_ascii_alphanumeric()
    {
        return Some(c.to_ascii_uppercase() as u16);
    }
    let n: u16 = name.strip_prefix('f')?.parse().ok()?;
    (1..=24).contains(&n).then_some(0x70 + n - 1)
}

pub fn parse_chord(s: &str) -> Result<Chord, String> {
    let lower = s.to_ascii_lowercase();
    let mut parts: Vec<&str> = lower.split('+').map(str::trim).collect();
    let key = parts.pop().unwrap_or_default();
    let mut mods = 0;
    for m in parts {
        mods |= match m {
            "win" => WIN,
            "ctrl" => CTRL,
            "alt" => ALT,
            "shift" => SHIFT,
            _ => {
                return Err(format!(
                    "\"{s}\": unknown modifier \"{m}\" (use win, ctrl, alt, shift)"
                ));
            }
        };
    }
    if mods == 0 {
        return Err(format!(
            "\"{s}\": a shortcut needs at least one of win, ctrl, alt, shift"
        ));
    }
    let vk = key_code(key).ok_or_else(|| format!("\"{s}\": unknown key \"{key}\""))?;
    Ok(Chord { mods, vk })
}

pub fn parse_action(s: &str) -> Result<Option<Action>, String> {
    let lower = s.to_ascii_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let dir = |w: &str| match w {
        "left" => Ok(Dir::Left),
        "right" => Ok(Dir::Right),
        "up" => Ok(Dir::Up),
        "down" => Ok(Dir::Down),
        _ => Err(format!(
            "\"{s}\": direction must be left, right, up or down"
        )),
    };
    let action = match words.as_slice() {
        ["none"] => return Ok(None),
        ["focus", d] => Action::Focus(dir(d)?),
        ["move", d] => Action::Move(dir(d)?),
        ["resize", d] => Action::Resize(dir(d)?),
        ["toggle", "float"] => Action::ToggleFloat,
        ["fullscreen"] => Action::Fullscreen,
        ["zone", n] => match n.parse::<u8>() {
            Ok(n @ 1..=9) => Action::Zone(n),
            _ => return Err(format!("\"{s}\": zone must be 1 to 9")),
        },
        ["profile", "next"] => Action::ProfileNext,
        ["retile"] => Action::Retile,
        ["pause"] => Action::Pause,
        ["reload"] => Action::Reload,
        _ => return Err(format!("\"{s}\": unknown action")),
    };
    Ok(Some(action))
}

pub fn parse_binding(chord: &str, action: &str) -> Result<Option<(Chord, Action)>, String> {
    let chord = parse_chord(chord)?;
    Ok(parse_action(action)?.map(|a| (chord, a)))
}

pub fn default_keys() -> BTreeMap<String, String> {
    let mut k = BTreeMap::new();
    for d in ["left", "right", "up", "down"] {
        k.insert(format!("win+{d}"), format!("focus {d}"));
        k.insert(format!("win+shift+{d}"), format!("move {d}"));
        k.insert(format!("win+alt+{d}"), format!("resize {d}"));
    }
    for n in 1..=9 {
        k.insert(format!("win+alt+{n}"), format!("zone {n}"));
    }
    for (chord, action) in [
        ("win+alt+space", "toggle float"),
        ("win+shift+f", "fullscreen"),
        ("win+alt+p", "profile next"),
        ("win+alt+t", "retile"),
        ("win+alt+escape", "pause"),
    ] {
        k.insert(chord.into(), action.into());
    }
    k
}

/// Shortcuts Windows or the other aea tools rely on; Tile never takes them by default.
pub fn protected() -> Vec<Chord> {
    let mut list: Vec<&str> = vec![
        "win+ctrl+left",
        "win+ctrl+right",
        "win+shift+space",
        "win+alt+r",
        "win+alt+g",
        "win+alt+b",
        "win+alt+k",
        "win+alt+d",
        "win+f",
        "win+shift+c",
        "win+shift+d",
        "ctrl+shift+v",
    ];
    let digits: Vec<String> = (1..=9).map(|n| format!("win+{n}")).collect();
    list.extend(digits.iter().map(String::as_str));
    list.iter().filter_map(|s| parse_chord(s).ok()).collect()
}

/// Bindings ready for the hook, plus warnings for duplicates and protected shortcuts.
pub fn keymap(keys: &BTreeMap<String, String>) -> (Vec<(Chord, Action)>, Vec<String>) {
    let protected = protected();
    let mut map: Vec<(Chord, Action)> = Vec::new();
    let mut warnings = Vec::new();
    for (chord, action) in keys {
        match parse_binding(chord, action) {
            Ok(Some((c, a))) => {
                if map.iter().any(|(m, _)| *m == c) {
                    warnings.push(format!(
                        "\"{chord}\" is bound more than once; the first one wins"
                    ));
                    continue;
                }
                if protected.contains(&c) {
                    warnings.push(format!("\"{chord}\" overrides a Windows or aea shortcut"));
                }
                map.push((c, a));
            }
            Ok(None) => {}
            Err(e) => warnings.push(e),
        }
    }
    (map, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chord_parsing() {
        assert_eq!(
            parse_chord("Win+Shift+Left").unwrap(),
            Chord {
                mods: WIN | SHIFT,
                vk: 0x25
            }
        );
        assert_eq!(
            parse_chord("win+alt+1").unwrap(),
            Chord {
                mods: WIN | ALT,
                vk: 0x31
            }
        );
        assert_eq!(
            parse_chord("ctrl+alt+f12").unwrap(),
            Chord {
                mods: CTRL | ALT,
                vk: 0x7B
            }
        );
        assert!(parse_chord("left").is_err());
        assert!(parse_chord("win+nope").is_err());
    }

    #[test]
    fn action_parsing() {
        assert_eq!(
            parse_action("resize up").unwrap(),
            Some(Action::Resize(Dir::Up))
        );
        assert_eq!(parse_action("zone 9").unwrap(), Some(Action::Zone(9)));
        assert_eq!(
            parse_action("toggle float").unwrap(),
            Some(Action::ToggleFloat)
        );
        assert_eq!(parse_action("none").unwrap(), None);
        assert!(parse_action("zone 0").is_err());
        assert!(parse_action("focus sideways").is_err());
    }

    #[test]
    fn default_keys_avoid_protected() {
        let (map, warnings) = keymap(&default_keys());
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(map.iter().all(|(c, _)| !protected().contains(c)));
        assert_eq!(map.len(), 12 + 1 + 1 + 9 + 3);
    }

    #[test]
    fn duplicate_spelling_warns() {
        let k = BTreeMap::from([
            ("win+shift+x".to_string(), "retile".to_string()),
            ("shift+win+x".to_string(), "pause".to_string()),
        ]);
        assert_eq!(keymap(&k).1.len(), 1);
    }

    #[test]
    fn none_disables_binding() {
        let k = BTreeMap::from([("win+shift+x".to_string(), "none".to_string())]);
        assert!(keymap(&k).0.is_empty());
    }

    #[test]
    fn bad_binding_rejected_by_config() {
        assert!(crate::config::parse(r#"{ "keys": { "win+q": "explode" } }"#).is_err());
    }

    #[test]
    fn config_default_has_default_keys() {
        assert_eq!(crate::config::Config::default().keys, default_keys());
    }
}
