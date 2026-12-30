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

/// Portable: everything lives in a `data` folder beside the executable.
/// Nothing is installed and nothing is written elsewhere.
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("VOICETYPE_DATA_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
}

pub fn config_dir() -> PathBuf {
    data_dir()
}

pub fn models_dir() -> PathBuf {
    data_dir().join("models")
}

/// One-time migration from the old installed build (AppData) into the
/// portable folder, so downloaded languages are not lost.
fn migrate_old_install() {
    let new_cfg = config_path();
    if !new_cfg.exists() {
        if let Some(old) = dirs::config_dir().map(|d| d.join("VoiceType").join("config.json")) {
            if old.exists() {
                let _ = std::fs::create_dir_all(data_dir());
                let _ = std::fs::copy(&old, &new_cfg);
            }
        }
    }
    let new_models = models_dir();
    let empty = std::fs::read_dir(&new_models)
        .map(|mut d| d.next().is_none())
        .unwrap_or(true);
    if empty {
        if let Some(old) = dirs::data_local_dir().map(|d| d.join("VoiceType").join("models")) {
            if let Ok(entries) = std::fs::read_dir(&old) {
                let _ = std::fs::create_dir_all(&new_models);
                for e in entries.flatten() {
                    let _ = std::fs::copy(e.path(), new_models.join(e.file_name()));
                }
            }
        }
    }
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

impl Config {
    pub fn load() -> Config {
        migrate_old_install();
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
