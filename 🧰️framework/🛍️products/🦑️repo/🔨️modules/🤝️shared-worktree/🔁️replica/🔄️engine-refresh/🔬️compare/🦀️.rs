//! 🔬️ The content compare of a receive-only restart: the worktree is set against the manifest in slices and the sweep queues what differs.
//! @see ../../🔬️engine-compare/🦀️.rs

use semio_framework_replica_boundary::hash::hash_file;
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::{Known, absolute, mtime_of, wall};
use semio_framework_replica_engine_compare as compare;
use semio_framework_replica_engine_follow as follow;
use semio_framework_replica_journal::event::Operation;
use std::fs;
use crate::drift::DriftSteps;
use crate::proof::Proof;
use crate::proof::ProofSteps;
use crate::publish::PublishSteps;

pub trait Compare {
    /// 🔬️ The full content compare of a receive-only restart: the rows of the register, in path order behind a checkpoint that survives a restart (`compare::COMPARE_FILE`), are set against the disk: a missing file, other size or other bytes than the head, or a file written before the marker where the head is a delete, drops the row and queues the path, so the next apply installs the head and keeps the local bytes under `lost/`. Looks at rows for `budget` (at least 64 per call); `true` once every row was looked at. Loose objects and `.cache/f` are not looked at.
    fn compare_step(&mut self, budget: std::time::Duration) -> bool;
}

impl Compare for Replica {
    fn compare_step(&mut self, budget: std::time::Duration) -> bool {
        self.compare_load();
        let Some(mut state) = self.compare.take() else { return true };
        if state.done { self.compare = Some(state); return true; }
        if !self.manifest_settled() { self.compare = Some(state); return false; }
        if !state.proved {
            if self.proving.is_none() && !state.proof_started { self.prove_heads(); state.proof_started = true; state.proof_ms = wall(&self.settings); }
            if self.proving.is_some() { self.proof_step(budget.max(std::time::Duration::from_millis(50))); }
            let proof_running = self.proving.is_some() || self.seed.as_ref().is_some_and(|seed| seed.why == "proof" || seed.why == "naming");
            if proof_running && wall(&self.settings).saturating_sub(state.proof_ms) < semio_framework_replica_tiers::drift_audit_bound("proofSeconds") * 1000 { self.compare = Some(state); return false; }
            if proof_running { self.proving = None; if self.seed.as_ref().is_some_and(|seed| seed.why == "proof" || seed.why == "naming") { self.seed = None; } }
            if self.seed.is_some() { self.compare = Some(state); return false; }
            state.proved = true;
        }
        self.release_stale_holds(true);
        let (started, wall_ms) = (std::time::Instant::now(), wall(&self.settings) as f64);
        let mut looked = 0u32;
        'rows: loop {
            let lower = state.cursor.as_ref().map_or(std::ops::Bound::Unbounded, |cursor| std::ops::Bound::Excluded(cursor.clone()));
            let chunk: Vec<(String, Known)> = self.files.range::<String, _>((lower, std::ops::Bound::Unbounded)).take(2048).map(|(path, known)| (path.clone(), known.clone())).collect();
            if chunk.is_empty() { state.rows = true; break; }
            for (path, known) in chunk {
                if looked >= 64 && started.elapsed() >= budget { break 'rows; }
                looked += 1;
                state.cursor = Some(path.clone());
                if !compare::eligible(&path, &known) || self.manifest.get(&path).is_none_or(|entry| entry.hlc != known.entry.hlc) { continue; }
                state.checked += 1;
                let target = absolute(&self.settings.worktree, &path);
                let Operation::Put { sha256, bytes, .. } = &known.entry.operation else {
                    if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file()) && !self.edited_after_rebaseline(&path, &target) { self.files.remove(&path); self.queue.insert(path); state.queued += 1; }
                    continue;
                };
                match fs::symlink_metadata(&target) {
                    Ok(meta) if meta.is_dir() => {}
                    Ok(meta) if meta.is_file() && meta.len() == *bytes && hash_file(&target).is_ok_and(|hashed| hashed.stable && hashed.sha256 == *sha256) => {
                        if known.unverified { self.files.insert(path, Known { entry: known.entry, mtime_ms: mtime_of(&meta), seen_ms: Some(wall_ms), unverified: false }); }
                    }
                    Ok(_) if self.edited_after_rebaseline(&path, &target) && !self.is_stale_copy(&path, &target) => {}
                    _ => { self.files.remove(&path); self.queue.insert(path); state.queued += 1; }
                }
            }
        }
        if state.rows && !state.done { state.done = self.sweep_step(&mut state, started, budget); }
        let done = state.done;
        self.compare = Some(state);
        self.compare_save();
        done
    }
}

pub(crate) trait CompareSteps {
    fn compare_save(&self);
    /// 🧹️ The local-only files of a receive-only restart: every file of the tree whose path the mesh head does not know (never published, or deleted so long ago that no tombstone is left) is the stale tree too, so it goes under `lost/` and is removed together with its register row, unless it was written at or after the marker. Without it such a file is a first put with base none after the lift, which a probation receiver drops as a differing put and retires the origin for (g1-m01, m08, m13 on 16 Dec 2026). Runs only once the replica caught up with every origin; `true` once the walk looked at every path.
    fn sweep_step(&mut self, state: &mut compare::CompareState, started: std::time::Instant, budget: std::time::Duration) -> bool;
}

impl CompareSteps for Replica {
    fn compare_save(&self) { if let Some(state) = &self.compare { compare::save(&self.settings, state); } }
    fn sweep_step(&mut self, state: &mut compare::CompareState, started: std::time::Instant, budget: std::time::Duration) -> bool {
        if self.rebaseline_joining() { return true; }
        if !self.rebaseline_caught_up() { return false; }
        let mut sweep = state.sweep.take().unwrap_or_default();
        if sweep.paths.is_none() {
            let left = budget.saturating_sub(started.elapsed()).max(std::time::Duration::from_millis(50));
            sweep.paths = self.walk_step(&mut sweep.walker, &|| false, left);
        }
        let Some(paths) = sweep.paths.take() else { state.sweep = Some(sweep); return false };
        let mut looked = 0u32;
        while sweep.cursor < paths.len() && (looked < 64 || started.elapsed() < budget) {
            let path = &paths[sweep.cursor];
            sweep.cursor += 1;
            looked += 1;
            if path.starts_with(".git/") || path.starts_with(".cache/f/") || self.manifest.contains_key(path.as_str()) { continue; }
            let target = absolute(&self.settings.worktree, path);
            if !fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file() || meta.file_type().is_symlink()) || self.edited_after_rebaseline(path, &target) { continue; }
            if sweep.lost.is_none() { sweep.lost = self.mint().ok(); }
            let Some(hlc) = sweep.lost.clone() else { sweep.cursor -= 1; break };
            if follow::keep_lost(self, path, &target, &hlc).is_err() { continue; }
            let _ = fs::remove_file(&target);
            self.files.remove(path.as_str());
            self.queue.remove(path.as_str());
            state.queued += 1;
        }
        let done = sweep.cursor >= paths.len();
        if !done { sweep.paths = Some(paths); state.sweep = Some(sweep); }
        done
    }
}
