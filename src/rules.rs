use crate::config::Rule;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowInfo {
    pub exe: String,
    pub class: String,
    pub title: String,
}

pub fn find<'a>(rules: &'a [Rule], info: &WindowInfo) -> Option<&'a Rule> {
    let same = |want: &Option<String>, have: &str| {
        want.as_deref().is_none_or(|w| w.eq_ignore_ascii_case(have))
    };
    rules.iter().find(|r| {
        same(&r.exe, &info.exe)
            && same(&r.class, &info.class)
            && r.title
                .as_deref()
                .is_none_or(|t| info.title.to_lowercase().contains(&t.to_lowercase()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(exe: &str, class: &str, title: &str) -> WindowInfo {
        WindowInfo {
            exe: exe.into(),
            class: class.into(),
            title: title.into(),
        }
    }

    fn rule(exe: Option<&str>, class: Option<&str>, title: Option<&str>) -> Rule {
        Rule {
            exe: exe.map(Into::into),
            class: class.map(Into::into),
            title: title.map(Into::into),
            ..Rule::default()
        }
    }

    #[test]
    fn exe_match_is_case_insensitive() {
        let rules = [rule(Some("Steam.EXE"), None, None)];
        assert_eq!(
            find(&rules, &info("steam.exe", "x", "Steam")),
            Some(&rules[0])
        );
        assert_eq!(
            find(&rules, &info("steamwebhelper.exe", "x", "Steam")),
            None
        );
    }

    #[test]
    fn title_is_substring() {
        let rules = [rule(None, None, Some("picture"))];
        assert_eq!(
            find(&rules, &info("a.exe", "x", "Picture-in-picture")),
            Some(&rules[0])
        );
    }

    #[test]
    fn all_given_fields_must_match() {
        let rules = [rule(Some("code.exe"), Some("Chrome_WidgetWin_1"), None)];
        assert_eq!(find(&rules, &info("code.exe", "Other", "t")), None);
        assert_eq!(
            find(&rules, &info("code.exe", "chrome_widgetwin_1", "t")),
            Some(&rules[0])
        );
    }

    #[test]
    fn first_match_wins() {
        let rules = [rule(Some("a.exe"), None, None), rule(None, None, Some("t"))];
        assert_eq!(find(&rules, &info("a.exe", "x", "t")), Some(&rules[0]));
    }
}
