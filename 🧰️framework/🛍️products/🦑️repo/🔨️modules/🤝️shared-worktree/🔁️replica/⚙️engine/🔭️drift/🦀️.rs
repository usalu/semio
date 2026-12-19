//! 🔭️ The rolling drift audit of an idle replica: a bounded slice of its register rows per turn, set against the fleet head of the manifest, so a file whose bytes are not the head heals by itself even when the apply queue is empty (g1-m15, 17 Dec 2026: `lanes.rs` 107961 B against a head of 109206 B, queue 0, release build failing for hours).
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `DriftAuditPolicy`
//! @see ../../../🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json `driftAudits`

use super::{absolute, follow, hash_file, mtime_of, wall, Known, Replica};
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_tiers::{drift_audit_bound, drift_audit_due, drift_audit_verdict};
use serde_json::{json, Value};
use std::{fs, time::{Duration, Instant}};

/// 🔭️ The checkpoint of the drift audit, below the boot directory of the worktree: cursor, cycle clock and counters survive a restart.
pub const DRIFT_FILE: &str = ".cache/f/boot/drift-audit.json";

/// 🔭️ What one slice of the drift audit did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DriftSlice { pub looked: u64, pub restored: u64 }

#[derive(Clone, Debug, Default, PartialEq)]
struct Cycle { cursor: Option<String>, started_ms: Option<u64>, finished_ms: Option<u64>, running: bool, cycles: u64, restored_total: u64, checked: u64, matched: u64, restored: u64, pending: u64, recent: u64, held: u64, skipped: u64, bytes: u64 }

impl Cycle {
    fn load(file: &std::path::Path) -> Self {
        let Some(value) = fs::read_to_string(file).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()) else { return Self::default() };
        let count = |key: &str| value[key].as_u64().unwrap_or(0);
        Self { cursor: value["cursor"].as_str().map(str::to_owned), started_ms: value["startedMs"].as_u64(), finished_ms: value["finishedMs"].as_u64(), running: value["running"].as_bool().unwrap_or(false), cycles: count("cycles"), restored_total: count("restoredTotal"), checked: count("checked"), matched: count("matched"), restored: count("restored"), pending: count("pending"), recent: count("recent"), held: count("held"), skipped: count("skipped"), bytes: count("bytes") }
    }

    fn value(&self) -> Value {
        json!({"version": 1, "cursor": self.cursor, "startedMs": self.started_ms, "finishedMs": self.finished_ms, "running": self.running, "cycles": self.cycles, "restoredTotal": self.restored_total, "checked": self.checked, "matched": self.matched, "restored": self.restored, "pending": self.pending, "recent": self.recent, "held": self.held, "skipped": self.skipped, "bytes": self.bytes})
    }

    fn save(&self, file: &std::path::Path) {
        let temp = file.with_extension("json.tmp");
        if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, self.value().to_string()).is_ok() { let _ = fs::rename(&temp, file); }
    }

    fn begin(&mut self, now: u64) {
        *self = Self { cycles: self.cycles, restored_total: self.restored_total, started_ms: Some(now), running: true, ..Self::default() };
    }
}

impl Replica {
    /// 🔭️ Whether the replica is idle for the drift audit: it applies and publishes, no apply waits, no resync, refold or proof runs and the manifest holds the fleet head of every path.
    pub fn drift_idle(&mut self) -> bool { !self.receive_only && !self.rebaseline_active() && self.open_queue() == 0 && self.manifest_settled() && self.proving.is_none() }

    /// 🔭️ The counts of the drift audit for the attestation (`driftAudit`): the current or last cycle, its cadence clock and the restores of all cycles; `None` until a slice ran; a member without a value (`finishedMs` while the first cycle runs) is left out, because the attestation schema takes integers only and refuses the whole attestation otherwise.
    pub fn drift_report(&self) -> Option<Value> {
        let file = absolute(&self.settings.worktree, DRIFT_FILE);
        if !file.exists() { return None; }
        let state = Cycle::load(&file);
        let mut report = state.value();
        let members = report.as_object_mut()?;
        members.remove("cursor");
        members.remove("version");
        members.retain(|_, member| !member.is_null());
        Some(report)
    }

