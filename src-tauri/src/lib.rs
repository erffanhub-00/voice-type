mod catalog;
mod config;
mod download;
mod engine;
mod typing;
mod update;

use config::Config;
use download::DownloadEvent;
use engine::{Command, Engine, EngineEvent};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub const SHORTCUTS: &[&str] = &[
    "ctrl+alt+space",
    "ctrl+alt+v",
    "ctrl+shift+space",
    "alt+shift+v",
];

pub struct AppState {
    config: Mutex<Config>,
    engine: Engine,
    listening: AtomicBool,
    target: Mutex<isize>,
    held_text: Mutex<String>,
    downloads: Mutex<Downloads>,
    shortcut_error: Mutex<Option<String>>,
    watch: Mutex<Option<typing::TakeoverWatch>>,
    tray_bar_toggle: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    /// Last foreground window that was not ours: where the user was
    /// writing before they reached for the bar.
    last_external: Mutex<isize>,
}

/// The download queue: one active download, the rest waiting in order.
/// The user can queue several languages and walk away; each installs
/// and enables itself when its turn comes.
#[derive(Default)]
pub struct Downloads {
    active: Option<String>,
    queued: VecDeque<String>,
    progress: HashMap<String, f32>,
    cancel: Arc<AtomicBool>,
}

impl Downloads {
    fn status(&self, code: &str) -> Option<(&'static str, usize)> {
        if self.active.as_deref() == Some(code) {
            return Some(("downloading", 0));
        }
        self.queued
            .iter()
            .position(|c| c == code)
            .map(|i| ("queued", i + 1))
    }
    fn contains(&self, code: &str) -> bool {
        self.status(code).is_some()
    }
    fn finish(&mut self, code: &str) {
        if self.active.as_deref() == Some(code) {
            self.active = None;
        }
        self.queued.retain(|c| c != code);
        self.progress.remove(code);
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct StateView {
    enabled: Vec<String>,
    current: String,
    current_name: String,
    listening: bool,
    shortcut: usize,
    shortcuts: Vec<String>,
    shortcut_error: Option<String>,
    start_with_windows: bool,
    version: String,
    held_text: String,
}

fn state_view(state: &AppState) -> StateView {
    let cfg = state.config.lock().unwrap();
    StateView {
        current_name: catalog::language(&cfg.current)
            .map(|l| l.name.to_string())
            .unwrap_or_default(),
        enabled: cfg.enabled.clone(),
        current: cfg.current.clone(),
        listening: state.listening.load(Ordering::SeqCst),
        shortcut: cfg.shortcut,
        shortcuts: SHORTCUTS.iter().map(|s| s.to_string()).collect(),
        shortcut_error: state.shortcut_error.lock().unwrap().clone(),
        start_with_windows: cfg.start_with_windows,
        version: env!("CARGO_PKG_VERSION").to_string(),
        held_text: state.held_text.lock().unwrap().clone(),
    }
}

fn emit_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    let _ = app.emit("state", state_view(&state));
}

fn notice(app: &AppHandle, message: &str) {
    let _ = app.emit("notice", message.to_string());
}

fn open_settings(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// Show or hide the floating bar. The app keeps running in the tray
/// either way; the tray menu's checkmark always matches the bar.
fn set_bar_visible(app: &AppHandle, visible: bool) {
    if let Some(win) = app.get_webview_window("bar") {
        let already = win.is_visible().unwrap_or(false);
        if visible && !already {
            // Never win.show(): it activates the bar and steals the
            // typing cursor from the user's text field.
            match win.hwnd() {
                Ok(hwnd) => typing::show_no_activate(hwnd.0 as isize),
                Err(_) => {
                    let _ = win.show();
                }
            }
        } else if !visible && already {
            match win.hwnd() {
                Ok(hwnd) => typing::hide_window(hwnd.0 as isize),
                Err(_) => {
                    let _ = win.hide();
                }
            }
        }
    }
    let item = app
        .state::<AppState>()
        .tray_bar_toggle
        .lock()
        .unwrap()
        .clone();
    if let Some(item) = item {
        let _ = item.set_checked(visible);
    }
}

fn toggle_dictation(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.listening.load(Ordering::SeqCst) {
        let _ = state.engine.commands.send(Command::Stop);
        return;
    }
    let (current, has_language) = {
        let cfg = state.config.lock().unwrap();
        (cfg.current.clone(), !cfg.enabled.is_empty())
    };
    if !has_language || current.is_empty() {
        open_settings(app);
        notice(app, "Download a language first");
        return;
    }
    if !download::language_ready(&current) {
        open_settings(app);
        notice(app, "This language is still downloading");
        return;
    }
    let mut fg = typing::foreground();
    let own_window = ["bar", "settings"].iter().any(|label| {
        app.get_webview_window(label)
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as isize)
            == Some(fg)
    });
    if own_window {
        // Clicking the bar can still pull focus to it on some systems.
        // The user was writing somewhere a moment ago; go back there
        // instead of scolding them.
        fg = *state.last_external.lock().unwrap();
        if !typing::is_window(fg) {
            notice(app, "Click where you want to write first");
            return;
        }
        typing::focus_window(fg);
    }
    set_bar_visible(app, true);
    *state.target.lock().unwrap() = fg;
    state.held_text.lock().unwrap().clear();
    state.listening.store(true, Ordering::SeqCst);
    *state.watch.lock().unwrap() = Some(typing::TakeoverWatch::start());
    spawn_takeover_poll(app.clone());
    let _ = state.engine.commands.send(Command::Start { code: current });
    set_tray_listening(app, true);
    emit_state(app);
}

/// While dictating, stop if the user types, clicks elsewhere, or the
/// foreground app changes. Final text is never revised after typing.
fn spawn_takeover_poll(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(120));
        let state = app.state::<AppState>();
        if !state.listening.load(Ordering::SeqCst) {
            break;
        }
        let took_over = state
            .watch
            .lock()
            .unwrap()
            .as_ref()
            .map(|w| w.took_over())
            .unwrap_or(false);
        let target = *state.target.lock().unwrap();
        let fg = typing::foreground();
        let bar = app
            .get_webview_window("bar")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as isize)
            .unwrap_or(0);
        if took_over || (target != 0 && fg != target && fg != bar) {
            let _ = state.engine.commands.send(Command::Stop);
            break;
        }
    });
}

