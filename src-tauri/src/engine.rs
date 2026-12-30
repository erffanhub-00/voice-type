//! Dictation engine: microphone -> TinyASR session -> text events.
//!
//! One thread owns the loaded model. The model is preloaded for the
//! active language so the first words are never eaten by load time, and
//! audio is buffered from the instant dictation starts.

use crate::catalog;
use crate::download::{pack_path, vad_path};
use std::sync::mpsc::{channel, Receiver, Sender, SyncSender};
use std::time::{Duration, Instant};

pub enum Command {
    /// Preload this language's model in the background.
    Preload {
        code: String,
    },
    Start {
        code: String,
    },
    Stop,
}

#[derive(Clone)]
pub enum EngineEvent {
    Loading,
    Listening,
    /// Live words not final yet; shown in the bar, never typed.
    Partial(String),
    /// Final segment; typed into the target app exactly once.
    Commit(String),
    /// Microphone level 0..1 for the bar indicator.
    Level(f32),
    Stopped,
    Error(String),
}

pub struct Engine {
    pub commands: Sender<Command>,
    pub events: std::sync::Mutex<Receiver<EngineEvent>>,
}

pub fn spawn() -> Engine {
    let (cmd_tx, cmd_rx) = channel::<Command>();
    let (evt_tx, evt_rx) = channel::<EngineEvent>();
    std::thread::spawn(move || run(cmd_rx, evt_tx));
    Engine {
        commands: cmd_tx,
        events: std::sync::Mutex::new(evt_rx),
    }
}

fn words_text(words: &[tinyasr::Word]) -> String {
    let mut out = String::new();
    for word in words {
        if !out.is_empty() && !word.join {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}

struct Loaded {
    pack: String,
    models: tinyasr::Models,
}

fn load(code: &str, loaded: &mut Option<Loaded>) -> Result<(), String> {
    let lang = catalog::language(code).ok_or("unknown language")?;
    if let Some(l) = loaded {
        if l.pack == lang.pack {
            return Ok(());
        }
    }
    let mut models = tinyasr::Models::load_file(pack_path(lang.pack), vad_path())
        .map_err(|e| format!("could not load language: {e}"))?;
    let threads = std::thread::available_parallelism()
        .map(|n| n.get().min(4))
        .unwrap_or(2);
    models.set_threads(threads);
    *loaded = Some(Loaded {
        pack: lang.pack.to_string(),
        models,
    });
    Ok(())
}

/// Load a language and run one silent second through a session.
/// Used by `--self-test` so CI exercises the real engine end to end.
pub fn load_check(code: &str) -> Result<(), String> {
    let mut loaded = None;
    load(code, &mut loaded)?;
    let models = &loaded.as_ref().unwrap().models;
    let mut session = tinyasr::Session::new(models, code, tinyasr::Options::default())
        .map_err(|e| format!("session: {e}"))?;
    let _ = session.push(&vec![0.0f32; 16_000]);
    let _ = session.finish();
    Ok(())
}

fn run(cmd_rx: Receiver<Command>, evt: Sender<EngineEvent>) {
    let mut loaded: Option<Loaded> = None;
    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            Command::Preload { code } => {
                let _ = load(&code, &mut loaded);
            }
            Command::Start { code } => {
                if let Err(e) = dictate(&code, &mut loaded, &cmd_rx, &evt) {
                    let _ = evt.send(EngineEvent::Error(e));
                }
                let _ = evt.send(EngineEvent::Stopped);
            }
            Command::Stop => {}
        }
    }
}

