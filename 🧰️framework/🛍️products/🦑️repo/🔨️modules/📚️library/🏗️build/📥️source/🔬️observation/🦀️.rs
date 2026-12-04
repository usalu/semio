//! 🔬️ Observes already selected source paths with an anchored and bounded physical reader.

use semio_framework_filesystem_workspace::{ErrorKind, Workspace};
use semio_framework_hash::{hex_lower, Sha256};
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::sync::{atomic::{AtomicBool, Ordering}, LazyLock};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("source digest schema"));
fn port() -> &'static Value { &SCHEMA["definitions"]["Worker"]["const"] }
fn bound(field: &str) -> u64 { port()[field].as_u64().expect("source digest bound") }

/// 🔑️ Binds the shipped executable's source observation capability to the owned build launcher.
pub fn configure(command: &mut std::process::Command) {
    command.env(port()["environment"].as_str().expect("source digest environment"), "1");
}

fn collect(workspace: &Workspace, paths: &[String], cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<Option<String>>, i32> {
    let width = bound("maximumReaders") as usize;
    let maximum = bound("maximumFileBytes");
    if paths.is_empty() || paths.len() > bound("maximumFiles") as usize { return Err(2); }
    let mut digests = vec![None; paths.len()];
    let group = paths.len().div_ceil(width);
    let changed = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for (paths, result) in paths.chunks(group).zip(digests.chunks_mut(group)) {
            let changed = &changed;
            scope.spawn(move || {
                for (path, out) in paths.iter().zip(result) {
                    if cancelled() || changed.load(Ordering::Relaxed) { return; }
                    let mut sha = Sha256::new();
                    match workspace.observe_bytes(path, maximum, cancelled, &mut |chunk| sha.update(chunk)) {
                        Ok(()) => *out = Some(hex_lower(&sha.finalize())),
                        Err(error) if error.kind == ErrorKind::Conflict => { changed.store(true, Ordering::Relaxed); return; }
                        Err(_) => (),
                    }
                }
            });
        }
    });
    if cancelled() { Err(130) } else if changed.into_inner() { Err(bound("changed") as i32) } else { Ok(digests) }
}

/// 🔬️ Publishes digests in input order without opening a store or changing the workspace.
pub fn try_run(args: &[std::ffi::OsString], cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    if args.len() != 1 || args[0] != port()["argument"].as_str().expect("source digest argument") { return None; }
    let unavailable = bound("unavailable") as i32;
    let mut raw = Vec::new();
    let maximum = bound("maximumRequestBytes");
    if io::stdin().lock().take(maximum + 1).read_to_end(&mut raw).is_err() { return Some(2); }
    if raw.len() as u64 > maximum { return Some(unavailable); }
    let mut request = match serde_json::from_slice::<serde_json::Map<String, Value>>(&raw) { Ok(request) => request, Err(_) => return Some(2) };
    if request.len() != 2 || request.remove("version").and_then(|value| value.as_f64()) != Some(1.0) { return Some(2); }
    let Some(Value::Array(paths)) = request.remove("paths") else { return Some(2); };
    let Some(paths) = paths.into_iter().map(|value| if let Value::String(path) = value { Some(path) } else { None }).collect::<Option<Vec<_>>>() else { return Some(2); };
    if cancelled() { return Some(130); }
    let workspace = match std::env::current_dir().ok().and_then(|root| Workspace::new(root).ok()) {
        Some(workspace) => workspace,
        None => return Some(unavailable),
    };
    let digests = match collect(&workspace, &paths, cancelled) { Ok(digests) => digests, Err(code) => return Some(code) };
    let bytes = serde_json::to_vec(&json!({"version":1,"digests":digests})).expect("source digest response");
    if bytes.len() as u64 + 1 > bound("maximumReplyBytes") { return Some(unavailable); }
    if cancelled() { return Some(130); }
    let mut out = io::stdout().lock();
    Some(if out.write_all(&bytes).and_then(|_| out.write_all(b"\n")).is_ok() { 0 } else { 1 })
}
