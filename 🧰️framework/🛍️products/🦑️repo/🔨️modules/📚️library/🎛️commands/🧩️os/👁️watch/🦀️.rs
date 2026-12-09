//! 👁️ Adapts the resident watcher's NDJSON frames to the OS studio event contract and supervises watcher and runner.

use crate::Text;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAXIMUM_FRAME_BYTES: u64 = 64 << 20;
const MAXIMUM_EVENT_BYTES: usize = 1 << 20;

fn overflow() -> Value { json!({"version":1,"overflow":true,"paths":[]}) }
fn invalid(en: &str, de: &str) -> Text { Text::new(en, de) }

fn unrepresentable(path: &str) -> bool {
    path.is_empty() || path.encode_utf16().count() > 4096 || path.contains(['\\', ':', '\0']) || path.split('/').any(|part| matches!(part, "" | "." | ".."))
}

/// 🔄️ Converts a ready, batch or loss frame; an unrepresentable change forces a rescan.
pub fn studio_event(frame: &Value) -> Result<Option<Value>, Text> {
    let row = frame.as_object().ok_or_else(|| invalid("Invalid Repo watcher frame", "Ungültiger Repo-Watcher-Frame"))?;
    if row.get("v") != Some(&json!(1)) { return Err(invalid("Invalid Repo watcher version", "Ungültige Repo-Watcher-Version")); }
    match row.get("t").and_then(Value::as_str) {
        Some("ready") => return Ok(None),
        Some("lost") => return Ok(Some(overflow())),
        Some("batch") => {}
        _ => return Err(invalid("Invalid Repo watcher batch", "Ungültiger Repo-Watcher-Stapel")),
    }
    let changes = row.get("c").and_then(Value::as_array).ok_or_else(|| invalid("Invalid Repo watcher batch", "Ungültiger Repo-Watcher-Stapel"))?;
    if changes.len() > 4096 { return Ok(Some(overflow())); }
    let mut paths = Vec::new();
    for change in changes {
        let (Some(_), Some(directory), Some(path)) = (change.get(0).and_then(Value::as_str), change.get(1).and_then(Value::as_u64).filter(|kind| *kind <= 1), change.get(2).and_then(Value::as_str))
            else { return Err(invalid("Invalid Repo watcher change", "Ungültige Repo-Watcher-Änderung")); };
        if change.as_array().map(Vec::len) != Some(3) { return Err(invalid("Invalid Repo watcher change", "Ungültige Repo-Watcher-Änderung")); }
        if unrepresentable(path) { return Ok(Some(overflow())); }
        paths.push(json!({"path":path,"directory":directory == 1}));
    }
    let event = json!({"version":1,"overflow":false,"paths":paths});
    Ok(Some(if event.to_string().len() > MAXIMUM_EVENT_BYTES { overflow() } else { event }))
}

fn frame_error() -> Text { Text::new("Native watch stream ended inside a frame", "Nativer Watch-Strom endete innerhalb eines Frames") }

/// 📬️ Forwards the ready handshake and the ordered neutral events through one writer.
pub fn forward_frames<R: BufRead, W: Write>(mut source: R, start: impl FnOnce() -> Result<W, Text>) -> Result<(), Text> {
    let mut destination: Option<W> = None;
    let mut start = Some(start);
    loop {
        let mut line = Vec::new();
        let read = (&mut source).take(MAXIMUM_FRAME_BYTES + 1).read_until(b'\n', &mut line).map_err(|error| Text::new(error.to_string(), error.to_string()))?;
        if read == 0 { break; }
        if line.len() as u64 > MAXIMUM_FRAME_BYTES { return Err(Text::new("Native watch frame exceeds its bound", "Nativer Watch-Frame überschreitet seine Grenze")); }
        if line.pop() != Some(b'\n') { return Err(frame_error()); }
        if line.is_empty() { return Err(Text::new("Empty native watch frame", "Leerer nativer Watch-Frame")); }
        let frame: Value = serde_json::from_slice(&line).map_err(|error| Text::new(format!("Invalid native watch frame: {error}"), format!("Ungültiger nativer Watch-Frame: {error}")))?;
        let event = studio_event(&frame)?;
        let write = |writer: &mut W, value: &Value| writeln!(writer, "{value}").and_then(|()| writer.flush()).map_err(|error| Text::new(error.to_string(), error.to_string()));
        match (destination.as_mut(), event) {
            (None, Some(_)) => return Err(Text::new("Native watcher must be ready before changes", "Der native Watcher muss vor Änderungen bereit sein")),
            (None, None) => {
                let mut writer = (start.take().expect("one ready frame"))()?;
                write(&mut writer, &json!({"version":1,"ready":true}))?;
                destination = Some(writer);
            }
            (Some(_), None) => return Err(Text::new("Duplicate native watcher ready frame", "Doppelter Bereit-Frame des nativen Watchers")),
            (Some(writer), Some(event)) => write(writer, &event)?,
        }
    }
    if destination.is_none() { return Err(Text::new("Native watcher ended before ready", "Der native Watcher endete vor der Bereitschaft")); }
    Ok(())
}

