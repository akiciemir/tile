use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub mode: Mode,
    pub language: Language,
    pub gaps: Gaps,
    pub auto: AutoCfg,
    pub manual: ManualCfg,
    pub border: BorderCfg,
    pub opacity: OpacityCfg,
    pub rules: Vec<Rule>,
    pub keys: BTreeMap<String, String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Auto,
    Manual,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Auto,
    En,
    Tr,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LayoutKind {
    #[default]
    Dwindle,
    Master,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Corners {
    #[default]
    Default,
    Round,
    Small,
    Square,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Gaps {
    pub inner: i32,
    pub outer: i32,
}

impl Default for Gaps {
    fn default() -> Self {
        Gaps { inner: 8, outer: 8 }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AutoCfg {
    pub layout: LayoutKind,
    pub split_ratio: f32,
    pub master_ratio: f32,
    pub master_count: usize,
    pub resize_step: f32,
    pub drag_to_swap: bool,
}

impl Default for AutoCfg {
    fn default() -> Self {
        AutoCfg {
            layout: LayoutKind::Dwindle,
            split_ratio: 0.5,
            master_ratio: 0.55,
            master_count: 1,
            resize_step: 0.05,
            drag_to_swap: true,
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ManualCfg {
    pub profile: String,
    pub resize_step_px: i32,
    pub layouts: Vec<ZoneLayout>,
    pub profiles: Vec<Profile>,
}

impl Default for ManualCfg {
    fn default() -> Self {
        ManualCfg {
            profile: "default".into(),
            resize_step_px: 50,
            layouts: Vec::new(),
            profiles: vec![Profile {
                name: "default".into(),
                monitors: BTreeMap::from([("1".into(), "halves".into())]),
                apps: Vec::new(),
            }],
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ZoneLayout {
    pub name: String,
    pub zones: Vec<[f32; 4]>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub monitors: BTreeMap<String, String>,
    #[serde(default)]
    pub apps: Vec<AppZone>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AppZone {
    pub exe: String,
    pub monitor: usize,
    pub zone: usize,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BorderCfg {
    pub enabled: bool,
    pub active_color: Color,
    pub inactive_color: Color,
    pub floating_color: Color,
    pub corners: Corners,
}

impl Default for BorderCfg {
    fn default() -> Self {
        BorderCfg {
            enabled: true,
            active_color: Color::Rgb(0x89, 0xb4, 0xfa),
            inactive_color: Color::Default,
            floating_color: Color::Default,
            corners: Corners::Default,
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct OpacityCfg {
    pub active: f32,
    pub inactive: f32,
    pub floating: f32,
    pub exclude: Vec<String>,
}

impl Default for OpacityCfg {
    fn default() -> Self {
        OpacityCfg {
            active: 1.0,
            inactive: 1.0,
            floating: 1.0,
            exclude: Vec::new(),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<RuleAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monitor: Option<usize>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Tile,
    Float,
    Ignore,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(try_from = "String", into = "String")]
pub enum Color {
    Default,
    None,
    Rgb(u8, u8, u8),
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let bad = || format!("invalid color \"{s}\": use \"#RRGGBB\", \"default\" or \"none\"");
        match s.to_ascii_lowercase().as_str() {
            "default" => Ok(Color::Default),
            "none" => Ok(Color::None),
            hex => {
                let hex = hex
                    .strip_prefix('#')
                    .filter(|h| h.len() == 6)
                    .ok_or_else(bad)?;
                let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad());
                Ok(Color::Rgb(byte(0)?, byte(2)?, byte(4)?))
            }
        }
    }
}

impl From<Color> for String {
    fn from(c: Color) -> String {
        match c {
            Color::Default => "default".into(),
            Color::None => "none".into(),
            Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            mode: Mode::Auto,
            language: Language::Auto,
            gaps: Gaps::default(),
            auto: AutoCfg::default(),
            manual: ManualCfg::default(),
            border: BorderCfg::default(),
            opacity: OpacityCfg::default(),
            rules: Vec::new(),
            keys: crate::keys::default_keys(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfigError {
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub message: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.column) {
            (Some(l), Some(c)) => write!(f, "line {l}, column {c}: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

pub fn parse(text: &str) -> Result<Config, ConfigError> {
    // Editors such as PowerShell 5 save UTF-8 with a byte order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let config: Config = serde_json::from_str(text).map_err(|e| ConfigError {
        line: Some(e.line()),
        column: Some(e.column()),
        // serde_json appends " at line L column C"; Display already leads with the position.
        message: e
            .to_string()
            .rsplit_once(" at line ")
            .map_or_else(|| e.to_string(), |(m, _)| m.to_string()),
    })?;
    validate(&config).map_err(|message| ConfigError {
        line: None,
        column: None,
        message,
    })?;
    Ok(config)
}

pub fn default_json() -> String {
    serde_json::to_string_pretty(&Config::default()).expect("default config serializes")
}

pub fn config_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").unwrap_or_else(|| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("aea")
        .join(".tile")
}

pub fn load_or_create(path: &Path) -> Result<Config, ConfigError> {
    let io = |e: std::io::Error| ConfigError {
        line: None,
        column: None,
        message: format!("{}: {e}", path.display()),
    };
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(path, default_json()).map_err(io)?;
        return Ok(Config::default());
    }
    parse(&std::fs::read_to_string(path).map_err(io)?)
}

fn check<T: PartialOrd + fmt::Display>(path: &str, v: T, min: T, max: T) -> Result<(), String> {
    if v < min || v > max {
        return Err(format!("{path} is {v}, must be between {min} and {max}"));
    }
    Ok(())
}

fn validate(c: &Config) -> Result<(), String> {
    check("gaps.inner", c.gaps.inner, 0, 200)?;
    check("gaps.outer", c.gaps.outer, 0, 200)?;
    check("auto.split_ratio", c.auto.split_ratio, 0.1, 0.9)?;
    check("auto.master_ratio", c.auto.master_ratio, 0.1, 0.9)?;
    check("auto.resize_step", c.auto.resize_step, 0.01, 0.5)?;
    check("auto.master_count", c.auto.master_count, 1, 32)?;
    check("manual.resize_step_px", c.manual.resize_step_px, 1, 1000)?;
    check("opacity.active", c.opacity.active, 0.1, 1.0)?;
    check("opacity.inactive", c.opacity.inactive, 0.1, 1.0)?;
    check("opacity.floating", c.opacity.floating, 0.1, 1.0)?;

    for l in &c.manual.layouts {
        if l.zones.is_empty() {
            return Err(format!("manual.layouts \"{}\" has no zones", l.name));
        }
        for [x, y, w, h] in &l.zones {
            // Small slack so thirds like 33.333 + 33.334 + 33.333 still fit.
            let fits = |a: f32, b: f32| a >= 0.0 && b > 0.0 && a + b <= 100.01;
            if !fits(*x, *w) || !fits(*y, *h) {
                return Err(format!(
                    "manual.layouts \"{}\": zone [{x}, {y}, {w}, {h}] must stay inside 0-100 with width and height above 0",
                    l.name
                ));
            }
        }
    }

    if !c.manual.profiles.iter().any(|p| p.name == c.manual.profile) {
        return Err(format!(
            "manual.profile \"{}\" does not match any manual.profiles name",
            c.manual.profile
        ));
    }
    let builtin = crate::layout::zones::builtin_layouts();
    for p in &c.manual.profiles {
        for (key, layout) in &p.monitors {
            if key.parse::<usize>().map_or(true, |n| n == 0) {
                return Err(format!(
                    "manual.profiles \"{}\": monitor \"{key}\" must be a number from 1",
                    p.name
                ));
            }
            if crate::layout::zones::find_layout(&c.manual.layouts, &builtin, layout).is_none() {
                return Err(format!(
                    "manual.profiles \"{}\": layout \"{layout}\" is neither in manual.layouts nor built in",
                    p.name
                ));
            }
        }
        if p.apps.iter().any(|a| a.monitor == 0 || a.zone == 0) {
            return Err(format!(
                "manual.profiles \"{}\": apps monitor and zone start from 1",
                p.name
            ));
        }
    }

    for (chord, action) in &c.keys {
        crate::keys::parse_binding(chord, action).map_err(|e| format!("keys: {e}"))?;
    }

    for (i, r) in c.rules.iter().enumerate() {
        if r.exe.is_none() && r.class.is_none() && r.title.is_none() {
            return Err(format!(
                "rules[{i}] needs at least one of exe, class, title"
            ));
        }
        if r.monitor == Some(0) {
            return Err(format!("rules[{i}].monitor starts from 1"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_roundtrips() {
        assert_eq!(parse(&default_json()).unwrap(), Config::default());
    }

    #[test]
    fn missing_keys_take_defaults() {
        let c = parse(r#"{ "gaps": { "inner": 4 } }"#).unwrap();
        assert_eq!((c.gaps.inner, c.gaps.outer), (4, 8));
    }

    #[test]
    fn parse_reports_line_and_column() {
        let e = parse("{\n  \"mode\": \"tiled\"\n}").unwrap_err();
        assert_eq!(e.line, Some(2));
        assert!(e.column.is_some());
        assert!(!e.message.contains("at line"), "{}", e.message);
    }

    #[test]
    fn unknown_key_is_error() {
        assert!(parse(r#"{ "gapz": {} }"#).is_err());
    }

    #[test]
    fn color_forms() {
        assert_eq!(
            Color::try_from("#89B4FA".to_string()).unwrap(),
            Color::Rgb(0x89, 0xb4, 0xfa)
        );
        assert_eq!(Color::try_from("none".to_string()).unwrap(), Color::None);
        assert!(Color::try_from("blue".to_string()).is_err());
    }

    #[test]
    fn ranges_checked() {
        let e = parse(r#"{ "auto": { "split_ratio": 0.95 } }"#).unwrap_err();
        assert!(e.message.contains("auto.split_ratio"));
        assert!(parse(r#"{ "opacity": { "inactive": 0.0 } }"#).is_err());
    }

    #[test]
    fn zone_bounds_checked() {
        assert!(
            parse(r#"{ "manual": { "layouts": [{ "name": "x", "zones": [[50, 0, 60, 100]] }] } }"#)
                .is_err()
        );
    }

    #[test]
    fn profile_must_exist() {
        assert!(parse(r#"{ "manual": { "profile": "nope" } }"#).is_err());
    }

    #[test]
    fn utf8_bom_is_accepted() {
        assert!(parse("\u{feff}{ \"mode\": \"manual\" }").is_ok());
    }

    #[test]
    fn load_or_create_writes_default() {
        let dir = std::env::temp_dir().join(format!("tile-test-{}", std::process::id()));
        let path = dir.join("config.json");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_or_create(&path).unwrap(), Config::default());
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn readme_documents_every_key() {
        fn paths(prefix: &str, v: &serde_json::Value, out: &mut Vec<String>) {
            if let serde_json::Value::Object(m) = v {
                for (k, child) in m {
                    let p = if prefix.is_empty() {
                        k.clone()
                    } else {
                        format!("{prefix}.{k}")
                    };
                    out.push(p.clone());
                    if p != "keys" {
                        paths(&p, child, out);
                    }
                }
            }
        }
        let v: serde_json::Value = serde_json::from_str(&default_json()).unwrap();
        let mut all = Vec::new();
        paths("", &v, &mut all);
        for (name, readme) in [
            ("README.md", include_str!("../README.md")),
            ("README.tr.md", include_str!("../README.tr.md")),
        ] {
            for p in &all {
                assert!(readme.contains(&format!("`{p}`")), "{name} misses `{p}`");
            }
        }
    }
}
