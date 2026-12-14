//! 🧮️ The operations of a store that need no worktree: folding the journal into one manifest, writing a snapshot of it and compacting the own part of the store. Twin of `foldStoreV1`, `snapshotV1` and `compactV1` of `./🟦️.ts`.
//! @see ./🟦️.ts

use semio_framework_replica_journal::{
    blob::blob_path,
    event::{is_sha, Cursor, Entry, Operation},
    fold::fold_events,
    hlc::{is_origin, parse_hlc, wins},
    read::{read_event_spans, read_head},
    reclaim::reclaim_staging,
    snapshot::{read_newest_snapshot, write_snapshot},
    store::store_paths,
    Cancelled, Error,
};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, io, path::{Path, PathBuf}, time::UNIX_EPOCH};

const FUTURE_MILLISECONDS: u64 = 60_000;
const STALE_STAGING_MILLISECONDS: u64 = 6 * 3_600_000;

/// 🧮️ The store folded to one manifest: the newest snapshot, then every event behind its cursors; `incomplete` when an origin cannot be read any more (its journal was compacted past the cursor and no snapshot covers it), so nothing may be deleted on this fold.
pub struct Folded { pub manifest: HashMap<String, Entry>, pub cursors: BTreeMap<String, Cursor>, pub hlc: String, pub incomplete: bool }

fn gone(error: &Error) -> bool { matches!(error, Error::Io(io) if io.kind() == io::ErrorKind::NotFound) }

/// 🗂️ The origins of a store: the directories of `origins`, sorted.
pub fn list_origins(store: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(store_paths(store).origins).into_iter().flatten().flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| is_origin(name)).collect();
    found.sort();
    found
}

fn ahead(cursor: &Cursor, other: Option<&Cursor>) -> bool { other.is_none_or(|other| cursor.segment > other.segment || (cursor.segment == other.segment && cursor.bytes > other.bytes)) }

/// 🧮️ Folds the store; `progress` is told `(done, total)` origins, `now` is the wall clock in milliseconds.
pub fn fold_store(store: &Path, now: &dyn Fn() -> u64, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(usize, usize)) -> Result<Folded, Error> {
    let newest = read_newest_snapshot(store, None, &HashMap::<String, Entry>::new, cancelled)?;
    let (mut manifest, mut cursors, mut hlc) = match newest { Some(found) => (found.manifest, found.cursors, found.hlc), None => (HashMap::new(), BTreeMap::new(), String::new()) };
    let (origins, mut incomplete) = (list_origins(store), false);
    for (index, origin) in origins.iter().enumerate() {
        if read_head(store, origin)?.is_none() { continue; }
        let mut recovered = false;
        loop {
            let before = cursors.get(origin).copied();
            let read = match read_event_spans(store, origin, before, Some(1), None, None, cancelled) {
                Ok(read) => read,
                Err(error) if gone(&error) => {
                    let own = if recovered { None } else { read_newest_snapshot(store, None, &HashMap::<String, Entry>::new, cancelled)? };
                    recovered = true;
                    let boundary = own.as_ref().and_then(|found| found.cursors.get(origin).copied());
                    match (own, boundary) {
                        (Some(found), Some(boundary)) if before.is_none_or(|at| at.segment < boundary.segment || (at.segment == boundary.segment && at.bytes < boundary.bytes)) => {
                            for (path, entry) in found.manifest { if wins(&entry.hlc, manifest.get(&path).map(|held| held.hlc.as_str())) { manifest.insert(path, entry); } }
                            for (other, cursor) in found.cursors { if ahead(&cursor, cursors.get(&other)) { cursors.insert(other, cursor); } }
                            if found.hlc > hlc { hlc = found.hlc; }
                            continue;
                        }
                        _ => { incomplete = true; break; }
                    }
                }
                Err(error) => return Err(error),
            };
            let limit = now().saturating_add(FUTURE_MILLISECONDS);
            let stop = read.events.iter().position(|event| parse_hlc(&event.hlc).is_ok_and(|parsed| parsed.ms > limit));
            let (taken, cursor) = match stop { None => (read.events.len(), Some(read.cursor)), Some(at) => (at, if at == 0 { before } else { Some(read.ends[at - 1]) }) };
            fold_events(&mut manifest, &read.events[..taken]);
            for event in &read.events[..taken] { if event.hlc > hlc { hlc = event.hlc.clone(); } }
            if let Some(cursor) = cursor { cursors.insert(origin.clone(), cursor); }
            let after = cursors.get(origin).copied();
            if stop.is_some() || after.is_none() || before == after { break; }
        }
        progress(index + 1, origins.len());
    }
    Ok(Folded { manifest, cursors, hlc, incomplete })
}

