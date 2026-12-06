use crate::config::{Language, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    Mode(Mode),
    Pause,
    Resume,
    Retile,
    OpenConfig,
    OpenLogs,
    Quit,
    Paused,
    ConfigError,
}

pub fn turkish(lang: Language) -> bool {
    match lang {
        Language::Tr => true,
        Language::En => false,
        Language::Auto => {
            // LANG_TURKISH is 0x1f in the low 10 bits of the UI language id.
            let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            id & 0x3ff == 0x1f
        }
    }
}

pub fn text(tr: bool, t: Text) -> &'static str {
    match (t, tr) {
        (Text::Mode(Mode::Auto), false) => "Mode: auto",
        (Text::Mode(Mode::Auto), true) => "Mod: auto",
        (Text::Mode(Mode::Manual), false) => "Mode: manual",
        (Text::Mode(Mode::Manual), true) => "Mod: manual",
        (Text::Pause, false) => "Pause",
        (Text::Pause, true) => "Duraklat",
        (Text::Resume, false) => "Resume",
        (Text::Resume, true) => "Devam et",
        (Text::Retile, false) => "Retile",
        (Text::Retile, true) => "Yeniden döşe",
        (Text::OpenConfig, false) => "Open config",
        (Text::OpenConfig, true) => "Config'i aç",
        (Text::OpenLogs, false) => "Open log folder",
        (Text::OpenLogs, true) => "Log klasörünü aç",
        (Text::Quit, false) => "Quit Tile",
        (Text::Quit, true) => "Tile'dan çık",
        (Text::Paused, false) => "paused",
        (Text::Paused, true) => "duraklatıldı",
        (Text::ConfigError, false) => "Tile: config error",
        (Text::ConfigError, true) => "Tile: config hatası",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_and_turkish() {
        assert_eq!(text(false, Text::Pause), "Pause");
        assert_eq!(text(true, Text::Pause), "Duraklat");
        assert_eq!(text(true, Text::Mode(Mode::Manual)), "Mod: manual");
        assert!(turkish(Language::Tr) && !turkish(Language::En));
    }
}