struct SharedInput(Arc<Mutex<Option<ChildStdin>>>);

impl Write for SharedInput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self.0.lock().expect("runner input").as_mut() { Some(input) => input.write(bytes), None => Err(std::io::ErrorKind::BrokenPipe.into()) }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self.0.lock().expect("runner input").as_mut() { Some(input) => input.flush(), None => Ok(()) }
    }
}

/// 🧰️ The owned processes and paths one supervised watch needs.
pub struct Watch<'a> {
    pub watcher: &'a Path,
    pub executable: &'a Path,
    pub bundle: &'a Path,
    pub directory: &'a Path,
    pub arguments: &'a [String],
    pub environment: &'a [(String, String)],
}

fn terminate(child: &mut Child) { let _ = child.kill(); let _ = child.wait(); }

/// 🏃️ Owns watcher and runner until cancellation, runner exit or a broken watch stream.
pub fn supervise(watch: &Watch<'_>, cancelled: &dyn Fn() -> bool) -> Result<(), Text> {
    if !watch.watcher.is_absolute() || !watch.executable.is_absolute() || !watch.bundle.is_absolute() {
        return Err(Text::new("Absolute watcher, runner and bundle paths required", "Absolute Pfade für Watcher, Runner und Bündel erforderlich"));
    }
    let io = |error: std::io::Error| Text::new(error.to_string(), error.to_string());
    let mut watcher = Command::new(watch.watcher)
        .args(["watch", "--root"]).arg(watch.bundle).args(["--latency-ms", "5", "--exclude", "runs", "--exclude", "cache"])
        .current_dir(watch.directory).envs(watch.environment.iter().cloned()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().map_err(io)?;
    let output = watcher.stdout.take().expect("piped watcher output");
    let mut watcher_input = watcher.stdin.take();
    let runner: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    let input: Arc<Mutex<Option<ChildStdin>>> = Arc::new(Mutex::new(None));
    let forward = {
        let (runner, input) = (runner.clone(), input.clone());
        let (executable, directory, arguments, environment) = (watch.executable.to_path_buf(), watch.directory.to_path_buf(), watch.arguments.to_vec(), watch.environment.to_vec());
        std::thread::spawn(move || forward_frames(std::io::BufReader::new(output), || {
            let mut child = Command::new(executable).args(arguments).current_dir(directory).envs(environment).stdin(Stdio::piped()).spawn().map_err(|error| Text::new(error.to_string(), error.to_string()))?;
            *input.lock().expect("runner input") = child.stdin.take();
            *runner.lock().expect("runner") = Some(child);
            Ok(SharedInput(input))
        }))
    };
    let started = Instant::now();
    let mut stopping = false;
    let mut failure: Option<Text> = None;
    while failure.is_none() && !stopping {
        std::thread::sleep(Duration::from_millis(10));
        if cancelled() { stopping = true; continue; }
        let ready = runner.lock().expect("runner").is_some();
        if !ready && started.elapsed() > Duration::from_secs(30) { failure = Some(Text::new("Native watcher ready timed out", "Zeitüberschreitung beim Warten auf den nativen Watcher")); }
        if forward.is_finished() { failure = Some(Text::new("Native watcher stream ended", "Der Strom des nativen Watchers endete")); }
        if let Some(child) = runner.lock().expect("runner").as_mut() {
            if let Ok(Some(status)) = child.try_wait() { let code = status.code().map_or_else(|| "signal".to_owned(), |code| code.to_string()); failure = Some(Text::new(format!("OS runner exited: {code}"), format!("OS-Runner beendet: {code}"))); }
        }
        if let Ok(Some(_)) = watcher.try_wait() { failure = Some(Text::new("Native watcher exited", "Der native Watcher wurde beendet")); }
    }
    drop(input.lock().expect("runner input").take());
    drop(watcher_input.take());
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut children: Vec<Child> = runner.lock().expect("runner").take().into_iter().chain(Some(watcher)).collect();
    for child in &mut children {
        while child.try_wait().ok().flatten().is_none() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(10)); }
        if child.try_wait().ok().flatten().is_none() { terminate(child); }
    }
    let streamed = forward.join().unwrap_or_else(|_| Err(Text::new("Watch forwarding failed", "Watch-Weiterleitung fehlgeschlagen")));
    match (failure, streamed) {
        (Some(failure), _) => Err(failure),
        (None, Err(error)) if !stopping => Err(error),
        _ => Ok(()),
    }
}

/// 🔌 Finds the resident watcher executable behind a tool-independent interface.
pub trait WatcherLocator {
    fn locate(&self) -> Result<PathBuf, Text>;
}