    /// 🔭️ One idle slice of the rolling drift audit, bounded by `DriftAuditPolicy` (rows, bytes hashed, time) and resumed behind the persisted cursor: every register row whose path has the head of the manifest as its row is set against the disk, a file whose stamp proves it unchanged since its verification is not hashed. A file that differs and is no pending local edit (`DriftAuditCase`: not queued, not in `pending` (the touched and hot sets of the publisher), no edit kept over an inbound entry, no echo hold, not missing, not written within the quiet time, the replica publishes) goes under `lost/` and the head is queued for the apply, as the stale-base restore of the publisher does. A genuine local edit is never replaced.
    pub fn drift_step(&mut self, pending: &dyn Fn(&str) -> bool, stop: &dyn Fn() -> bool) -> DriftSlice {
        let mut slice = DriftSlice::default();
        if !self.drift_idle() { return slice; }
        let file = absolute(&self.settings.worktree, DRIFT_FILE);
        let mut state = Cycle::load(&file);
        let now = wall(&self.settings);
        if drift_audit_due(state.started_ms, state.running, now, drift_audit_bound("cycleSeconds")) == "wait" { return slice; }
        if !state.running { state.begin(now); }
        let (files, bytes, millis, quiet) = (drift_audit_bound("sliceFiles"), drift_audit_bound("sliceBytes"), drift_audit_bound("sliceMilliseconds"), drift_audit_bound("quietSeconds"));
        let (started, held, mut hashed) = (Instant::now(), self.publish_ground() != "ok", 0u64);
        let lower = state.cursor.as_ref().map_or(std::ops::Bound::Unbounded, |cursor| std::ops::Bound::Excluded(cursor.clone()));
        let rows: Vec<(String, Known)> = self.files.range::<String, _>((lower, std::ops::Bound::Unbounded)).take(files as usize + 1).map(|(path, known)| (path.clone(), known.clone())).collect();
        let mut ended = rows.len() as u64 <= files;
        for (path, known) in rows.into_iter().take(files as usize) {
            if slice.looked > 0 && (started.elapsed() >= Duration::from_millis(millis) || stop()) { ended = false; break; }
            let Some(head) = self.manifest.get(&path).filter(|head| head.hlc == known.entry.hlc).cloned() else { state.cursor = Some(path); slice.looked += 1; continue };
            let Operation::Put { sha256, bytes: size, .. } = &head.operation else { state.cursor = Some(path); slice.looked += 1; continue };
            if path.starts_with(".git/") || path.starts_with(".cache/f/") { state.cursor = Some(path); slice.looked += 1; continue; }
            let target = absolute(&self.settings.worktree, &path);
            let meta = fs::symlink_metadata(&target).ok().filter(|meta| meta.is_file());
            let stamped = meta.as_ref().is_some_and(|meta| meta.len() == *size && !known.unverified && !known.racy() && mtime_of(meta) == known.mtime_ms);
            let hashable = meta.as_ref().filter(|meta| meta.len() == *size && !stamped).map(|meta| meta.len());
            if let Some(length) = hashable {
                if length > bytes { state.cursor = Some(path); slice.looked += 1; state.skipped += 1; continue; }
                if slice.looked > 0 && hashed + length > bytes { ended = false; break; }
            }
            state.cursor = Some(path.clone());
            slice.looked += 1;
            state.checked += 1;
            let same = match &meta {
                Some(_) if stamped => true,
                Some(meta) if hashable.is_some() => { hashed += meta.len(); hash_file(&target).is_ok_and(|found| found.stable && found.sha256 == *sha256) }
                _ => false,
            };
            let age_seconds = meta.as_ref().map_or(0, |meta| (now as f64 - mtime_of(meta)).max(0.0) as u64 / 1000);
            let waiting = meta.is_none() || self.queue.contains(&path) || pending(&path) || self.kept_edits.contains_key(&path) || self.echo_held.contains_key(&path) || self.echo_restores.contains(&path) || self.held_edits.contains(&path);
            match drift_audit_verdict(same, waiting, held, age_seconds, quiet) {
                "match" => state.matched += 1,
                "pending" => state.pending += 1,
                "held" => state.held += 1,
                "recent" => state.recent += 1,
                _ => {
                    let Some(meta) = meta else { continue };
                    if follow::keep_lost(self, &path, &target, &head.hlc).is_err() { state.pending += 1; continue; }
                    self.files.insert(path.clone(), Known { entry: head, mtime_ms: mtime_of(&meta), seen_ms: Some(now as f64), unverified: false });
                    self.echo_restores.insert(path.clone());
                    self.queue.insert(path);
                    state.restored += 1;
                    state.restored_total += 1;
                    slice.restored += 1;
                }
            }
        }
        state.bytes += hashed;
        if ended { state.cursor = None; state.running = false; state.finished_ms = Some(wall(&self.settings)); state.cycles += 1; }
        state.save(&file);
        slice
    }
}
