//! 🔖️ Input stamps: derived values cached by path, modification time and size, never trusted while the file is still racy.

use super::policy::POLICY;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// 🔖️ The stamp of one file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp { pub mtime: u128, pub size: u64 }

/// 🔖️ Reads the stamp of a regular file, `None` when absent or not a regular file.
pub fn stamp_of(path: &Path) -> Option<Stamp> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() { return None; }
    let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(Stamp { mtime, size: meta.len() })
}

fn now_nanos() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos()) }

/// 🔖️ Whether a stamp is old enough that an unchanged stamp proves unchanged content.
pub fn settled(stamp: Stamp) -> bool { now_nanos().saturating_sub(stamp.mtime) >= u128::from(POLICY.racy_milliseconds) * 1_000_000 }

/// 🔖️ Whether a stamp given as nanoseconds since the epoch is settled.
pub fn settled_nanos(mtime: u128) -> bool { now_nanos().saturating_sub(mtime) >= u128::from(POLICY.racy_milliseconds) * 1_000_000 }

/// 🗃️ The cache of derived values read from the previous run and the entries learned in this run.
#[derive(Default)]
pub struct Stamps { known: HashMap<String, (Stamp, Value)> }

impl Stamps {
    /// 📥️ Loads the cache file; a missing or foreign file is an empty cache.
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default(); };
        let Ok(document) = serde_json::from_str::<Value>(&text) else { return Self::default(); };
        if document["version"] != 1 { return Self::default(); }
        let mut known = HashMap::new();
        for (key, row) in document["entries"].as_object().into_iter().flatten() {
            let (Some(mtime), Some(size)) = (row["mtime"].as_str().and_then(|text| text.parse::<u128>().ok()), row["size"].as_u64()) else { continue; };
            known.insert(key.clone(), (Stamp { mtime, size }, row["value"].clone()));
        }
        Self { known }
    }

    /// 🔎️ The cached value of a path when its stamp still equals the recorded one and is settled.
    pub fn reuse(&self, path: &str, stamp: Stamp) -> Option<&Value> {
        self.known.get(path).filter(|(held, _)| *held == stamp && settled(stamp)).map(|(_, value)| value)
    }

    /// 📌️ Replaces the cache with exactly the entries of this run; whether anything differs from the cache held before.
    pub fn replace(&mut self, entries: impl IntoIterator<Item = (String, Stamp, Value)>) -> bool {
        let next: HashMap<String, (Stamp, Value)> = entries.into_iter().filter(|(_, stamp, _)| settled(*stamp)).map(|(path, stamp, value)| (path, (stamp, value))).collect();
        let changed = next != self.known;
        self.known = next;
        changed
    }

    /// 💾️ Writes the cache file atomically.
    pub fn store(&self, path: &Path) -> std::io::Result<()> {
        let entries: serde_json::Map<String, Value> = self.known.iter().map(|(key, (stamp, value))| (key.clone(), json!({"mtime": stamp.mtime.to_string(), "size": stamp.size, "value": value}))).collect();
        let text = serde_json::to_vec(&json!({"version": 1, "entries": entries}))?;
        super::seal::write_atomic(path, &text)
    }

    /// 🔢️ How many entries the cache holds.
    pub fn len(&self) -> usize { self.known.len() }

    /// 🔢️ Whether the cache is empty.
    pub fn is_empty(&self) -> bool { self.known.is_empty() }
}
