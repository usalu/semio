//! ⚖️ The pure decisions of whole recomputable retirement.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🔣️.json

use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

static WHOLE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("retirement schema"));
static DIRECTORY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../📁️directory/🧬️schema/🔣️.json")).expect("directory schema"));
static STORAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("storage schema"));

fn directory() -> &'static Value { &DIRECTORY["definitions"]["Protocol"]["const"] }

/// 🧾️ Why a journal does or does not admit whole retirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict { Admitted, LaneCharges, Empty, PersistentState, ForeignCharge, IncompleteCharge }

impl Verdict {
    pub fn name(self) -> &'static str {
        match self { Self::Admitted => "admitted", Self::LaneCharges => "lane-charges", Self::Empty => "empty", Self::PersistentState => "persistent-state", Self::ForeignCharge => "foreign-charge", Self::IncompleteCharge => "incomplete-charge" }
    }
}

fn recomputable(row: &Value) -> bool {
    let rule = &WHOLE["definitions"]["Allocation"];
    let Some(object) = row.as_object() else { return false };
    let required = rule["required"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let kinds = rule["properties"]["kind"]["enum"].as_array().into_iter().flatten();
    object.len() == required.clone().count() && required.clone().all(|key| object.contains_key(key))
        && ["id", "owner"].iter().all(|key| object[*key].as_str().is_some_and(|text| !text.is_empty()))
        && kinds.into_iter().any(|kind| *kind == object["kind"])
        && object["bytes"].as_u64().is_some_and(|bytes| bytes >= 1)
        && object["phase"] == rule["properties"]["phase"]["const"]
}

/// 🛤️ Whether every row is a complete committed `compiler-workspace` lane charge with its own id and owner.
fn lane_charges(rows: &[Value]) -> bool {
    let unique = |key: &str| rows.iter().filter_map(|row| row[key].as_str()).collect::<std::collections::HashSet<_>>().len() == rows.len();
    rows.iter().all(|row| recomputable(row) && row["kind"] == "compiler-workspace") && unique("id") && unique("owner")
}

/// 🧾️ Classifies the allocations of a journal.
pub fn verdict(rows: &[Value]) -> Verdict {
    if rows.is_empty() { Verdict::Empty }
    else if rows.iter().any(|row| row["kind"] == "persistent-state") { Verdict::PersistentState }
    else if rows.len() > 1 { if lane_charges(rows) { Verdict::LaneCharges } else { Verdict::ForeignCharge } }
    else if recomputable(&rows[0]) { Verdict::Admitted }
    else { Verdict::IncompleteCharge }
}

/// ✅️ Whether the journal holds exactly one committed recomputable charge.
pub fn allocation_admitted(rows: &[Value]) -> bool { verdict(rows) == Verdict::Admitted }

/// 🧱️ Whether the journal retires whole: its sole recomputable charge or every build lane charge together.
pub fn whole_retirable(rows: &[Value]) -> bool { matches!(verdict(rows), Verdict::Admitted | Verdict::LaneCharges) }

/// 🧮️ Whether `remaining` is an exact subset of `expected`: every remaining path appears once with the expected stamp, and the expected paths are unique.
pub fn subset(expected: &[(String, String)], remaining: &[(String, String)]) -> bool {
    let map: HashMap<&str, &str> = expected.iter().map(|(path, stamp)| (path.as_str(), stamp.as_str())).collect();
    let unique: std::collections::HashSet<&str> = remaining.iter().map(|(path, _)| path.as_str()).collect();
    map.len() == expected.len() && unique.len() == remaining.len() && remaining.iter().all(|(path, stamp)| map.get(path.as_str()) == Some(&stamp.as_str()))
}

/// 🪪️ The physical identity of one terminal entry; the device may change across a reboot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity { pub dev: String, pub ino: String, pub mode: u32 }

/// 🗂️ One terminal manifest entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry { pub path: String, pub directory: bool, pub identity: Identity, pub size: String }

/// 🧬️ One ancestor of the terminal directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ancestor { pub path: String, pub identity: Identity }

/// 🔗️ Whether the remaining entries are the recorded ones: devices may be renumbered consistently, inodes, modes, kinds and sizes may not change.
pub fn binding(expected: &[Entry], actual: &[Entry], recorded: &[Ancestor], current: &[Ancestor]) -> bool {
    let wanted: HashMap<&str, &Entry> = expected.iter().map(|row| (row.path.as_str(), row)).collect();
    let (mut devices, mut reverse): (HashMap<String, String>, HashMap<String, String>) = Default::default();
    let mut same = |a: &Identity, b: &Identity| {
        if a.ino != b.ino || a.mode != b.mode || devices.get(&a.dev).is_some_and(|dev| *dev != b.dev) || reverse.get(&b.dev).is_some_and(|dev| *dev != a.dev) { return false; }
        devices.insert(a.dev.clone(), b.dev.clone());
        reverse.insert(b.dev.clone(), a.dev.clone());
        true
    };
    if recorded.len() != current.len() || !recorded.iter().zip(current).all(|(old, new)| old.path == new.path && same(&old.identity, &new.identity)) { return false; }
    if !actual.iter().all(|row| wanted.get(row.path.as_str()).is_some_and(|old| old.directory == row.directory && old.size == row.size && same(&old.identity, &row.identity))) { return false; }
    let pairs = |rows: &[Entry]| rows.iter().map(|row| (row.path.clone(), format!("[\"{}\",\"{}\",{},\"{}\"]", if row.directory { "directory" } else { "file" }, row.identity.ino, row.identity.mode, row.size))).collect::<Vec<_>>();
    subset(&pairs(expected), &pairs(actual))
}

/// 🧰️ Whether `path` inside a directory capsule is a payload root rather than the skeleton or the journal.
pub fn payload_root(platform: &str, path: &str) -> bool {
    if platform == "darwin" { return false; }
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() == 2 && Some(parts[0]) == directory()["volume"].as_str() && parts[1] != "storage-events.jsonl"
}

/// 📐️ The entries a payload may hold: what the envelope stores at one entry per allocation unit times the slack factor, never below the protocol floor.
pub fn payload_bound(maximum_physical_bytes: u64) -> Result<u64, String> {
    if maximum_physical_bytes < 1 { return Err("Positive physical envelope required".to_owned()); }
    let usage = &directory()["usage"];
    let (block, factor, floor) = (usage["blockBytes"].as_u64().ok_or("block bytes")?, usage["entryFactor"].as_u64().ok_or("entry factor")?, directory()["maximumEntries"].as_u64().ok_or("floor")?);
    Ok(floor.max(maximum_physical_bytes.div_ceil(block) * factor))
}

/// 🧾️ The evidence a retired capsule may leave: its receipt, the platform backing, the mount directory and, on directory partitions, the volume with its journal. `(path, is_directory)` rows.
pub fn evidence(platform: &str, rows: &[(String, bool)]) -> bool {
    if !["darwin", "linux", "win32"].contains(&platform) { return false; }
    let Ok(backing) = semio_framework_native_storage_backend_selection::select(&semio_framework_native_storage_backend_selection::Selection { platform: Some(platform.to_owned()), ..Default::default() }, &semio_framework_native_storage_backend_selection::backends()) else { return false };
    let volume = directory()["volume"].as_str().unwrap_or_default();
    let mut allowed: HashMap<String, bool> = [(String::new(), true), ("image.json".to_owned(), false), (backing.backing_filename, false), (STORAGE["definitions"]["ImageProtocol"]["const"]["mountDirectory"].as_str().unwrap_or_default().to_owned(), true)].into();
    if platform != "darwin" { allowed.insert(volume.to_owned(), true); allowed.insert(format!("{volume}/storage-events.jsonl"), false); }
    rows.iter().all(|(path, is_directory)| allowed.get(path) == Some(is_directory))
}

/// 📏️ Whether the quarantine name of a directory still fits the path bound (UTF-16 units).
pub fn projected_path(directory_units: usize, suffix_units: usize) -> bool { directory_units + ".retired".len() + if suffix_units > 0 { 1 + suffix_units } else { 0 } <= 256 }

/// 🚧️ The refusal for a terminal inventory that crosses a filesystem boundary.
pub fn crossing(shard_mount_point: bool, path: &str) -> String {
    if shard_mount_point { format!("Live image shard must be retired before its partition: {path}") } else { "Terminal capsule crosses filesystem boundary".to_owned() }
}

/// 🔏️ Whether a detached image is still the original: the same inode, an admitted mode and the backing device.
pub fn detached(published_ino: &str, published_mode: u32, underlying_ino: u64, underlying_mode: u32, underlying_dev: u64, backing_dev: u64) -> bool {
    underlying_ino.to_string() == published_ino && semio_framework_native_storage_mount_directory::mode_admitted(published_mode, underlying_mode) && underlying_dev == backing_dev
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
