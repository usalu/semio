//! 🛬️ One follow turn of a replica: the journal is read, the queue ranked and the first paths applied through `semio_framework_replica_engine_follow`; the replica offers what an apply needs.
//! @see ../../🛬️engine-follow/🦀️.rs

use super::{absolute, wall, Error, Known, Replica, Settings};
use semio_framework_replica_engine_follow::{fault, put, link, remove, release_stale, replacement_held, select_behind, stage_ahead, tend_resolutions, Budget, Follower, Followed, Step, PLAN_PATHS};
use semio_framework_replica_apply::{durable::{Durability, TornLedger}, partial::ApplyState};
use semio_framework_replica_boundary::policy::{link_refusal, shared};
use semio_framework_replica_git::index_realm;
use semio_framework_replica_journal::{blob::blob_path, event::{Entry, Operation}, faults::Faults, lineage::Lineage};
use semio_framework_replica_packgate::pack_parts;
use semio_framework_replica_tiers::EchoRecord;
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, path::{Path, PathBuf}};

impl Follower for Replica {
    fn settings(&self) -> &Settings { &self.settings }
    fn files(&self) -> &BTreeMap<String, Known> { &self.files }
    fn files_mut(&mut self) -> &mut BTreeMap<String, Known> { &mut self.files }
    fn manifest(&self) -> &HashMap<String, Entry> { &self.manifest }
    fn queue(&self) -> &BTreeSet<String> { &self.queue }
    fn dropped(&self) -> &HashMap<String, String> { &self.dropped }
    fn bases(&self) -> &HashMap<String, String> { &self.bases }
    fn lineage(&self) -> &Lineage { &self.lineage }
    fn receive_only(&self) -> bool { self.receive_only }
    fn event_knows(&self, sha256: &str) -> bool { Replica::event_knows(self, sha256) }
    fn folded_events(&self) -> u64 { self.stats.folded_events }
    fn apply_state(&self) -> &ApplyState { &self.apply_state }
    fn apply_state_mut(&mut self) -> &mut ApplyState { &mut self.apply_state }
    fn durability_mut(&mut self) -> &mut Durability { &mut self.durability }
    fn torn_mut(&mut self) -> &mut TornLedger { &mut self.torn }
    fn faults_mut(&mut self) -> &mut Faults { &mut self.faults }
    fn stuck_mut(&mut self) -> &mut HashMap<String, (String, &'static str)> { &mut self.stuck }
    fn prestaged(&self) -> &HashMap<String, (String, PathBuf, u64)> { &self.prestaged }
    fn prestaged_mut(&mut self) -> &mut HashMap<String, (String, PathBuf, u64)> { &mut self.prestaged }
    fn echoes_mut(&mut self) -> &mut HashMap<String, EchoRecord> { &mut self.echoes }
    fn sets(&self) -> &semio_framework_replica_engine_sets::Sets { &self.sets }
    fn sets_mut(&mut self) -> &mut semio_framework_replica_engine_sets::Sets { &mut self.sets }
    fn echo_held_mut(&mut self) -> &mut HashMap<String, String> { &mut self.echo_held }
    fn echo_restores(&self) -> &HashSet<String> { &self.echo_restores }
    fn echo_restores_mut(&mut self) -> &mut HashSet<String> { &mut self.echo_restores }
    fn kept_edits_mut(&mut self) -> &mut HashMap<String, u64> { &mut self.kept_edits }
    fn twin_index(&self) -> &Option<(usize, u64, HashMap<String, String>)> { &self.twin_index }
    fn twin_index_mut(&mut self) -> &mut Option<(usize, u64, HashMap<String, String>)> { &mut self.twin_index }
    fn miss(&mut self, path: &str, hlc: &str, sha256: &str, now: u64) { self.strand.miss(path, hlc, sha256, now); }
    fn want_blob(&mut self, path: &str, sha256: &str) { self.strand.wants.want_blob(path, sha256); }
    fn absorb_loose(&mut self, path: &str) -> bool { Replica::absorb_loose(self, path) }
    fn edited_after_rebaseline(&self, path: &str, target: &Path) -> bool { Replica::edited_after_rebaseline(self, path, target) }
}

impl Replica {
    /// 🛬️ Reads the new journal events of the other origins and applies every path whose manifest entry differs from what this replica holds, the whole queue in one call; a path that is not shared or refused is dropped for that entry, a put whose blob is missing stays queued. Use `follow_within` where the thread must stay responsive.
    pub fn follow_once(&mut self) -> Result<Followed, Error> { self.follow_within(&Budget::unbounded()) }

