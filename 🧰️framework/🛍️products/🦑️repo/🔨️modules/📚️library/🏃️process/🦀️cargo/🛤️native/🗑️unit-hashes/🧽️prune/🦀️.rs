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

/// 🕳️ One dropped entry: why it goes (`unreadable`, `malformed` or `missing`), the role and digest of the missed object, and whether a second look finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cause { pub cause: &'static str, pub role: Option<&'static str>, pub digest: Option<String> }

const EXAMPLES: usize = 16;
const TAIL: u64 = 4096;

/// ⚖️ Pure rule, shared with the script pruner through its vectors: why a parsed entry goes, `None` when every object it names is there.
pub fn why(store: &Store, entry: &Value) -> Option<Cause> {
    let none = Some(Cause { cause: "malformed", role: None, digest: None });
    let Some(digests) = references(entry) else { return none };
    if digests.iter().any(|digest| !is_digest(digest)) { return none; }
    let outputs = digests.len() - ["stdout", "stderr"].iter().filter(|name| entry.get(**name).and_then(Value::as_str).is_some()).count();
    let streams = ["stdout", "stderr"].into_iter().filter(|name| entry.get(*name).and_then(Value::as_str).is_some());
    let roles = std::iter::repeat("output").take(outputs).chain(streams);
    roles.zip(digests).find(|(_, digest)| store.forms(digest).is_empty()).map(|(role, digest)| Cause { cause: "missing", role: Some(role), digest: Some(digest) })
}

fn last_collection(store: &Store) -> (Value, Value) {
    use std::io::{Read, Seek, SeekFrom};
    let row = std::fs::File::open(store.root.join("v1").join("guard-collections.jsonl")).ok().and_then(|mut file| {
        let size = file.metadata().ok()?.len();
        file.seek(SeekFrom::Start(size.saturating_sub(TAIL))).ok()?;
        let mut text = Vec::new();
        file.read_to_end(&mut text).ok()?;
        serde_json::from_str::<Value>(String::from_utf8_lossy(&text).trim_end().lines().last()?).ok()
    });
    let number = |name: &str| row.as_ref().and_then(|row| row[name].as_u64()).map_or(Value::Null, Value::from);
    (number("capBytes"), number("reserveBytes"))
}

fn record_losses(root: &Path, store: &Store, now_ms: u64, removed: u64, losses: &[Value]) {
    use std::io::Write;
    if removed == 0 { return; }
    let (cap, reserve) = last_collection(store);
    let free = super::lanes::volume_bytes(&store.root).map(|(_, free)| free);
    let line = format!("{}\n", serde_json::json!({"version": 1, "atMs": now_ms, "pid": std::process::id(), "pruner": "native", "store": store.root.to_string_lossy(), "freeBytes": free, "capBytes": cap, "reserveBytes": reserve, "removed": removed, "losses": losses}));
    let file = root.join(text("lookupsDirectory")).join(text("lossesFile"));
    let _ = std::fs::create_dir_all(root.join(text("lookupsDirectory")));
    if std::fs::metadata(&file).is_ok_and(|meta| meta.len() + line.len() as u64 > number("historyMaximumFileBytes")) { let _ = std::fs::rename(&file, file.with_extension("1.jsonl")); }
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(&file).and_then(|mut handle| handle.write_all(line.as_bytes()));
}

fn dead(path: &Path, now_ms: u64, maximum_ms: u64) -> bool {
    let Ok(modified) = std::fs::metadata(path).and_then(|meta| meta.modified()) else { return false };
    let at = modified.duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    now_ms.saturating_sub(at) > maximum_ms && std::fs::remove_file(path).is_ok()
}

fn names(path: &Path) -> Vec<String> { std::fs::read_dir(path).map(|rows| rows.filter_map(|row| row.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default() }

/// 🧽️ Drops entries that lost an object, unreadable entries, empty entry directories, placements of dead writers and old temporary files; the removed entries are recorded in the eviction log.
pub fn entries(root: &Path, store: &Store, now_ms: u64) -> Pruned {
    let mut pruned = Pruned::default();
    let mut losses = Vec::new();
    for kind in ["entriesDirectory", "runsDirectory"] {
        let base = root.join(text(kind));
        for shard in names(&base) {
            for key in names(&base.join(&shard)) {
                let directory = base.join(&shard).join(&key);
                for file in names(&directory) {
                    let path = directory.join(&file);
                    if file.ends_with(text("placementSuffix")) { if dead(&path, now_ms, number("deadPlacementMilliseconds")) { pruned.temporary += 1; } continue; }
                    let entry = std::fs::read_to_string(&path).ok().and_then(|body| serde_json::from_str::<Value>(&body).ok());
                    let Some(cause) = entry.map_or(Some(Cause { cause: "unreadable", role: None, digest: None }), |entry| why(store, &entry)) else { continue };
                    let again = cause.digest.as_ref().is_some_and(|digest| !store.forms(digest).is_empty());
                    if std::fs::remove_file(&path).is_ok() {
                        pruned.entries += 1;
                        if losses.len() < EXAMPLES { losses.push(serde_json::json!({"entry": format!("{}/{shard}/{key}/{file}", text(kind)), "cause": cause.cause, "role": cause.role, "digest": cause.digest, "again": again})); }
                    }
                }
                if names(&directory).is_empty() { let _ = std::fs::remove_dir_all(&directory); }
            }
        }
    }
    for name in names(&root.join(text("temporaryDirectory"))) { if dead(&root.join(text("temporaryDirectory")).join(name), now_ms, number("deadPlacementMilliseconds")) { pruned.temporary += 1; } }
    super::apply::record_eviction(root, &[("entries", pruned.entries)]);
    record_losses(root, store, now_ms, pruned.entries, &losses);
    pruned
}
