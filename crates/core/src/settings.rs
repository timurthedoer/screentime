use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Ru,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    /// Follow the Windows appearance setting.
    #[default]
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekStart {
    /// Monday in Russian, Sunday in English.
    #[default]
    Auto,
    Monday,
    Sunday,
}

/// Missing fields fall back to their defaults, so later versions can add
/// settings without a migration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The user's own language. Also the translation language in later stages.
    pub language: Language,
    pub week_start: WeekStart,
    pub idle_minutes: u32,
    pub count_video: bool,
    pub reduce_motion: bool,
    pub welcome_done: bool,
    pub tray_hint_shown: bool,
    pub theme: Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            week_start: WeekStart::default(),
            idle_minutes: 2,
            count_video: true,
            reduce_motion: false,
            welcome_done: false,
            tray_hint_shown: false,
            theme: Theme::default(),
        }
    }
}