/// One dictation: mic opens immediately (audio buffered), model loads if
/// needed, then the session consumes buffered + live audio until Stop.
fn dictate(
    code: &str,
    loaded: &mut Option<Loaded>,
    cmd_rx: &Receiver<Command>,
    evt: &Sender<EngineEvent>,
) -> Result<(), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("no microphone found")?;
    let config = device
        .default_input_config()
        .map_err(|e| format!("microphone error: {e}"))?;
    let sample_rate = config.sample_rate();
    let channels = config.channels() as usize;

    // Bounded queue: if inference ever falls behind, drop audio instead
    // of growing latency without limit.
    let (audio_tx, audio_rx) = std::sync::mpsc::sync_channel::<Vec<f32>>(256);
    let err_tx = evt.clone();
    let stream = build_stream(&device, &config, channels, audio_tx, err_tx)?;
    stream
        .play()
        .map_err(|e| format!("microphone error: {e}"))?;

    let _ = evt.send(EngineEvent::Loading);
    load(code, loaded)?;
    let models = &loaded.as_ref().unwrap().models;
    let lang = catalog::language(code).unwrap();
    let mut session = tinyasr::Session::new(models, lang.code, tinyasr::Options::default())
        .or_else(|_| {
            // Variant code not in this pack: fall back to the base code.
            let base = lang.code.split(['-', '_']).next().unwrap_or(lang.code);
            tinyasr::Session::new(models, base, tinyasr::Options::default())
        })
        .map_err(|e| format!("could not start dictation: {e}"))?;

    let _ = evt.send(EngineEvent::Listening);
    let mut last_speech = Instant::now();
    let mut last_level = Instant::now();
    let mut pending: Vec<f32> = Vec::new();

    loop {
        // Stop command?
        match cmd_rx.try_recv() {
            Ok(Command::Stop) => break,
            Ok(Command::Start { .. }) => break,
            Ok(Command::Preload { .. }) => {}
            Err(_) => {}
        }
        match audio_rx.recv_timeout(Duration::from_millis(50)) {
            Ok(chunk) => {
                let mono = to_mono_16k(&chunk, channels, sample_rate);
                if !mono.is_empty() {
                    let peak = mono.iter().fold(0f32, |a, s| a.max(s.abs()));
                    if peak > 0.02 {
                        last_speech = Instant::now();
                    }
                    if last_level.elapsed() > Duration::from_millis(90) {
                        last_level = Instant::now();
                        let _ = evt.send(EngineEvent::Level(peak.min(1.0)));
                    }
                    pending.extend_from_slice(&mono);
                }
                // Feed in ~0.25 s pieces.
                while pending.len() >= 4000 {
                    let piece: Vec<f32> = pending.drain(..4000).collect();
                    emit(session.push(&piece), evt);
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Err("microphone disconnected".into());
            }
        }
        // Safety: never leave the mic open forever on silence.
        if last_speech.elapsed() > Duration::from_secs(45) {
            break;
        }
    }

    drop(stream);
    if !pending.is_empty() {
        emit(session.push(&pending), evt);
    }
    emit(session.finish(), evt);
    Ok(())
}

fn emit(events: Vec<tinyasr::Event>, evt: &Sender<EngineEvent>) {
    for event in events {
        match event {
            tinyasr::Event::Commit(words) => {
                let text = words_text(&words);
                if !text.trim().is_empty() {
                    let _ = evt.send(EngineEvent::Commit(text));
                }
            }
            tinyasr::Event::Replace(words) => {
                let text = words_text(&words);
                if !text.trim().is_empty() {
                    let _ = evt.send(EngineEvent::Commit(text));
                }
            }
            tinyasr::Event::Partial { open, tail } => {
                let mut words = open;
                words.extend(tail);
                let _ = evt.send(EngineEvent::Partial(words_text(&words)));
            }
            tinyasr::Event::Eou { .. } => {}
        }
    }
}

fn build_stream(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    _channels: usize,
    audio_tx: SyncSender<Vec<f32>>,
    evt: Sender<EngineEvent>,
) -> Result<cpal::Stream, String> {
    use cpal::traits::DeviceTrait;
    let stream_config: cpal::StreamConfig = config.clone().into();
    let err_fn = move |e| {
        let _ = evt.send(EngineEvent::Error(format!("microphone error: {e}")));
    };
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            stream_config.clone(),
            move |data: &[f32], _| {
                let _ = audio_tx.try_send(data.to_vec());
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            stream_config.clone(),
            move |data: &[i16], _| {
                let _ =
                    audio_tx.try_send(data.iter().map(|s| *s as f32 / i16::MAX as f32).collect());
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::U16 => device.build_input_stream(
            stream_config.clone(),
            move |data: &[u16], _| {
                let _ = audio_tx.try_send(
                    data.iter()
                        .map(|s| (*s as f32 - 32768.0) / 32768.0)
                        .collect(),
                );
            },
            err_fn,
            None,
        ),
        other => return Err(format!("unsupported microphone format: {other:?}")),
    };
    stream.map_err(|e| format!("microphone error: {e}"))
}

/// Downmix to mono and resample to 16 kHz (linear interpolation).
fn to_mono_16k(samples: &[f32], channels: usize, sample_rate: u32) -> Vec<f32> {
    if samples.is_empty() || channels == 0 {
        return Vec::new();
    }
    let frames = samples.len() / channels;
    let mut mono = Vec::with_capacity(frames);
    for i in 0..frames {
        let mut sum = 0.0;
        for c in 0..channels {
            sum += samples[i * channels + c];
        }
        mono.push(sum / channels as f32);
    }
    if sample_rate == 16000 {
        return mono;
    }
    let ratio = sample_rate as f64 / 16000.0;
    let out_len = (frames as f64 / ratio) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos as usize;
        let frac = (pos - idx as f64) as f32;
        let a = mono[idx.min(frames - 1)];
        let b = mono[(idx + 1).min(frames - 1)];
        out.push(a + (b - a) * frac);
    }
    out
}
