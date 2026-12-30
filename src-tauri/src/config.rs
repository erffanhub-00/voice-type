use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    /// Language codes the user enabled. Packs are never shown to the user.
    pub enabled: Vec<String>,
    /// Currently selected language code.
    pub current: String,
    /// Index into SHORTCUTS.
    pub shortcut: usize,
    pub bar_pos: Option<(f32, f32)>,
    pub start_with_windows: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: Vec::new(),
            current: String::new(),
            shortcut: 0,
            bar_pos: None,
            start_with_windows: false,
        }
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("VoiceType")
}

pub fn models_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("VoiceType")
        .join("models")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

impl Config {
    pub fn load() -> Config {
        let mut cfg: Config = std::fs::read_to_string(config_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // Drop codes that no longer exist in the catalog.
        cfg.enabled
            .retain(|c| crate::catalog::language(c).is_some());
        if !cfg.enabled.contains(&cfg.current) {
            cfg.current = cfg.enabled.first().cloned().unwrap_or_default();
        }
        cfg
    }

    pub fn save(&self) {
        let dir = config_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = dir.join("config.json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, config_path());
            }
        }
    }
}