fn set_tray_listening(app: &AppHandle, listening: bool) {
    if let Some(tray) = app.tray_by_id("main") {
        let bytes: &[u8] = if listening {
            include_bytes!("../icons/tray-listening.png")
        } else {
            include_bytes!("../icons/tray.png")
        };
        if let Ok(icon) = tauri::image::Image::from_bytes(bytes) {
            let _ = tray.set_icon(Some(icon));
        }
        let _ = tray.set_tooltip(Some(if listening {
            "VoiceType — listening"
        } else {
            "VoiceType"
        }));
    }
}

/// Forward engine events: partials to the bar, commits typed once.
fn spawn_engine_pump(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_char: Option<char> = None;
        loop {
            let event = {
                let state = app.state::<AppState>();
                let rx = state.engine.events.lock().unwrap();
                rx.recv()
            };
            let Ok(event) = event else { break };
            let state = app.state::<AppState>();
            match event {
                EngineEvent::Loading => {
                    let _ = app.emit("phase", "loading");
                }
                EngineEvent::Listening => {
                    let _ = app.emit("phase", "listening");
                }
                EngineEvent::Partial(text) => {
                    let _ = app.emit("partial", text);
                }
                EngineEvent::Level(level) => {
                    let _ = app.emit("level", level);
                }
                EngineEvent::Commit(text) => {
                    let target = *state.target.lock().unwrap();
                    let fg = typing::foreground();
                    let bar = app
                        .get_webview_window("bar")
                        .and_then(|w| w.hwnd().ok())
                        .map(|h| h.0 as isize)
                        .unwrap_or(0);
                    let wrong_app = target != 0 && fg != target && fg != bar;
                    if wrong_app || typing::foreground_is_elevated() {
                        // Never type into the wrong app, never silently
                        // overwrite the clipboard. Hold it for the user.
                        let mut held = state.held_text.lock().unwrap();
                        if !held.is_empty() && !held.ends_with(' ') {
                            held.push(' ');
                        }
                        held.push_str(&text);
                        drop(held);
                        notice(&app, "Text held here — this app cannot receive typing");
                        emit_state(&app);
                    } else {
                        if fg == bar && typing::is_window(target) {
                            // Focus slipped to the bar; put the cursor
                            // back before typing, never type into the bar.
                            typing::focus_window(target);
                            std::thread::sleep(std::time::Duration::from_millis(60));
                        }
                        let needs_space = matches!(last_char, Some(c) if !c.is_whitespace())
                            && !text.starts_with(|c: char| ".,!?;:%)]}".contains(c));
                        let to_type = if needs_space {
                            format!(" {text}")
                        } else {
                            text.clone()
                        };
                        match typing::type_text(&to_type) {
                            Ok(()) => {
                                last_char = text.chars().last();
                            }
                            Err(e) => {
                                let mut held = state.held_text.lock().unwrap();
                                if !held.is_empty() && !held.ends_with(' ') {
                                    held.push(' ');
                                }
                                held.push_str(&text);
                                drop(held);
                                notice(&app, &e);
                                emit_state(&app);
                            }
                        }
                    }
                }
                EngineEvent::Stopped => {
                    state.listening.store(false, Ordering::SeqCst);
                    *state.watch.lock().unwrap() = None;
                    last_char = None;
                    set_tray_listening(&app, false);
                    let _ = app.emit("phase", "idle");
                    let _ = app.emit("partial", "");
                    emit_state(&app);
                }
                EngineEvent::Error(message) => {
                    notice(&app, &message);
                }
            }
        }
    });
}