    /// ⏱️ One bounded follow turn: applies the first paths of the queue (by apply class, newest first) that lie behind the cursor of the pass, at most `budget.paths` of them and only while `budget.slice` lasts and `budget.stop` is false, then returns with `more` set while paths remain. The apply itself always gets half of the slice (`applying`), however much of it the steps before it (refresh, seed, proof, re-judge, absorb, register repair) spent: on a replica with a queue of 250k paths those steps took the whole slice and the apply did 1 to 5 paths a turn. A path that stays queued (blob missing, refused rename) is passed over and tried again when the pass wraps, so it cannot starve the paths behind it; the order of one pass is the strict apply class (`apply_class`), newest first inside a class. Cost per call is linear in the queue (a partial selection, no full sort and no copy of the queue).
    pub fn follow_within(&mut self, budget: &Budget) -> Result<Followed, Error> {
        let turn = std::time::Instant::now();
        let bounded = budget.paths != usize::MAX;
        self.refresh_within(if bounded { budget.slice } else { None })?;
        self.jump_step();
        self.seed_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.proof_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.rejudge_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.refold_step();
        tend_resolutions(self)?;
        self.at("releases");
        self.drain_releases()?;
        self.at("gate-settle");
        while let Some((origin, events)) = self.gate.settle(&self.settings) { self.fold(&origin, events)?; }
        self.at("repair-register");
        self.receive_only = self.own_retired() || self.rebaseline_active() || self.unsealed;
        if self.receive_only { self.reapply_kept_rows(4096); }
        if self.rebaseline_active() { self.compare_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 2)); }
        self.repair_register_gap();
        self.at("absorb-loose");
        let mut followed = Followed::default();
        self.absorb_queued_loose(budget.slice.map_or(std::time::Duration::from_secs(2), |slice| slice / 8));
        let limit = if bounded { budget.paths.min(PLAN_PATHS) } else { usize::MAX };
        self.at("rank");
        let mut capped = false;
        let mut queue: std::collections::VecDeque<String> = if bounded { std::mem::take(&mut self.follow_plan) } else { std::collections::VecDeque::new() };
        if queue.is_empty() {
            let cursor = if bounded { self.follow_cursor.clone() } else { None };
            self.stats.rank_passes += 1;
            let mut found = select_behind(self, cursor.as_ref(), limit);
            if bounded && found.is_empty() && cursor.is_some() { self.follow_cursor = None; self.stats.rank_passes += 1; found = select_behind(self, None, limit); }
            capped = found.len() == limit;
            queue = found.into();
        }
        self.at("apply");
        let applying = std::time::Instant::now();
        let landed = crate::follow::sets::gate_sets(self, &queue, budget);
        for (path, hlc, sha256) in &landed.committed {
            self.queue.remove(path);
            self.stuck.remove(path);
            self.strand.settle(path);
            self.strand.wants.release_blob(sha256);
            followed.applied += 1;
            self.stats.applied += 1;
            if let Ok(at) = semio_framework_replica_journal::hlc::parse_hlc(hlc) { if at.ms >= self.started_ms { self.latency.apply(wall(&self.settings) as f64 - at.ms as f64); } }
        }
        if !landed.committed.is_empty() || !landed.held.is_empty() { queue.retain(|path| !landed.held.contains(path) && self.queue.contains(path)); }
        let staged_first = stage_ahead(self, &queue, budget, turn);
        let mut handled = 0usize;
        let mut restage_at = (staged_first / 2).max(16);
        let mut replacement: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut pinned: Vec<String> = Vec::new();
        loop {
            if handled >= restage_at && self.prestaged.len() <= self.apply_state.limits.stage_rows / 2 { let staged = stage_ahead(self, &queue, budget, turn); restage_at = handled + (staged / 2).max(16); }
            let Some(path) = queue.pop_front() else { break };
            if bounded && handled >= budget.paths { queue.push_front(path); break; }
            if bounded && handled > 0 && ((budget.stop)() || budget.slice.is_some_and(|slice| turn.elapsed() >= slice && applying.elapsed() >= slice / 2)) { queue.push_front(path); break; }
            if !self.queue.contains(&path) { continue; }
            let Some(entry) = self.manifest.get(&path).cloned() else { continue };
            handled += 1;
            if bounded { self.follow_cursor = Some((entry.hlc.clone(), path.clone())); }
            if index_realm(&path) { continue; }
            let allowed = { let rules = self.rules(); match &entry.operation {
                Operation::Delete => true,
                Operation::Link { target } => shared(&path, false, &rules) && link_refusal(&path, target).is_none(),
                Operation::Put { .. } => shared(&path, false, &rules),
            } };
            if !allowed { self.queue.remove(&path); self.dropped.insert(path, entry.hlc); followed.dropped += 1; continue; }
            if let Operation::Put { bytes, .. } = &entry.operation {
                let present = fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok_and(|meta| meta.len() == *bytes);
                if !present && *bytes <= self.apply_state.limits.chunk_bytes && !(budget.room)(*bytes) { followed.held += 1; self.stuck.insert(path, (entry.hlc, "no-room")); continue; }
            }
            self.stuck.remove(&path);
            if matches!(entry.operation, Operation::Delete) && pack_parts(&path).is_some_and(|(stem, _)| stem != "multi-pack-index" && !*replacement.entry(stem).or_insert_with_key(|stem| replacement_held(self, stem))) { self.stuck.insert(path, (entry.hlc, "pack-incomplete")); continue; }
            let done = match &entry.operation {
                Operation::Put { sha256, bytes, executable } => put(self, &path, &entry.hlc, sha256, *bytes, *executable, budget),
                Operation::Link { target } => link(self, &path, target),
                Operation::Delete => remove(self, &path),
            };
            let done = match done {
                Ok(done) => done,
                Err(Error::Killed) => return Err(Error::Killed),
                Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)) => return Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)),
                Err(error) => { let reason = match &error { Error::Journal(inner) => inner.message(semio_framework_replica_journal::Language::En), Error::Io(inner) => inner.to_string(), other => format!("{other:?}") }; fault(self, "apply-failed", &path, &entry.hlc, &reason); self.stuck.insert(path, (entry.hlc.clone(), "apply-failed")); continue; }
            };
            if done != Step::Skipped || !matches!(entry.operation, Operation::Put { .. }) { self.faults.resolve_path(&path); }
            if done == Step::Skipped {
                let why = if fs::symlink_metadata(absolute(&self.settings.worktree, &path)).is_ok_and(|meta| meta.is_dir()) { "directory-in-the-way" } else if matches!(&entry.operation, Operation::Put { sha256, .. } if blob_path(&self.settings.store, sha256).is_ok_and(|blob| !blob.exists())) { "blob-missing" } else { "skipped" };
                match self.stuck.get(&path) {
                    Some((hlc, reason)) if *hlc == entry.hlc => { if *reason == "no-room" { followed.held += 1; } }
                    _ => { self.stuck.insert(path.clone(), (entry.hlc.clone(), why)); }
                }
            }
            if bounded && done == Step::Skipped && path.starts_with(".git/objects/pack/") && matches!(self.stuck.get(&path), Some((_, "copying" | "verifying"))) { if self.draining && !(budget.stop)() { queue.push_front(path); } else { pinned.push(path); } continue; }
            if done == Step::Kept { self.queue.remove(&path); self.stuck.remove(&path); self.strand.settle(&path); followed.kept += 1; }
            if done == Step::Applied {
                self.queue.remove(&path);
                self.stuck.remove(&path);
                self.strand.settle(&path);
                if let Operation::Put { sha256, .. } = &entry.operation { self.strand.wants.release_blob(sha256); }
                followed.applied += 1;
                self.stats.applied += 1;
                if path == ".gitignore" { self.reload_ignore(); }
                if let Ok(at) = semio_framework_replica_journal::hlc::parse_hlc(&entry.hlc) { if at.ms >= self.started_ms { self.latency.apply(wall(&self.settings) as f64 - at.ms as f64); } }
            }
        }
        for path in pinned.into_iter().rev() { queue.push_front(path); }
        release_stale(self, false);
        self.tend_blobs()?;
        followed.more = bounded && (!queue.is_empty() || capped || handled == budget.paths || !self.pending.is_empty());
        if bounded { self.follow_plan = queue; }
        Ok(followed)
    }
}