/// 📸️ What a snapshot run made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot { pub file: PathBuf, pub hlc: String, pub entries: usize, pub created: bool }

/// 📸️ Writes the snapshot of the folded store as `snapshots/<origin>/<hlc>.json`; `None` for an empty store or one that needs a rejoin.
pub fn snapshot(store: &Path, origin: &str, now: &dyn Fn() -> u64, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(usize, usize)) -> Result<Option<Snapshot>, Error> {
    semio_framework_replica_journal::hlc::require_origin(origin)?;
    let folded = fold_store(store, now, cancelled, progress)?;
    if folded.incomplete { return Ok(None); }
    snapshot_of(store, origin, &folded, cancelled)
}

/// 📸️ Writes the snapshot of an already folded store (the caller checked `incomplete`); `None` for an empty fold, the existing file when the snapshot of this hlc is already there.
pub fn snapshot_of(store: &Path, origin: &str, folded: &Folded, cancelled: Cancelled<'_>) -> Result<Option<Snapshot>, Error> {
    if folded.hlc.is_empty() || folded.manifest.is_empty() { return Ok(None); }
    let existing = store_paths(store).snapshots.join(origin).join(format!("{}.json", folded.hlc));
    if existing.exists() { return Ok(Some(Snapshot { file: existing, hlc: folded.hlc.clone(), entries: folded.manifest.len(), created: false })); }
    let file = write_snapshot(store, origin, &folded.hlc, &folded.manifest, &folded.cursors, cancelled)?;
    Ok(Some(Snapshot { file, hlc: folded.hlc.clone(), entries: folded.manifest.len(), created: true }))
}

/// 🗜️ What a compaction removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compacted { pub snapshot: Option<Snapshot>, pub segments: u64, pub blobs: u64, pub snapshots: u64, pub staging: u64, pub bytes: u64 }

fn modified_ms(info: &fs::Metadata) -> f64 { info.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs_f64() * 1000.0) }

fn remove_old(file: &Path, limit: f64, bytes: &mut u64) -> Result<bool, Error> {
    let info = match fs::metadata(file) { Ok(info) => info, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false), Err(error) => return Err(error.into()) };
    if modified_ms(&info) > limit { return Ok(false); }
    match fs::remove_file(file) { Ok(()) => { *bytes += info.len(); Ok(true) } Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false), Err(error) => Err(error.into()) }
}

fn snapshot_cursor(file: &Path, origin: &str) -> Option<Cursor> {
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
    let cursor = &value["cursors"][origin];
    Some(Cursor { segment: cursor["segment"].as_u64()?, bytes: cursor["bytes"].as_u64()? })
}

fn referenced_since(store: &Path, seen: &mut BTreeMap<String, Cursor>, into: &mut HashSet<String>, cancelled: Cancelled<'_>) -> Result<bool, Error> {
    for origin in list_origins(store) {
        loop {
            let before = seen.get(&origin).copied().unwrap_or_default();
            let read = match read_event_spans(store, &origin, Some(before), Some(1), None, None, cancelled) { Ok(read) => read, Err(error) if gone(&error) => return Ok(false), Err(error) => return Err(error) };
            for event in &read.events { match &event.operation { Operation::Put { sha256, .. } => { into.insert(sha256.clone()); } Operation::Delete => { if let Some(base) = &event.base { into.insert(base.clone()); } } _ => {} } }
            seen.insert(origin.clone(), read.cursor);
            if read.cursor == before { break; }
        }
    }
    Ok(true)
}

