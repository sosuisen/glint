use regex::Regex;
use toml::Value;

/// Decides which windows get a border, from `enabled_windows` or `ignored_windows`.
/// Only one of the two lists is in use, so the type keeps only one.
pub enum WindowFilter {
    /// Only windows that match one of these patterns get a border.
    Enabled(Vec<Regex>),
    /// Windows that match one of these patterns get no border.
    Ignored(Vec<Regex>),
}

impl WindowFilter {
    /// `enabled_windows` wins when it has any entry. Then `ignored_windows` is not read.
    /// The entry count decides this before the patterns are compiled.
    /// So a list of only invalid patterns still turns the borders off, and the user sees the mistake.
    pub fn from_config(config: &Value) -> Self {
        let enabled = patterns(config, "enabled_windows");
        if !enabled.is_empty() {
            WindowFilter::Enabled(compile(&enabled))
        } else {
            WindowFilter::Ignored(compile(&patterns(config, "ignored_windows")))
        }
    }

    /// `window_info` is the window title and class, joined by a space.
    pub fn shows_border(&self, window_info: &str) -> bool {
        match self {
            WindowFilter::Enabled(res) => res.iter().any(|re| re.is_match(window_info)),
            WindowFilter::Ignored(res) => !res.iter().any(|re| re.is_match(window_info)),
        }
    }
}

impl Default for WindowFilter {
    fn default() -> Self {
        WindowFilter::Ignored(Vec::new())
    }
}

fn patterns<'a>(config: &'a Value, key: &str) -> Vec<&'a str> {
    config
        .get(key)
        .and_then(|v| v.as_array())
        .map(|items| items.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default()
}

/// Invalid patterns are skipped, so one typo does not throw away the whole list.
fn compile(patterns: &[&str]) -> Vec<Regex> {
    patterns.iter().filter_map(|p| Regex::new(p).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter(toml: &str) -> WindowFilter {
        WindowFilter::from_config(&toml.parse::<Value>().unwrap())
    }

    // どちらの設定もなければ、すべてのウィンドウに枠が表示される。
    #[test]
    fn shows_border_on_every_window_without_either_list() {
        let f = filter("");

        assert!(f.shows_border("Notepad Notepad"));
    }

    // ignored_windowsのパターンに合うウィンドウには、枠が表示されない。
    #[test]
    fn hides_border_on_windows_matching_ignored_windows() {
        let f = filter(r#"ignored_windows = ["^Settings"]"#);

        assert!(!f.shows_border("Settings ApplicationFrameWindow"));
        assert!(f.shows_border("Notepad Notepad"));
    }

    // enabled_windowsのパターンに合うウィンドウにだけ、枠が表示される。
    #[test]
    fn shows_border_only_on_windows_matching_enabled_windows() {
        let f = filter(r#"enabled_windows = ["Code$", "^Notepad"]"#);

        assert!(f.shows_border("main.rs - glint - Visual Studio Code"));
        assert!(f.shows_border("Notepad Notepad"));
        assert!(!f.shows_border("Settings ApplicationFrameWindow"));
    }

    // enabled_windowsが空でなければ、ignored_windowsは無視される。
    #[test]
    fn ignores_ignored_windows_when_enabled_windows_has_entries() {
        let f = filter(
            r#"
            enabled_windows = ["^Notepad"]
            ignored_windows = ["^Notepad"]
            "#,
        );

        assert!(f.shows_border("Notepad Notepad"));
    }

    // enabled_windowsが空の配列なら、ignored_windowsが使われる。
    #[test]
    fn uses_ignored_windows_when_enabled_windows_is_empty() {
        let f = filter(
            r#"
            enabled_windows = []
            ignored_windows = ["^Settings"]
            "#,
        );

        assert!(!f.shows_border("Settings ApplicationFrameWindow"));
        assert!(f.shows_border("Notepad Notepad"));
    }

    // 正規表現として誤ったパターンは読み飛ばされ、ほかのパターンは使われる。
    #[test]
    fn skips_invalid_patterns_and_keeps_the_others() {
        let f = filter(r#"enabled_windows = ["(", "^Notepad"]"#);

        assert!(f.shows_border("Notepad Notepad"));
        assert!(!f.shows_border("Settings ApplicationFrameWindow"));
    }

    // enabled_windowsが誤ったパターンだけでも、ignored_windowsには戻らず、どこにも枠は表示されない。
    #[test]
    fn shows_no_border_when_enabled_windows_has_only_invalid_patterns() {
        let f = filter(r#"enabled_windows = ["("]"#);

        assert!(!f.shows_border("Notepad Notepad"));
    }
}
