//! 🧽️ Prunes the entry index of a unit cache root: entries that lost an object (the host store collected it behind the entry, or it was removed by hand), unreadable entries, empty entry directories and the placements and temporary files of writers that died.
//! @see ../🧬️schema/🔣️.json
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts
//! @see https://doc.rust-lang.org/std/fs/fn.read_dir.html

use semio_framework_repo_cas_reclaim::{is_digest, Store};
use serde_json::Value;
use std::path::Path;

fn rule(name: &str) -> &'static Value { &super::policy()["prune"][name] }
fn text(name: &str) -> &'static str { rule(name).as_str().expect("prune policy word") }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("prune policy number") }

/// 📊️ What one pruning removed: entry files and dead temporary files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pruned { pub entries: u64, pub temporary: u64 }

/// 🔎️ The digests an entry file references (its outputs, standard output and standard error), `None` when the file is no entry.
pub fn references(entry: &Value) -> Option<Vec<String>> {
    let outputs = entry.get("outputs")?.as_array()?;
    let mut digests: Vec<String> = outputs.iter().map(|row| row.get("sha256").and_then(Value::as_str).map(str::to_owned)).collect::<Option<_>>()?;
    for name in ["stdout", "stderr"] { if let Some(digest) = entry.get(name).and_then(Value::as_str) { digests.push(digest.to_owned()); } }
    Some(digests)
}

/// 🕳️ Whether an entry lost an object: one of its referenced digests is no object of the store, neither raw nor packed.
pub fn lost(store: &Store, digests: &[String]) -> bool { digests.iter().any(|digest| !is_digest(digest) || store.forms(digest).is_empty()) }

fn dead(path: &Path, now_ms: u64, maximum_ms: u64) -> bool {
    let Ok(modified) = std::fs::metadata(path).and_then(|meta| meta.modified()) else { return false };
    let at = modified.duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    now_ms.saturating_sub(at) > maximum_ms && std::fs::remove_file(path).is_ok()
}

fn names(path: &Path) -> Vec<String> { std::fs::read_dir(path).map(|rows| rows.filter_map(|row| row.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default() }

/// 🧽️ Drops entries that lost an object, unreadable entries, empty entry directories, placements of dead writers and old temporary files; the removed entries are recorded in the eviction log.
pub fn entries(root: &Path, store: &Store, now_ms: u64) -> Pruned {
    let mut pruned = Pruned::default();
    for kind in ["entriesDirectory", "runsDirectory"] {
        let base = root.join(text(kind));
        for shard in names(&base) {
            for key in names(&base.join(&shard)) {
                let directory = base.join(&shard).join(&key);
                for file in names(&directory) {
                    let path = directory.join(&file);
                    if file.ends_with(text("placementSuffix")) { if dead(&path, now_ms, number("deadPlacementMilliseconds")) { pruned.temporary += 1; } continue; }
                    let gone = std::fs::read_to_string(&path).ok().and_then(|body| serde_json::from_str::<Value>(&body).ok()).and_then(|entry| references(&entry)).is_none_or(|digests| lost(store, &digests));
                    if gone && std::fs::remove_file(&path).is_ok() { pruned.entries += 1; }
                }
                if names(&directory).is_empty() { let _ = std::fs::remove_dir_all(&directory); }
            }
        }
    }
    for name in names(&root.join(text("temporaryDirectory"))) { if dead(&root.join(text("temporaryDirectory")).join(name), now_ms, number("deadPlacementMilliseconds")) { pruned.temporary += 1; } }
    super::apply::record_eviction(root, &[("entries", pruned.entries)]);
    pruned
}
