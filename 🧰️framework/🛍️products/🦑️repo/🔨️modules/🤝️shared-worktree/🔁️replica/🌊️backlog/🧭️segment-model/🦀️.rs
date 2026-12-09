//! 🧭️ The local read model of the replica journal: per segment its size, modification time, the offset up to which it holds complete lines and the events read so far, so a run reads only the segments whose size or time changed, tails them from the stored offset and treats a vanished segment as compacted.
//! @see ../📜️tail/🦀️.rs `scan`, the one reader that consults it

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicU64, Ordering}, Mutex};

/// 🧾️ One read event: the index of its path, its clock in milliseconds and the offset after its line.
pub(crate) type Event = (u32, u64, u64);

/// 📄️ What is known of one segment file.
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Segment { pub size: u64, pub modified: u64, pub complete: u64, pub events: Vec<Event> }

struct Model { file: PathBuf, paths: Vec<String>, index: HashMap<String, u32>, segments: HashMap<String, Segment>, blobs: HashMap<String, (u64, u64, Value)>, seen: HashSet<String>, dirty: bool }

static MODEL: Mutex<Option<Model>> = Mutex::new(None);
static READ_BYTES: AtomicU64 = AtomicU64::new(0);

fn lock() -> std::sync::MutexGuard<'static, Option<Model>> { MODEL.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }

/// 📥️ Opens the model stored at `file`; an unreadable or foreign file starts an empty model.
pub(crate) fn bind(file: PathBuf) {
    let stored = std::fs::read_to_string(&file).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).filter(|value| value["version"] == 1);
    let mut model = Model { file, paths: Vec::new(), index: HashMap::new(), segments: HashMap::new(), blobs: HashMap::new(), seen: HashSet::new(), dirty: false };
    if let Some(value) = stored {
        model.paths = value["paths"].as_array().into_iter().flatten().filter_map(|path| path.as_str().map(str::to_owned)).collect();
        model.index = model.paths.iter().enumerate().map(|(at, path)| (path.clone(), at as u32)).collect();
        for (key, row) in value["segments"].as_object().into_iter().flatten() {
            let events = row["events"].as_array().into_iter().flatten().filter_map(|event| Some((event[0].as_u64()? as u32, event[1].as_u64()?, event[2].as_u64()?))).collect();
            let number = |name: &str| row[name].as_u64().unwrap_or_default();
            model.segments.insert(key.clone(), Segment { size: number("size"), modified: number("modified"), complete: number("complete"), events });
        }
        for (key, row) in value["blobs"].as_object().into_iter().flatten() {
            model.blobs.insert(key.clone(), (row["size"].as_u64().unwrap_or_default(), row["modified"].as_u64().unwrap_or_default(), row["value"].clone()));
        }
    }
    *lock() = Some(model);
}

/// 🔎️ Whether a model is bound to this process.
pub(crate) fn bound() -> bool { lock().is_some() }

/// 🔑️ The key of one segment below a store.
pub(crate) fn key(base: &Path, origin: &str, name: &str) -> String { format!("{}\u{1f}{origin}\u{1f}{name}", base.display()) }

/// 📖️ The stored segment and the paths of its events, or nothing; marks the segment as used by this run.
pub(crate) fn recall(key: &str) -> Option<(Segment, Vec<String>)> {
    let mut guard = lock();
    let model = guard.as_mut()?;
    model.seen.insert(key.to_owned());
    let segment = model.segments.get(key)?.clone();
    let paths = segment.events.iter().map(|event| model.paths[event.0 as usize].clone()).collect();
    Some((segment, paths))
}

/// 🧠️ Remembers a segment with the events (path, clock, end offset) read from it.
pub(crate) fn remember(key: &str, mut segment: Segment, events: Vec<(String, u64, u64)>) {
    let mut guard = lock();
    let Some(model) = guard.as_mut() else { return };
    segment.events.extend(events.into_iter().map(|(path, millis, end)| {
        let at = *model.index.entry(path.clone()).or_insert_with(|| { model.paths.push(path); model.paths.len() as u32 - 1 });
        (at, millis, end)
    }));
    model.segments.insert(key.to_owned(), segment);
    model.dirty = true;
}

