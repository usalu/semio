//! 🔢️ The tree epoch: `.cache/f/tree-epoch.json` holds a counter that the daemon raises after every batch of tree changes it observes (local writes) or applies (remote changes), so that a reader asks one small file instead of stat-walking the checkout. The file is replaced atomically; the counter is monotonic across restarts; a reader trusts it only while the record is fresh, running and its process is alive (`trusted`), and falls back to the stat walk otherwise.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_lock::wall_ms;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}};

/// ⏱️ How often the daemon rewrites an unchanged record, and how old a record may be for a reader to trust it.
pub const HEARTBEAT_MILLISECONDS: u64 = 5000;
pub const MAXIMUM_AGE_MILLISECONDS: u64 = 15000;

/// 📄️ What the file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record { pub origin: String, pub pid: u64, pub start_ms: u64, pub epoch: u64, pub running: bool, pub wall_ms: u64 }

/// 📍️ The well-known place of the record under a checkout.
pub fn path(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("tree-epoch.json") }

/// 📖️ Reads the record; an absent or damaged file is `None`.
pub fn read(worktree: &Path) -> Option<Record> {
    let value: Value = serde_json::from_str(&fs::read_to_string(path(worktree)).ok()?).ok()?;
    if value["version"] != 1 { return None; }
    let number = |key: &str| value[key].as_u64();
    let epoch = number("epoch").filter(|epoch| *epoch >= 1)?;
    Some(Record { origin: value["origin"].as_str().filter(|text| !text.is_empty())?.to_owned(), pid: number("pid").filter(|pid| *pid >= 1)?, start_ms: number("startMs")?, epoch, running: match value["state"].as_str()? { "running" => true, "stopped" => false, _ => return None }, wall_ms: number("wallMs")? })
}

/// 🛡️ Whether a reader may take `record.epoch` as the truth about the tree: the record is of a running daemon, not older than `MAXIMUM_AGE_MILLISECONDS`, not from the future, and its process is alive (`alive` is the reader's check of `pid` against `start_ms`).
pub fn trusted(record: &Record, now: u64, alive: bool) -> bool { record.running && alive && record.wall_ms <= now && now - record.wall_ms <= MAXIMUM_AGE_MILLISECONDS }

fn write(worktree: &Path, record: &Record) {
    let file = path(worktree);
    let text = json!({"version": 1, "origin": record.origin, "pid": record.pid, "startMs": record.start_ms, "epoch": record.epoch, "state": if record.running { "running" } else { "stopped" }, "wallMs": record.wall_ms}).to_string();
    let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
    if fs::write(&temporary, text).is_ok() && fs::rename(&temporary, &file).is_err() { let _ = fs::remove_file(&temporary); }
}

/// 🔢️ The writer of one daemon.
pub struct Epoch { worktree: PathBuf, record: Record, changed: bool }

impl Epoch {
    /// 🚀️ Starts after the value of the file it finds (1 without one) and publishes the new identity at once.
    pub fn open(worktree: &Path, origin: &str) -> Self {
        let own = u64::from(std::process::id());
        let start = semio_framework_process_identity::process_start(own).unwrap_or_else(wall_ms);
        let previous = read(worktree).map_or(0, |record| record.epoch);
        let record = Record { origin: origin.to_owned(), pid: own, start_ms: start, epoch: previous + 1, running: true, wall_ms: wall_ms() };
        write(worktree, &record);
        Self { worktree: worktree.to_owned(), record, changed: false }
    }

    /// 🔔️ Notes that the tree changed; the next `flush` raises the counter once for the whole batch.
    pub fn bump(&mut self) { self.changed = true; }

    /// 💾️ Raises the counter when something changed since the last flush and rewrites the record when it is older than the heartbeat.
    pub fn flush(&mut self, now: u64) {
        if self.changed { self.record.epoch += 1; self.changed = false; }
        else if now.saturating_sub(self.record.wall_ms) < HEARTBEAT_MILLISECONDS { return; }
        self.record.wall_ms = now;
        write(&self.worktree, &self.record);
    }

    /// 🛑️ Writes the last bump and marks the daemon as stopped.
    pub fn close(&mut self) { self.record.epoch += 1; self.record.running = false; self.record.wall_ms = wall_ms(); write(&self.worktree, &self.record); }

    pub fn epoch(&self) -> u64 { self.record.epoch }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
