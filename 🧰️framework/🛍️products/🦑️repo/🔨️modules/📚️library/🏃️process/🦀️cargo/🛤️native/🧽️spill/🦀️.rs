//! 🧽️ Bounds the spill folder of a cache root (`w/spill`, the objects of a unit the host store refused until the fleet upload has read them) to what its volume can spare, least recently used entries first. The rule is the one authored in the unit cache schema; the vectors and the Python oracle are the ones of the TypeScript owner.
//! @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧽️spill-bound/🟦️.ts
//! @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json

use semio_framework_repo_cargo_lanes as lanes;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json")).expect("unit cache schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn number(name: &str) -> u64 { policy()["spill"][name].as_u64().expect("spill policy number") }

/// 📏️ What the spill folder may hold: at most `maximumBytes`, `sharePercent` of its volume, and what leaves `keepFreePercent` of the volume free once the spill counts as room it already uses.
pub fn bound_bytes(total_bytes: u64, available_bytes: u64, spill_bytes: u64) -> u64 {
    let share = u128::from(total_bytes) * u128::from(number("sharePercent")) / 100;
    let keep = i128::from(spill_bytes) + i128::from(available_bytes) - (u128::from(total_bytes) * u128::from(number("keepFreePercent")) / 100) as i128;
    i128::from(number("maximumBytes")).min(share as i128).min(keep).max(0) as u64
}

/// 💧️ One spilled object: its name, size and last use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object { pub sha256: String, pub bytes: u64, pub used_ms: u64 }

/// 💧️ One spilled entry: its key, its last use and the objects it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry { pub key: String, pub used_ms: u64, pub objects: Vec<String> }

/// 🗓️ What leaves the folder: entries in eviction order, objects sorted by name, and the bytes of the objects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan { pub entries: Vec<String>, pub objects: Vec<String>, pub bytes: u64 }

/// 🧮️ Plans what leaves the folder: objects no entry names, entries without any object, then the least recently used entries (and the objects nothing else names) until the rest fits `bound_bytes`; whatever was used within `protectMilliseconds` stays.
pub fn plan(now_ms: u64, bound_bytes: u64, objects: &[Object], entries: &[Entry]) -> Plan {
    let protect = now_ms as i128 - i128::from(number("protectMilliseconds"));
    let mut present: BTreeMap<&str, &Object> = objects.iter().map(|row| (row.sha256.as_str(), row)).collect();
    let used_of = |entry: &Entry| entry.objects.iter().filter_map(|name| objects.iter().find(|row| &row.sha256 == name)).map(|row| row.used_ms).chain(std::iter::once(entry.used_ms)).max().unwrap_or(0);
    let mut refs: HashMap<&str, i64> = HashMap::new();
    for entry in entries { for name in entry.objects.iter().collect::<BTreeSet<_>>() { *refs.entry(name.as_str()).or_insert(0) += 1; } }
    let (mut gone_objects, mut gone_entries) = (Vec::<String>::new(), Vec::<String>::new());
    let (mut total, mut bytes) = (objects.iter().map(|row| i128::from(row.bytes)).sum::<i128>(), 0u64);
    let mut drop = |name: &str, present: &mut BTreeMap<&str, &Object>, total: &mut i128| {
        if let Some(row) = present.remove(name) { gone_objects.push(name.to_owned()); *total -= i128::from(row.bytes); bytes += row.bytes; }
    };
    for row in objects { if !refs.contains_key(row.sha256.as_str()) && (row.used_ms as i128) < protect { drop(&row.sha256, &mut present, &mut total); } }
    let mut kept: Vec<&Entry> = Vec::new();
    for entry in entries {
        if (used_of(entry) as i128) < protect && !entry.objects.iter().any(|name| present.contains_key(name.as_str())) { gone_entries.push(entry.key.clone()); } else { kept.push(entry); }
    }
    let mut stale: Vec<&Entry> = kept.into_iter().filter(|row| (used_of(row) as i128) < protect).collect();
    stale.sort_by(|left, right| used_of(left).cmp(&used_of(right)).then_with(|| left.key.cmp(&right.key)));
    for entry in stale {
        if total <= i128::from(bound_bytes) { break; }
        gone_entries.push(entry.key.clone());
        for name in entry.objects.iter().collect::<BTreeSet<_>>() {
            let left = refs.get(name.as_str()).copied().unwrap_or(1) - 1;
            refs.insert(name.as_str(), left);
            if left == 0 { drop(name, &mut present, &mut total); }
        }
    }
    gone_objects.sort();
    Plan { entries: gone_entries, objects: gone_objects, bytes }
}