/// One worker drains the queue in order. Cancelled-while-queued items
/// are skipped when their turn comes.
fn spawn_download_worker(
    app: AppHandle,
    queue_rx: std::sync::mpsc::Receiver<String>,
    event_tx: std::sync::mpsc::Sender<DownloadEvent>,
) {
    std::thread::spawn(move || {
        while let Ok(code) = queue_rx.recv() {
            let cancel = {
                let state = app.state::<AppState>();
                let mut downloads = state.downloads.lock().unwrap();
                if !downloads.queued.iter().any(|c| c == &code) {
                    continue; // cancelled while waiting
                }
                downloads.queued.retain(|c| c != &code);
                downloads.active = Some(code.clone());
                downloads.cancel = Arc::new(AtomicBool::new(false));
                downloads.cancel.clone()
            };
            emit_state(&app);
            let _ = app.emit(
                "download",
                serde_json::json!({ "code": code, "progress": 0.0 }),
            );
            if download::language_ready(&code) {
                // A queued sibling with the same pack already installed it.
                let _ = event_tx.send(DownloadEvent::Done { code });
            } else {
                download::download_language_blocking(&code, &event_tx, &cancel);
            }
        }
    });
}

fn spawn_download_pump(app: AppHandle, rx: std::sync::mpsc::Receiver<DownloadEvent>) {
    std::thread::spawn(move || {
        while let Ok(event) = rx.recv() {
            let state = app.state::<AppState>();
            match event {
                DownloadEvent::Progress { code, done, total } => {
                    let pct = if total > 0 {
                        done as f32 / total as f32
                    } else {
                        0.0
                    };
                    state
                        .downloads
                        .lock()
                        .unwrap()
                        .progress
                        .insert(code.clone(), pct);
                    let _ = app.emit(
                        "download",
                        serde_json::json!({ "code": code, "progress": pct }),
                    );
                }
                DownloadEvent::Done { code } => {
                    state.downloads.lock().unwrap().finish(&code);
                    {
                        let mut cfg = state.config.lock().unwrap();
                        if !cfg.enabled.contains(&code) {
                            cfg.enabled.push(code.clone());
                        }
                        if cfg.current.is_empty() {
                            cfg.current = code.clone();
                        }
                        cfg.save();
                    }
                    let _ = state
                        .engine
                        .commands
                        .send(Command::Preload { code: code.clone() });
                    let _ = app.emit(
                        "download",
                        serde_json::json!({ "code": code, "progress": 1.0, "done": true }),
                    );
                    emit_state(&app);
                }
                DownloadEvent::Cancelled { code } => {
                    state.downloads.lock().unwrap().finish(&code);
                    let _ = app.emit(
                        "download",
                        serde_json::json!({ "code": code, "cancelled": true }),
                    );
                    emit_state(&app);
                }
                DownloadEvent::Failed { code, message } => {
                    state.downloads.lock().unwrap().finish(&code);
                    let _ = app.emit(
                        "download",
                        serde_json::json!({ "code": code, "error": message }),
                    );
                    notice(&app, &message);
                }
            }
        }
    });
}

