//! One-button self-update for the portable build.
//!
//! Check the latest GitHub release; if it is newer, download the
//! portable zip into the data folder, then hand over to a tiny helper
//! script that waits for this process to exit, swaps the exe, and
//! relaunches. Settings and downloaded languages live in `data/`
//! beside the exe and are never touched.

use crate::config::data_dir;
use std::io::{Read, Write};
use std::path::PathBuf;

const LATEST_RELEASE: &str = "https://api.github.com/repos/erffanhub-00/voice-type/releases/latest";

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub download_url: String,
    pub size_mb: f32,
}

fn version_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

fn is_newer(latest: &str, current: &str) -> bool {
    version_parts(latest) > version_parts(current)
}

pub fn check() -> Result<UpdateInfo, String> {
    // The API gives the exact asset and size, but api.github.com is
    // unreachable on some networks; fall back to the plain
    // releases/latest redirect on github.com, which needs no API.
    check_via_api().or_else(|_| check_via_redirect())
}

fn check_via_redirect() -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let resp = crate::download::agent_no_redirect()
        .get("https://github.com/erffanhub-00/voice-type/releases/latest")
        .call()
        .map_err(|_| "Could not check for updates. Check your internet connection.".to_string())?;
    let location = resp
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let latest = location
        .rsplit("/tag/v")
        .next()
        .filter(|v| !v.is_empty() && *v != location)
        .ok_or("Could not check for updates. Try again later.")?
        .trim()
        .to_string();
    Ok(UpdateInfo {
        available: is_newer(&latest, &current),
        download_url: format!(
            "https://github.com/erffanhub-00/voice-type/releases/download/v{latest}/VoiceType_v{latest}_portable.zip"
        ),
        size_mb: 0.0,
        current,
        latest,
    })
}

fn check_via_api() -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let mut resp = crate::download::agent()
        .get(LATEST_RELEASE)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|_| "Could not check for updates. Check your internet connection.".to_string())?;
    if resp.status().as_u16() != 200 {
        return Err("Could not check for updates. Try again later.".into());
    }
    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let latest = json["tag_name"]
        .as_str()
        .unwrap_or_default()
        .trim_start_matches('v')
        .to_string();
    let asset = json["assets"]
        .as_array()
        .and_then(|assets| {
            assets.iter().find(|a| {
                a["name"]
                    .as_str()
                    .is_some_and(|n| n.ends_with("_portable.zip"))
            })
        })
        .ok_or("No portable download in the latest release.")?;
    Ok(UpdateInfo {
        available: is_newer(&latest, &current),
        current,
        latest,
        download_url: asset["browser_download_url"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        size_mb: asset["size"].as_u64().unwrap_or(0) as f32 / 1_048_576.0,
    })
}

/// Download the portable zip, reporting progress 0..1. Returns the
/// extracted new exe path.
pub fn download_and_extract(
    url: &str,
    mut on_progress: impl FnMut(f32),
) -> Result<PathBuf, String> {
    let dir = data_dir().join("update");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let zip_path = dir.join("VoiceType_update.zip");
    let mut resp = crate::download::agent()
        .get(url)
        .call()
        .map_err(|_| "Update download failed. Check your internet connection.".to_string())?;
    if resp.status().as_u16() != 200 {
        return Err("Update download failed. Try again later.".into());
    }
    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = resp.body_mut().as_reader();
    let mut out = std::io::BufWriter::with_capacity(
        256 * 1024,
        std::fs::File::create(&zip_path).map_err(|e| e.to_string())?,
    );
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        if total > 0 {
            on_progress(done as f32 / total as f32);
        }
    }
    out.flush().map_err(|e| e.to_string())?;
    drop(out);

    // Extract with Windows' own Expand-Archive — no extra dependency.
    let extract_dir = dir.join("extracted");
    let _ = std::fs::remove_dir_all(&extract_dir);
    std::fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;
    let status = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!(
                "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                zip_path.display(),
                extract_dir.display()
            ),
        ])
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Could not unpack the update.".into());
    }
    let new_exe = extract_dir.join("VoiceType").join("VoiceType.exe");
    if !new_exe.exists() {
        return Err("Update package was incomplete.".into());
    }
    Ok(new_exe)
}

/// Write the swap helper and launch it. It waits for this process to
/// exit, replaces the exe, and relaunches the app. The caller exits
/// right after.
pub fn launch_swap(new_exe: &PathBuf) -> Result<(), String> {
    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let script = data_dir().join("update").join("apply-update.ps1");
    let body = format!(
        "$ErrorActionPreference = 'SilentlyContinue'\n\
         Wait-Process -Id {pid} -Timeout 30\n\
         Start-Sleep -Milliseconds 400\n\
         Copy-Item -LiteralPath '{new}' -Destination '{current}' -Force\n\
         Start-Process -FilePath '{current}'\n",
        pid = std::process::id(),
        new = new_exe.display(),
        current = current_exe.display(),
    );
    std::fs::write(&script, body).map_err(|e| e.to_string())?;
    std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn version_compare() {
        assert!(is_newer("0.4.0", "0.3.9"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("0.3.0", "0.3.0"));
        assert!(!is_newer("0.2.9", "0.3.0"));
    }
}