/// 📖️ A stored fact about one file or directory (an attestation, the heads listing) when its size and modification time still match; marks it as used by this run.
pub(crate) fn blob(key: &str, size: u64, modified: u64) -> Option<Value> {
    let mut guard = lock();
    let model = guard.as_mut()?;
    model.seen.insert(key.to_owned());
    model.blobs.get(key).filter(|(known_size, known_modified, _)| *known_size == size && *known_modified == modified).map(|(_, _, value)| value.clone())
}

/// 🧠️ Remembers a fact about one file or directory together with the size and modification time it was read at.
pub(crate) fn remember_blob(key: &str, size: u64, modified: u64, value: Value) {
    let mut guard = lock();
    let Some(model) = guard.as_mut() else { return };
    model.seen.insert(key.to_owned());
    model.blobs.insert(key.to_owned(), (size, modified, value));
    model.dirty = true;
}

/// 🕰️ The modification time of a file in nanoseconds since the epoch.
pub(crate) fn nanos(metadata: &std::fs::Metadata) -> u64 { metadata.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |span| span.as_nanos() as u64) }

/// 📏️ Counts bytes read from segment files, for tests and the profile.
pub(crate) fn note_read(bytes: u64) { READ_BYTES.fetch_add(bytes, Ordering::Relaxed); }

/// 📏️ The bytes read from segment files so far.
pub(crate) fn read_bytes() -> u64 { READ_BYTES.load(Ordering::Relaxed) }

/// 💾️ Writes the model when it changed: only the segments this run used stay (a vanished or passed segment is dropped), atomically, and not at all above `maximum` bytes.
pub(crate) fn save(maximum: usize) -> io::Result<()> {
    let mut guard = lock();
    let Some(model) = guard.as_mut() else { return Ok(()) };
    let kept = model.segments.keys().chain(model.blobs.keys()).filter(|key| model.seen.contains(*key)).count();
    if !model.dirty && kept == model.segments.len() + model.blobs.len() { return Ok(()); }
    let mut paths: Vec<&String> = Vec::new();
    let mut remap: HashMap<u32, u32> = HashMap::new();
    let mut segments = serde_json::Map::new();
    for (key, segment) in model.segments.iter().filter(|(key, _)| model.seen.contains(*key)) {
        let events: Vec<Value> = segment.events.iter().map(|event| {
            let at = *remap.entry(event.0).or_insert_with(|| { paths.push(&model.paths[event.0 as usize]); paths.len() as u32 - 1 });
            json!([at, event.1, event.2])
        }).collect();
        segments.insert(key.clone(), json!({"size": segment.size, "modified": segment.modified, "complete": segment.complete, "events": events}));
    }
    let blobs: serde_json::Map<String, Value> = model.blobs.iter().filter(|(key, _)| model.seen.contains(*key)).map(|(key, (size, modified, value))| (key.clone(), json!({"size": size, "modified": modified, "value": value}))).collect();
    let text = json!({"version": 1, "paths": paths, "segments": segments, "blobs": blobs}).to_string();
    if text.len() > maximum { return Ok(()); }
    let temporary = model.file.with_extension(format!("{}.tmp", std::process::id()));
    if let Some(parent) = model.file.parent() { std::fs::create_dir_all(parent)?; }
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, &model.file).inspect_err(|_| { let _ = std::fs::remove_file(&temporary); })?;
    model.dirty = false;
    Ok(())
}

/// 🧹️ Forgets the bound model and the read counter.
#[cfg(test)]
pub(crate) fn unbind() { *lock() = None; READ_BYTES.store(0, Ordering::Relaxed); }