// ---------- Commands ----------

#[tauri::command]
fn get_state(state: State<AppState>) -> StateView {
    state_view(&state)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LanguageView {
    code: String,
    name: String,
    enabled: bool,
    ready: bool,
    progress: Option<f32>,
    status: Option<String>,
    queue_position: usize,
    size_mb: f32,
}

#[tauri::command]
fn list_languages(state: State<AppState>) -> Vec<LanguageView> {
    let cfg = state.config.lock().unwrap();
    let downloads = state.downloads.lock().unwrap();
    catalog::LANGUAGES
        .iter()
        .map(|lang| LanguageView {
            code: lang.code.to_string(),
            name: lang.name.to_string(),
            enabled: cfg.enabled.iter().any(|c| c == lang.code),
            ready: download::language_ready(lang.code),
            progress: downloads.progress.get(lang.code).copied(),
            status: downloads.status(lang.code).map(|(s, _)| s.to_string()),
            queue_position: downloads.status(lang.code).map(|(_, p)| p).unwrap_or(0),
            size_mb: catalog::pack(lang.pack)
                .map(|p| p.size as f32 / 1_048_576.0)
                .unwrap_or(0.0),
        })
        .collect()
}

#[tauri::command]
fn toggle(app: AppHandle) {
    toggle_dictation(&app);
}

#[tauri::command]
fn switch_language(app: AppHandle, state: State<AppState>) {
    if state.listening.load(Ordering::SeqCst) {
        return;
    }
    let next = {
        let mut cfg = state.config.lock().unwrap();
        if cfg.enabled.len() < 2 {
            return;
        }
        let idx = cfg
            .enabled
            .iter()
            .position(|c| c == &cfg.current)
            .unwrap_or(0);
        cfg.current = cfg.enabled[(idx + 1) % cfg.enabled.len()].clone();
        cfg.save();
        cfg.current.clone()
    };
    let _ = state.engine.commands.send(Command::Preload { code: next });
    emit_state(&app);
    // Hand the typing cursor back to where the user was writing.
    let last = *state.last_external.lock().unwrap();
    if typing::is_window(last) && typing::foreground() != last {
        typing::focus_window(last);
    }
}

#[tauri::command]
fn set_language_enabled(
    app: AppHandle,
    state: State<AppState>,
    code: String,
    enabled: bool,
    download_tx: State<DownloadTx>,
) {
    if enabled {
        if download::language_ready(&code) {
            // Already on disk (maybe via a shared pack): instant.
            let mut cfg = state.config.lock().unwrap();
            if !cfg.enabled.contains(&code) {
                cfg.enabled.push(code.clone());
            }
            if cfg.current.is_empty() {
                cfg.current = code.clone();
            }
            cfg.save();
            drop(cfg);
            let _ = state.engine.commands.send(Command::Preload { code });
            emit_state(&app);
        } else {
            // Queue it. Downloads run one at a time, in the order the
            // user picked them; each enables itself when installed.
            let queued = {
                let mut downloads = state.downloads.lock().unwrap();
                if downloads.contains(&code) {
                    false
                } else {
                    downloads.queued.push_back(code.clone());
                    true
                }
            };
            if queued {
                let _ = download_tx.0.send(code);
            }
            emit_state(&app);
        }
    } else {
        // Disabling a language never touches its pack on disk, so it can
        // be re-enabled instantly any time.
        let mut cfg = state.config.lock().unwrap();
        cfg.enabled.retain(|c| c != &code);
        if cfg.current == code {
            cfg.current = cfg.enabled.first().cloned().unwrap_or_default();
        }
        let current = cfg.current.clone();
        cfg.save();
        drop(cfg);
        if !current.is_empty() {
            let _ = state
                .engine
                .commands
                .send(Command::Preload { code: current });
        }
        emit_state(&app);
    }
}

pub struct DownloadTx(std::sync::mpsc::Sender<String>);

#[tauri::command]
fn cancel_download(app: AppHandle, state: State<AppState>, code: String) {
    {
        let mut downloads = state.downloads.lock().unwrap();
        if downloads.active.as_deref() == Some(code.as_str()) {
            downloads.cancel.store(true, Ordering::SeqCst);
        } else {
            downloads.queued.retain(|c| c != &code);
            downloads.progress.remove(&code);
        }
    }
    emit_state(&app);
}

#[tauri::command]
fn check_update(app: AppHandle) {
    std::thread::spawn(move || match update::check() {
        Ok(info) => {
            let _ = app.emit(
                "update",
                serde_json::json!({
                    "state": if info.available { "available" } else { "uptodate" },
                    "current": info.current,
                    "latest": info.latest,
                    "downloadUrl": info.download_url,
                    "sizeMb": info.size_mb,
                }),
            );
        }
        Err(message) => {
            let _ = app.emit(
                "update",
                serde_json::json!({ "state": "error", "message": message }),
            );
        }
    });
}

#[tauri::command]
fn install_update(app: AppHandle, download_url: String) {
    std::thread::spawn(move || {
        let progress_app = app.clone();
        let result = update::download_and_extract(&download_url, |pct| {
            let _ = progress_app.emit(
                "update",
                serde_json::json!({ "state": "downloading", "progress": pct }),
            );
        })
        .and_then(|new_exe| update::launch_swap(&new_exe));
        match result {
            Ok(()) => {
                let _ = app.emit("update", serde_json::json!({ "state": "restarting" }));
                std::thread::sleep(std::time::Duration::from_millis(600));
                app.exit(0);
            }
            Err(message) => {
                let _ = app.emit(
                    "update",
                    serde_json::json!({ "state": "error", "message": message }),
                );
            }
        }
    });
}

#[tauri::command]
fn open_settings_cmd(app: AppHandle) {
    open_settings(&app);
}

#[tauri::command]
fn set_shortcut(app: AppHandle, state: State<AppState>, index: usize) {
    if index >= SHORTCUTS.len() {
        return;
    }
    let _ = app.global_shortcut().unregister_all();
    let result = app.global_shortcut().register(SHORTCUTS[index]);
    match result {
        Ok(()) => {
            *state.shortcut_error.lock().unwrap() = None;
            let mut cfg = state.config.lock().unwrap();
            cfg.shortcut = index;
            cfg.save();
        }
        Err(e) => {
            *state.shortcut_error.lock().unwrap() = Some(format!(
                "Shortcut {} is taken by another app",
                SHORTCUTS[index]
            ));
            let _ = e;
            // Restore the previous one.
            let prev = state.config.lock().unwrap().shortcut;
            let _ = app.global_shortcut().register(SHORTCUTS[prev]);
        }
    }
    emit_state(&app);
}

#[tauri::command]
fn set_start_with_windows(state: State<AppState>, enabled: bool) {
    #[cfg(windows)]
    {
        if let Ok(key) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey_with_flags(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                winreg::enums::KEY_SET_VALUE,
            )
        {
            if enabled {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = key.set_value("VoiceType", &format!("\"{}\"", exe.display()));
                }
            } else {
                let _ = key.delete_value("VoiceType");
            }
        }
    }
    let mut cfg = state.config.lock().unwrap();
    cfg.start_with_windows = enabled;
    cfg.save();
}

