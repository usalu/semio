//! 🔬️ Observes already selected source paths with an anchored and bounded physical reader.

use semio_framework_filesystem_workspace::{ErrorKind, Workspace};
use semio_framework_hash::{hex_lower, Sha256};
use serde::Serialize;
use serde_json::{json, Value};
use std::io;
use std::time::Duration;
use std::sync::{atomic::{AtomicBool, Ordering}, LazyLock};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("source digest schema"));
fn port() -> &'static Value { &SCHEMA["definitions"]["Worker"]["const"] }
fn bound(field: &str) -> u64 { port()[field].as_u64().expect("source digest bound") }

/// 🔑️ Binds the shipped executable's source observation capability to the owned build launcher.
pub fn configure(command: &mut std::process::Command) {
    command.env(port()["environment"].as_str().expect("source digest environment"), "1");
}

#[derive(Clone, Serialize)]
struct FileObservation { sha256: String, executable: bool }

fn collect(workspace: &Workspace, paths: &[String], cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<Option<FileObservation>>, i32> {
    let width = bound("maximumReaders") as usize;
    let maximum = bound("maximumFileBytes");
    if paths.is_empty() || paths.len() > bound("maximumFiles") as usize { return Err(2); }
    let mut observations = vec![None; paths.len()];
    let group = paths.len().div_ceil(width);
    let changed = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for (paths, result) in paths.chunks(group).zip(observations.chunks_mut(group)) {
            let changed = &changed;
            scope.spawn(move || {
                for (path, out) in paths.iter().zip(result) {
                    if cancelled() || changed.load(Ordering::Relaxed) { return; }
                    let mut sha = Sha256::new();
                    match workspace.observe_file_bytes(path, maximum, cancelled, &mut |chunk| sha.update(chunk)) {
                        Ok(facts) => *out = Some(FileObservation {
                            sha256: hex_lower(&sha.finalize()),
                            executable: cfg!(unix) && facts.native_mode() & 0o111 != 0,
                        }),
                        Err(error) if error.kind == ErrorKind::Conflict => { changed.store(true, Ordering::Relaxed); return; }
                        Err(_) => (),
                    }
                }
            });
        }
    });
    if cancelled() { Err(130) } else if changed.into_inner() { Err(bound("changed") as i32) } else { Ok(observations) }
}

/// 🔬️ Publishes descriptor-bound digests and executable classification in input order.
pub fn try_run(args: &[std::ffi::OsString], cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    if args.len() != 1 || args[0] != port()["argument"].as_str().expect("source digest argument") { return None; }
    let unavailable = bound("unavailable") as i32;
    let maximum = bound("maximumRequestBytes");
    let limit = Duration::from_millis(bound("maximumInputMilliseconds"));
    let raw = match semio_framework_process_stdio::read_stdin_prefix(maximum + 1, limit, cancelled) {
        Ok(bytes) => bytes,
        Err(_) if cancelled() => return Some(130),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => return Some(unavailable),
        Err(_) => return Some(2),
    };
    if raw.len() as u64 > maximum { return Some(unavailable); }
    let mut request = match serde_json::from_slice::<serde_json::Map<String, Value>>(&raw) { Ok(request) => request, Err(_) => return Some(2) };
    let version = SCHEMA["properties"]["version"]["const"].as_u64().expect("source observation version");
    if request.len() != 2 || request.remove("version").and_then(|value| value.as_f64()) != Some(version as f64) { return Some(2); }
    let Some(Value::Array(paths)) = request.remove("paths") else { return Some(2); };
    let Some(paths) = paths.into_iter().map(|value| if let Value::String(path) = value { Some(path) } else { None }).collect::<Option<Vec<_>>>() else { return Some(2); };
    if cancelled() { return Some(130); }
    let idle = Duration::from_millis(bound("maximumIdleReadMilliseconds"));
    let files = if paths.is_empty() { Vec::new() } else {
        match semio_framework_store_gate::read_progressing(idle, Some(cancelled), move |checkpoint| {
            let root = std::env::current_dir().map_err(|_| unavailable)?;
            let workspace = Workspace::new(root).map_err(|_| unavailable)?;
            collect(&workspace, &paths, checkpoint)
        }) {
            Ok(Ok(files)) => files,
            Ok(Err(code)) => return Some(code),
            Err(_) if cancelled() => return Some(130),
            Err(_) => return Some(unavailable),
        }
    };
    let mut bytes = serde_json::to_vec(&json!({"version":version,"files":files})).expect("source observation response");
    if bytes.len() as u64 + 1 > bound("maximumReplyBytes") { return Some(unavailable); }
    if cancelled() { return Some(130); }
    bytes.push(b'\n');
    let published = semio_framework_process_stdio::WorkerOutput::stdout(cancelled).and_then(|output| output.send(bytes));
    Some(if cancelled() { 130 } else if published.is_ok() { 0 } else { 1 })
}
