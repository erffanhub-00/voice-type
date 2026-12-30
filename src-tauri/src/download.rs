//! Background language downloads. The user picks a language; everything
//! about packs, checksums and decompression happens here, invisibly.

use crate::catalog;
use crate::config::models_dir;
use sha1::{Digest, Sha1};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

const COMMIT: &str = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";

/// The same pinned file from three independent hosts. Some networks
/// cannot reach raw.githubusercontent.com, so each source is tried in
/// turn and the first that delivers the verified bytes wins.
fn sources(file: &str) -> Vec<String> {
    vec![
        format!(
            "https://api.github.com/repos/dkaraush/tinyasr/contents/models/{file}?ref={COMMIT}"
        ),
        format!("https://raw.githubusercontent.com/dkaraush/tinyasr/{COMMIT}/models/{file}"),
        format!("https://cdn.statically.io/gh/dkaraush/tinyasr/{COMMIT}/models/{file}"),
    ]
}

pub(crate) fn agent() -> ureq::Agent {
    agent_inner(true)
}

/// Same agent without following redirects, so the update check can
/// read the latest-release redirect target itself.
pub(crate) fn agent_no_redirect() -> ureq::Agent {
    agent_inner(false)
}

fn agent_inner(follow_redirects: bool) -> ureq::Agent {
    ureq::Agent::config_builder()
        .max_redirects(if follow_redirects { 10 } else { 0 })
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .build(),
        )
        .timeout_connect(Some(std::time::Duration::from_secs(15)))
        .timeout_per_read(Some(std::time::Duration::from_secs(30)))
        .user_agent("VoiceType/0.4")
        .build()
        .into()
}

#[derive(Clone)]
pub enum DownloadEvent {
    Progress { code: String, done: u64, total: u64 },
    Done { code: String },
    Failed { code: String, message: String },
    Cancelled { code: String },
}

pub fn pack_path(pack_id: &str) -> PathBuf {
    models_dir().join(format!("{pack_id}.tzf"))
}

pub fn vad_path() -> PathBuf {
    models_dir().join("silero_vad.onnx")
}

/// A language is ready when its (hidden) pack and the shared VAD are on disk.
pub fn language_ready(code: &str) -> bool {
    match catalog::language(code) {
        Some(lang) => pack_path(lang.pack).exists() && vad_path().exists(),
        None => false,
    }
}

/// Download whatever `code` needs. Blocking: the caller owns the queue
/// and runs one of these at a time, so downloads never fight over
/// bandwidth and the user always sees what is active and what is next.
pub fn download_language_blocking(code: &str, tx: &Sender<DownloadEvent>, cancel: &AtomicBool) {
    let result = (|| -> Result<(), String> {
        let lang = catalog::language(code).ok_or("unknown language")?;
        let pack = catalog::pack(lang.pack).ok_or("unknown pack")?;
        std::fs::create_dir_all(models_dir()).map_err(|e| e.to_string())?;
        // Shared voice-activity file first (small), then the pack.
        fetch(
            "silero_vad.onnx.gz",
            catalog::VAD_SIZE,
            catalog::VAD_BLOB_SHA1,
            &vad_path(),
            code,
            tx,
            cancel,
        )?;
        fetch(
            &format!("{}.tzf.gz", pack.id),
            pack.size,
            pack.blob_sha1,
            &pack_path(pack.id),
            code,
            tx,
            cancel,
        )?;
        Ok(())
    })();
    let event = match result {
        Ok(()) => DownloadEvent::Done { code: code.into() },
        Err(message) if message == CANCELLED => DownloadEvent::Cancelled { code: code.into() },
        Err(message) => DownloadEvent::Failed {
            code: code.into(),
            message,
        },
    };
    let _ = tx.send(event);
}

const CANCELLED: &str = "cancelled";

/// Stream one source into the `.part` file, resuming what is already
/// there. Fails fast on a dead host so the next source gets its turn.
fn download_from(
    url: &str,
    part: &Path,
    size: u64,
    code: &str,
    tx: &Sender<DownloadEvent>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let mut have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if have > size {
        let _ = std::fs::remove_file(part);
        have = 0;
    }
    if have == size {
        return Ok(());
    }
    let mut req = agent().get(url);
    if url.contains("api.github.com") {
        req = req.header("Accept", "application/vnd.github.raw+json");
    }
    if have > 0 {
        req = req.header("Range", &format!("bytes={have}-"));
    }
    let mut resp = req.call().map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    if status != 200 && status != 206 {
        return Err(format!("HTTP {status}"));
    }
    // Server ignored the range: start over.
    let append = have > 0 && status == 206;
    if !append {
        have = 0;
    }
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(part)
        .map_err(|e| e.to_string())?;
    let mut reader = resp.body_mut().as_reader();
    let mut buf = vec![0u8; 256 * 1024];
    let mut last_report = std::time::Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(CANCELLED.into());
        }
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        have += n as u64;
        // Progress at most ~8x/second: smooth bar, no UI churn.
        if last_report.elapsed() >= std::time::Duration::from_millis(120) {
            last_report = std::time::Instant::now();
            let _ = tx.send(DownloadEvent::Progress {
                code: code.to_string(),
                done: have.min(size),
                total: size,
            });
        }
    }
    let _ = tx.send(DownloadEvent::Progress {
        code: code.to_string(),
        done: have.min(size),
        total: size,
    });
    out.flush().map_err(|e| e.to_string())?;
    if have < size {
        return Err("connection closed early".into());
    }
    Ok(())
}

/// Download one gzipped file with resume, verify it, decompress atomically.
fn fetch(
    file: &str,
    size: u64,
    blob_sha1: &str,
    dest: &Path,
    code: &str,
    tx: &Sender<DownloadEvent>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if dest.exists() {
        return Ok(());
    }
    let part = dest.with_extension("part");
    let mut have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if have > size {
        let _ = std::fs::remove_file(&part);
        have = 0;
    }
    if have < size {
        let mut last_err = String::new();
        let mut complete = false;
        for url in sources(file) {
            match download_from(&url, &part, size, code, tx, cancel) {
                Ok(()) => {
                    complete = true;
                    break;
                }
                Err(e) => last_err = e,
            }
        }
        if !complete {
            if last_err == CANCELLED {
                return Err(CANCELLED.into());
            }
            return Err(format!(
                "Could not download. Check your internet connection and try again. ({last_err})"
            ));
        }
    }
    // Verify: git blob sha1 of the gzipped file, streamed.
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {size}\0").as_bytes());
    {
        let mut file = std::io::BufReader::with_capacity(
            256 * 1024,
            std::fs::File::open(&part).map_err(|e| e.to_string())?,
        );
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = file.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
    }
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if digest != blob_sha1 {
        let _ = std::fs::remove_file(&part);
        return Err("downloaded file was damaged, please try again".into());
    }
    // Decompress to a temp file with big buffers, then rename into place.
    let tmp = dest.with_extension("tmp");
    {
        let gz = std::io::BufReader::with_capacity(
            256 * 1024,
            std::fs::File::open(&part).map_err(|e| e.to_string())?,
        );
        let mut decoder = flate2::read::GzDecoder::new(gz);
        let mut out = std::io::BufWriter::with_capacity(
            256 * 1024,
            std::fs::File::create(&tmp).map_err(|e| e.to_string())?,
        );
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = decoder.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        }
        out.flush().map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&part);
    Ok(())
}