/// 🧽️ What one pruning of the folder did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pruned { pub bound_bytes: u64, pub kept_bytes: u64, pub removed_bytes: u64, pub removed_entries: u64, pub removed_objects: u64 }

/// 🧽️ What a pruning is asked: the clock, the bytes the caller is about to write, an explicit bound (else the bound of the volume) and the entries that wait for their upload, which are never removed with their objects.
#[derive(Default)]
pub struct Options<'a> { pub now_ms: u64, pub incoming_bytes: u64, pub bound_bytes: Option<u64>, pub keep_keys: Option<&'a HashSet<String>> }

fn digest(name: &str) -> bool { name.len() == 64 && name.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }
fn names(path: &Path) -> Vec<String> { std::fs::read_dir(path).map(|rows| rows.flatten().filter_map(|row| row.file_name().to_str().map(str::to_owned)).collect()).unwrap_or_default() }
fn modified_ms(path: &Path) -> Option<u64> { Some(std::fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64) }

/// 📍️ The spill folder of a cache root.
pub fn directory(root: &Path) -> std::path::PathBuf { root.join(policy()["layout"]["temporary"].as_str().expect("temporary directory")).join("spill") }

/// 🧽️ Bounds the spill folder of `root`: stale temporary files go, then the plan of the objects and entries found.
pub fn prune(root: &Path, options: &Options<'_>) -> Pruned {
    let (folder, entry_folder) = (directory(root), directory(root).join("entries"));
    let (mut objects, mut entries, mut removed_bytes) = (Vec::<Object>::new(), Vec::<Entry>::new(), 0u64);
    for path in [&folder, &entry_folder] {
        for name in names(path) {
            let file = path.join(&name);
            if digest(&name) && path == &folder { if let Ok(stat) = std::fs::metadata(&file) { if stat.is_file() { objects.push(Object { sha256: name, bytes: stat.len(), used_ms: modified_ms(&file).unwrap_or(0) }); } } continue; }
            if name.ends_with(".tmp") { if let (Ok(stat), Some(at)) = (std::fs::metadata(&file), modified_ms(&file)) { if options.now_ms.saturating_sub(at) > number("temporaryMilliseconds") && std::fs::remove_file(&file).is_ok() { removed_bytes += stat.len(); } } }
        }
    }
    for name in names(&entry_folder).into_iter().filter(|row| row.ends_with(".json")) {
        let path = entry_folder.join(&name);
        let Some(entry) = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
        let mut named: Vec<String> = entry["outputs"].as_array().map(|rows| rows.iter().filter_map(|row| row["sha256"].as_str().map(str::to_owned)).collect()).unwrap_or_default();
        named.extend(["stdout", "stderr"].iter().filter_map(|field| entry[*field].as_str().map(str::to_owned)));
        entries.push(Entry { key: name[..name.len() - 5].to_owned(), used_ms: modified_ms(&path).unwrap_or(0), objects: named });
    }
    let held: u64 = objects.iter().map(|row| row.bytes).sum();
    let bound = options.bound_bytes.unwrap_or_else(|| {
        let mut probe = folder.clone();
        while !probe.exists() && probe.parent().is_some() { probe = probe.parent().map(Path::to_path_buf).unwrap_or_default(); }
        lanes::volume_bytes(&probe).map_or(number("maximumBytes"), |(total, free)| bound_bytes(total, free, held))
    });
    let mut planned = plan(options.now_ms, bound.saturating_sub(options.incoming_bytes), &objects, &entries);
    if let Some(keep) = options.keep_keys.filter(|keep| !keep.is_empty()) {
        let shielded: HashSet<&String> = entries.iter().filter(|row| keep.contains(&row.key)).flat_map(|row| row.objects.iter()).collect();
        planned.entries.retain(|key| !keep.contains(key));
        planned.objects.retain(|name| !shielded.contains(name));
        planned.bytes = planned.objects.iter().filter_map(|name| objects.iter().find(|row| &row.sha256 == name)).map(|row| row.bytes).sum();
    }
    for key in &planned.entries { let _ = std::fs::remove_file(entry_folder.join(format!("{key}.json"))); }
    for name in &planned.objects { let _ = std::fs::remove_file(folder.join(name)); }
    Pruned { bound_bytes: bound, kept_bytes: held - planned.bytes, removed_bytes: removed_bytes + planned.bytes, removed_entries: planned.entries.len() as u64, removed_objects: planned.objects.len() as u64 }
}