#[tauri::command]
fn copy_held(state: State<AppState>) {
    let text = state.held_text.lock().unwrap().clone();
    if !text.is_empty() {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            let _ = clipboard.set_text(text);
        }
    }
}

#[tauri::command]
fn clear_held(app: AppHandle, state: State<AppState>) {
    state.held_text.lock().unwrap().clear();
    emit_state(&app);
}

/// Open one of the About links in the default browser. Fixed list only —
/// the UI can never ask for an arbitrary URL.
#[tauri::command]
fn open_link(name: String) {
    let url = match name.as_str() {
        "github" => "https://github.com/erffanhub-00/voice-type",
        "telegram" => "https://t.me/erffan_hub",
        "tinyasr" => "https://github.com/dkaraush/tinyasr",
        _ => return,
    };
    #[cfg(windows)]
    unsafe {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
    #[cfg(not(windows))]
    let _ = url;
}

#[tauri::command]
fn hide_bar(app: AppHandle) {
    set_bar_visible(&app, false);
}

#[tauri::command]
fn save_bar_pos(state: State<AppState>, x: f32, y: f32) {
    let mut cfg = state.config.lock().unwrap();
    cfg.bar_pos = Some((x, y));
    cfg.save();
}

/// `VoiceType.exe --self-test`: download Persian+English into the
/// portable data folder, load the engine, and report. CI runs this on
/// Windows so every section except mic/typing is exercised for real.
pub fn self_test() -> i32 {
    let log_path = crate::config::data_dir().join("self-test.log");
    let mut lines: Vec<String> = Vec::new();
    let mut ok = true;
    let mut step = |name: &str, result: Result<(), String>, lines: &mut Vec<String>| match result {
        Ok(()) => lines.push(format!("OK   {name}")),
        Err(e) => {
            ok = false;
            lines.push(format!("FAIL {name}: {e}"));
        }
    };
    let _ = std::fs::create_dir_all(crate::config::data_dir());
    step(
        "portable data folder writable",
        std::fs::write(crate::config::data_dir().join(".probe"), b"ok").map_err(|e| e.to_string()),
        &mut lines,
    );
    step(
        "catalog has fa+en sharing one pack",
        if crate::catalog::language("fa").map(|l| l.pack)
            == crate::catalog::language("en").map(|l| l.pack)
        {
            Ok(())
        } else {
            Err("pack mismatch".into())
        },
        &mut lines,
    );
    // Real download through the same code path the settings button uses.
    let (tx, rx) = std::sync::mpsc::channel::<DownloadEvent>();
    std::thread::spawn(move || {
        download::download_language_blocking("fa", &tx, &AtomicBool::new(false));
    });
    let mut download_result = Err("timed out".to_string());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    while std::time::Instant::now() < deadline {
        match rx.recv_timeout(std::time::Duration::from_secs(30)) {
            Ok(DownloadEvent::Done { .. }) => {
                download_result = Ok(());
                break;
            }
            Ok(DownloadEvent::Failed { message, .. }) => {
                download_result = Err(message);
                break;
            }
            Ok(DownloadEvent::Progress { .. }) => {}
            Ok(DownloadEvent::Cancelled { .. }) => {
                download_result = Err("cancelled".into());
                break;
            }
            Err(_) => break,
        }
    }
    step("download Persian language", download_result, &mut lines);
    step(
        "language ready on disk",
        if download::language_ready("fa") && download::language_ready("en") {
            Ok(())
        } else {
            Err("files missing".into())
        },
        &mut lines,
    );
    step("engine loads fa", engine::load_check("fa"), &mut lines);
    step("engine loads en", engine::load_check("en"), &mut lines);
    let report = lines.join("\n");
    let _ = std::fs::write(&log_path, &report);
    println!("{report}");
    if ok {
        0
    } else {
        1
    }
}

pub fn run() {
    let config = Config::load();
    let engine = engine::spawn();
    if !config.current.is_empty() && download::language_ready(&config.current) {
        let _ = engine.commands.send(Command::Preload {
            code: config.current.clone(),
        });
    }
    let (download_tx, download_rx) = std::sync::mpsc::channel::<DownloadEvent>();
    let (queue_tx, queue_rx) = std::sync::mpsc::channel::<String>();
    let shortcut_index = config.shortcut.min(SHORTCUTS.len() - 1);

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            set_bar_visible(app, true);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_dictation(app);
                    }
                })
                .build(),
        )
        .manage(AppState {
            config: Mutex::new(config),
            engine,
            listening: AtomicBool::new(false),
            target: Mutex::new(0),
            held_text: Mutex::new(String::new()),
            downloads: Mutex::new(Downloads::default()),
            shortcut_error: Mutex::new(None),
            watch: Mutex::new(None),
            tray_bar_toggle: Mutex::new(None),
            last_external: Mutex::new(0),
        })
        .manage(DownloadTx(queue_tx))
        .invoke_handler(tauri::generate_handler![
            get_state,
            list_languages,
            toggle,
            switch_language,
            set_language_enabled,
            cancel_download,
            check_update,
            install_update,
            open_settings_cmd,
            set_shortcut,
            set_start_with_windows,
            copy_held,
            clear_held,
            hide_bar,
            save_bar_pos,
            open_link
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            spawn_engine_pump(handle.clone());
            spawn_download_pump(handle.clone(), download_rx);
            spawn_download_worker(handle.clone(), queue_rx, download_tx);

            // Shortcut
            if let Err(_) = handle.global_shortcut().register(SHORTCUTS[shortcut_index]) {
                let state = handle.state::<AppState>();
                *state.shortcut_error.lock().unwrap() = Some(format!(
                    "Shortcut {} is taken by another app",
                    SHORTCUTS[shortcut_index]
                ));
            }

            // Tray
            let bar_toggle =
                CheckMenuItem::with_id(app, "bar", "Floating bar", true, true, None::<&str>)?;
            *handle.state::<AppState>().tray_bar_toggle.lock().unwrap() = Some(bar_toggle.clone());
            let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&bar_toggle, &settings, &quit])?;
            let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?;
            TrayIconBuilder::with_id("main")
                .icon(icon)
                .tooltip("VoiceType")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "bar" => {
                        let visible = app
                            .get_webview_window("bar")
                            .and_then(|w| w.is_visible().ok())
                            .unwrap_or(false);
                        set_bar_visible(app, !visible);
                    }
                    "settings" => open_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        let visible = app
                            .get_webview_window("bar")
                            .and_then(|w| w.is_visible().ok())
                            .unwrap_or(false);
                        set_bar_visible(app, !visible);
                    }
                })
                .build(app)?;

            // Bar window: restore position, never steal focus.
            if let Some(bar) = app.get_webview_window("bar") {
                let state = handle.state::<AppState>();
                let pos = state.config.lock().unwrap().bar_pos;
                // Restore only if the spot is still on a connected
                // monitor; otherwise fall back to bottom center.
                let on_screen = pos.is_some_and(|(x, y)| {
                    bar.available_monitors().is_ok_and(|monitors| {
                        monitors.iter().any(|m| {
                            let p = m.position();
                            let s = m.size();
                            x >= p.x as f32
                                && y >= p.y as f32
                                && x < (p.x + s.width as i32) as f32
                                && y < (p.y + s.height as i32) as f32
                        })
                    })
                });
                if let (Some((x, y)), true) = (pos, on_screen) {
                    let _ = bar.set_position(tauri::PhysicalPosition::new(x as i32, y as i32));
                } else if let Ok(Some(monitor)) = bar.primary_monitor() {
                    // First run: bottom center, above the taskbar.
                    let size = monitor.size();
                    let scale = monitor.scale_factor();
                    let x = (size.width as f64 / scale - 242.0) / 2.0;
                    let y = size.height as f64 / scale - 140.0;
                    let _ = bar.set_position(tauri::LogicalPosition::new(x, y));
                }
                if let Ok(hwnd) = bar.hwnd() {
                    typing::set_bar_hwnd(hwnd.0 as isize);
                    #[cfg(windows)]
                    unsafe {
                        use windows::Win32::UI::WindowsAndMessaging::{
                            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE,
                            WS_EX_TOOLWINDOW,
                        };
                        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                        SetWindowLongPtrW(
                            hwnd,
                            GWL_EXSTYLE,
                            ex | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize,
                        );
                    }
                }
            }
            // Remember where the user is writing, so reaching for the
            // bar never loses their place.
            let poll_app = handle.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let fg = typing::foreground();
                if fg == 0 {
                    continue;
                }
                let own = ["bar", "settings"].iter().any(|label| {
                    poll_app
                        .get_webview_window(label)
                        .and_then(|w| w.hwnd().ok())
                        .map(|h| h.0 as isize)
                        == Some(fg)
                });
                if !own {
                    *poll_app.state::<AppState>().last_external.lock().unwrap() = fg;
                }
            });
            emit_state(&handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing settings hides it; the app lives in the tray.
            if window.label() == "settings" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running VoiceType");
}

#[cfg(test)]
mod tests {
    #[test]
    fn sanitize_never_types_control_keys() {
        assert_eq!(crate::typing::sanitize("hello\nworld\t!"), "hello world !");
        assert_eq!(crate::typing::sanitize("a\r\n\r\nb"), "a b");
        assert_eq!(crate::typing::sanitize("سلام دنیا"), "سلام دنیا");
    }

    #[test]
    fn catalog_is_consistent() {
        for lang in crate::catalog::LANGUAGES {
            assert!(crate::catalog::pack(lang.pack).is_some(), "{}", lang.code);
        }
        assert!(crate::catalog::language("fa").is_some());
        assert!(crate::catalog::language("en").is_some());
        // Persian and English share one download.
        assert_eq!(
            crate::catalog::language("fa").unwrap().pack,
            crate::catalog::language("en").unwrap().pack
        );
    }
}
