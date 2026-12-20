//! 🔭️ The state the drift audit keeps between its slices: the checkpoint of the rolling cycle and of the puts the stale-writer guard holds, both below the boot directory of the worktree, so they survive a restart.
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `DriftAuditPolicy`

use semio_framework_replica_journal::event::{Event, Operation};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

/// 🪝️ The checkpoint of the puts the stale-writer guard holds (path to the newest held put), below the boot directory of the worktree: it survives a restart, so a receive-only restart adopts what an earlier process held.
pub const HOLDS_FILE: &str = ".cache/f/boot/stale-holds.json";

/// 🔭️ The checkpoint of the drift audit, below the boot directory of the worktree: cursor, cycle clock and counters survive a restart.
pub const DRIFT_FILE: &str = ".cache/f/boot/drift-audit.json";

/// 🔭️ What one slice of the drift audit did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DriftSlice { pub looked: u64, pub restored: u64, pub released: u64 }

/// 🔭️ The checkpoint of the rolling drift audit: its cursor, its cycle clock, the wall clock of the last slice that looked at a row (`last_ms`, attested as `lastMs`) and the counts of the current cycle and of all cycles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cycle { pub cursor: Option<String>, pub started_ms: Option<u64>, pub finished_ms: Option<u64>, pub last_ms: Option<u64>, pub running: bool, pub cycles: u64, pub restored_total: u64, pub released_total: u64, pub checked: u64, pub matched: u64, pub restored: u64, pub pending: u64, pub recent: u64, pub held: u64, pub skipped: u64, pub bytes: u64 }

impl Cycle {
    pub fn load(file: &std::path::Path) -> Self {
        let Some(value) = fs::read_to_string(file).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()) else { return Self::default() };
        let count = |key: &str| value[key].as_u64().unwrap_or(0);
        Self { cursor: value["cursor"].as_str().map(str::to_owned), started_ms: value["startedMs"].as_u64(), finished_ms: value["finishedMs"].as_u64(), last_ms: value["lastMs"].as_u64(), running: value["running"].as_bool().unwrap_or(false), cycles: count("cycles"), restored_total: count("restoredTotal"), released_total: count("releasedTotal"), checked: count("checked"), matched: count("matched"), restored: count("restored"), pending: count("pending"), recent: count("recent"), held: count("held"), skipped: count("skipped"), bytes: count("bytes") }
    }

    pub fn value(&self) -> Value {
        json!({"version": 1, "cursor": self.cursor, "startedMs": self.started_ms, "finishedMs": self.finished_ms, "lastMs": self.last_ms, "running": self.running, "cycles": self.cycles, "restoredTotal": self.restored_total, "releasedTotal": self.released_total, "checked": self.checked, "matched": self.matched, "restored": self.restored, "pending": self.pending, "recent": self.recent, "held": self.held, "skipped": self.skipped, "bytes": self.bytes})
    }

    pub fn save(&self, file: &std::path::Path) {
        let temp = file.with_extension("json.tmp");
        if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, self.value().to_string()).is_ok() { let _ = fs::rename(&temp, file); }
    }

    pub fn begin(&mut self, now: u64) {
        *self = Self { cycles: self.cycles, restored_total: self.restored_total, released_total: self.released_total, started_ms: Some(now), last_ms: self.last_ms, running: true, ..Self::default() };
    }
}

pub fn load_holds(file: &Path) -> BTreeMap<String, Event> {
    let rows = fs::read_to_string(file).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["holds"].as_array().cloned()).unwrap_or_default();
    rows.iter().filter_map(|row| {
        let (path, hlc) = (row["path"].as_str()?, row["hlc"].as_str()?);
        let operation = Operation::Put { sha256: row["sha256"].as_str()?.to_owned(), bytes: row["bytes"].as_u64()?, executable: row["executable"].as_bool().unwrap_or(false) };
        Some((path.to_owned(), Event { hlc: hlc.to_owned(), path: path.to_owned(), operation, base: None, kind: None }))
    }).collect()
}

pub fn save_holds(file: &Path, held: &BTreeMap<String, Event>) {
    let rows: Vec<Value> = held.values().filter_map(|event| match &event.operation { Operation::Put { sha256, bytes, executable } => Some(json!({"path": event.path, "hlc": event.hlc, "sha256": sha256, "bytes": bytes, "executable": executable})), _ => None }).collect();
    let temp = file.with_extension("json.tmp");
    if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, json!({"version": 1, "holds": rows}).to_string()).is_ok() { let _ = fs::rename(&temp, file); }
}