/// 🗜️ Compacts the own part of a store: writes a snapshot, then deletes this origin's sealed segments below the snapshot cursor and its older snapshots, and with `collect_blobs` the blobs no entry of the folded manifest references, all only when older than `retention_days`; another origin's directory is never touched.
pub fn compact(store: &Path, origin: &str, retention_days: u64, collect_blobs: bool, now: &dyn Fn() -> u64, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(usize, usize)) -> Result<Compacted, Error> {
    semio_framework_replica_journal::hlc::require_origin(origin)?;
    let made = snapshot(store, origin, now, cancelled, progress)?;
    let (limit, paths) = (now() as f64 - retention_days as f64 * 86_400_000.0, store_paths(store));
    let (mut segments, mut blobs, mut snapshots, mut bytes) = (0u64, 0u64, 0u64, 0u64);
    let staging = reclaim_staging(store, None, Some(STALE_STAGING_MILLISECONDS), now());
    bytes += staging.bytes;
    let Some(made_snapshot) = made.clone() else { return Ok(Compacted { snapshot: made, segments, blobs, snapshots, staging: staging.files, bytes }) };
    let folded = fold_store(store, now, cancelled, &mut |_, _| {})?;
    let mut incomplete = folded.incomplete;
    if let (Some(own), false) = (snapshot_cursor(&made_snapshot.file, origin), incomplete) {
        let directory = paths.origins.join(origin).join("segments");
        for item in fs::read_dir(&directory).into_iter().flatten().flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            let number = name.strip_suffix(".jsonl").filter(|digits| digits.len() == 12 && digits.bytes().all(|byte| byte.is_ascii_digit())).and_then(|digits| digits.parse::<u64>().ok());
            if number.is_some_and(|number| number < own.segment) && remove_old(&item.path(), limit, &mut bytes)? { segments += 1; }
        }
    }
    let owned = paths.snapshots.join(origin);
    let mut names: Vec<String> = fs::read_dir(&owned).into_iter().flatten().flatten().map(|item| item.file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with(".json")).collect();
    names.sort();
    for name in &names[..names.len().saturating_sub(2)] { if remove_old(&owned.join(name), limit, &mut bytes)? { snapshots += 1; } }
    if collect_blobs {
        let mut referenced: HashSet<String> = folded.manifest.values().filter_map(|entry| match &entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None }).collect();
        semio_framework_replica_delete_breaker::ledger::trash_hashes(store, now(), semio_framework_replica_delete_breaker::ledger::trash_retention_ms(), &mut |sha| { referenced.insert(sha.to_owned()); })?;
        let mut seen = folded.cursors.clone();
        let prefixes: Vec<String> = fs::read_dir(&paths.blobs).into_iter().flatten().flatten().map(|item| item.file_name().to_string_lossy().into_owned()).filter(|name| name.len() == 2 && name.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).collect();
        for (done, prefix) in prefixes.iter().enumerate() {
            let mut doomed: Vec<PathBuf> = Vec::new();
            for item in fs::read_dir(paths.blobs.join(prefix)).into_iter().flatten().flatten() {
                let name = item.file_name().to_string_lossy().into_owned();
                if !is_sha(&name) || referenced.contains(&name) { continue; }
                if fs::metadata(item.path()).is_ok_and(|info| modified_ms(&info) <= limit) { doomed.push(item.path()); }
            }
            if !doomed.is_empty() {
                if !referenced_since(store, &mut seen, &mut referenced, cancelled)? { incomplete = true; }
                for file in doomed {
                    if incomplete { break; }
                    let name = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                    if !referenced.contains(&name) && blob_path(store, &name).is_ok_and(|path| path == file) && remove_old(&file, limit, &mut bytes)? { blobs += 1; }
                }
            }
            progress(done + 1, prefixes.len());
        }
    }
    Ok(Compacted { snapshot: made, segments, blobs, snapshots, staging: staging.files, bytes })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
