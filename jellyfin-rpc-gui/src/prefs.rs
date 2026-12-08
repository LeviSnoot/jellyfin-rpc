use std::{fs, path::PathBuf};

use jellyfin_rpc::config::get_config_path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn next(self) -> Self {
        match self {
            Theme::System => Theme::Light,
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Theme::System => "System",
            Theme::Light => "Light",
            Theme::Dark => "Dark",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

fn prefs_path() -> Option<PathBuf> {
    get_config_path()
        .ok()
        .map(|p| PathBuf::from(p).with_file_name("gui-prefs.json"))
}

pub fn load_theme() -> Theme {
    prefs_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("theme")?.as_str().map(str::to_owned))
        .map(|s| match s.as_str() {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => Theme::System,
        })
        .unwrap_or(Theme::System)
}

pub fn save_theme(theme: Theme) {
    if let Some(p) = prefs_path() {
        let _ = fs::write(p, format!("{{\"theme\":\"{}\"}}", theme.name()));
    }
}
