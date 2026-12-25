//! 🔭️ The rolling drift audit step of an idle replica: a bounded slice of its register rows per turn against the fleet head of the manifest.
//! @see ../../🔭️engine-drift/🦀️.rs

use semio_framework_replica_boundary::hash::hash_file;
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::{Known, absolute, mtime_of, wall};
use semio_framework_replica_engine_follow as follow;
use semio_framework_replica_engine_drift::{Cycle, DRIFT_FILE, DriftSlice};
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_tiers::{drift_audit_bound, drift_audit_due, drift_audit_verdict};
use std::{fs, path::Path, time::{Duration, Instant}};

pub trait Drift {
    /// 🔭️ One idle slice of the rolling drift audit, bounded by `DriftAuditPolicy` (rows, bytes hashed, time) and resumed behind the persisted cursor: every register row whose path has the head of the manifest as its row is set against the disk, a file whose stamp proves it unchanged since its verification is not hashed. A file that differs and is no pending local edit (`DriftAuditCase`: not queued, not in `pending` (the touched and hot sets of the publisher), no edit kept over an inbound entry, no echo hold, not missing, not written within the quiet time, the replica publishes) goes under `lost/` and the head is queued for the apply, as the stale-base restore of the publisher does. A genuine local edit is never replaced.
    fn drift_step(&mut self, pending: &dyn Fn(&str) -> bool, stop: &dyn Fn() -> bool) -> DriftSlice;
}

impl Drift for Replica {
    fn drift_step(&mut self, pending: &dyn Fn(&str) -> bool, stop: &dyn Fn() -> bool) -> DriftSlice {
        let mut slice = DriftSlice::default();
        if !self.drift_ready() { return slice; }
        let file = absolute(&self.settings.worktree, DRIFT_FILE);
        let mut state = Cycle::load(&file);
        slice.released = self.release_stale_holds(false) as u64;
        if slice.released > 0 { state.released_total += slice.released; state.save(&file); }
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
            let stale = !same && meta.is_some() && self.is_stale_copy(&path, &target);
            let age_seconds = if stale { u64::MAX / 2 } else { age_seconds };
            let waiting = !stale && (meta.is_none() || self.queue.contains(&path) || pending(&path) || self.kept_edits.contains_key(&path) || self.echo_held.contains_key(&path) || self.echo_restores.contains(&path) || self.held_edits.contains(&path));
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
                    self.stats.unsaved_events += 1;
                    self.queue.insert(path);
                    state.restored += 1;
                    state.restored_total += 1;
                    slice.restored += 1;
                }
            }
        }
        state.bytes += hashed;
        if slice.looked > 0 { state.last_ms = Some(now); }
        if ended { state.cursor = None; state.running = false; state.finished_ms = Some(wall(&self.settings)); state.cycles += 1; }
        state.save(&file);
        slice
    }
}

pub(crate) trait DriftSteps {
    /// 🔭️ Whether the drift audit may look at a slice: the replica applies and publishes (no resync), no refold or proof runs and the manifest holds the fleet head of every path. A queued path is no condition: the row of a path that waits for its apply is a pending row the audit leaves alone, so a replica that never has an empty queue (a hot tree) is audited as well (twelve of nineteen workers showed `checked: 23` for up to twenty hours on 19 Dec 2026).
    fn drift_ready(&mut self) -> bool;
    /// 🕰️ Whether the bytes at `target` are an older content of the head of `path` (a content the ring of the path remembers, not the head): such a file is a stale copy of the fleet, never an edit, even when it was written after the row or the marker (g1-m08 and g1-m06, 19 Dec 2026: older `admission` bytes under a manifest that records the head, kept by the rule that protects local edits). The file is hashed.
    fn is_stale_copy(&self, path: &str, target: &Path) -> bool;
}

impl DriftSteps for Replica {
    fn drift_ready(&mut self) -> bool { !self.receive_only && !self.rebaseline_active() && self.manifest_settled() && self.proving.is_none() }
    fn is_stale_copy(&self, path: &str, target: &Path) -> bool {
        self.rings.get(path).is_some_and(|state| !state.ring.is_empty()) && hash_file(target).is_ok_and(|found| found.stable && self.rings.remembers(path, &found.sha256))
    }
}
