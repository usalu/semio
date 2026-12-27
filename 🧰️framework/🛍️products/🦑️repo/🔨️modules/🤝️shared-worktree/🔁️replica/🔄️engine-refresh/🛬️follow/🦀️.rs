//! 🛬️ The follow turn of a replica: the journal is read, the queue ranked and the first paths applied through `semio_framework_replica_engine_follow`, the sub-steps (compare, proof, drift, re-judge, loose drain, blobs) running inside the budget of the turn.
//! @see ../../🛬️engine-follow/🦀️.rs

use semio_framework_replica_boundary::{hash::hash_file, policy::{link_refusal, shared}};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::{Error, Known, absolute, mtime_of, wall};
use semio_framework_replica_engine_follow as follow;
use semio_framework_replica_engine_follow::{Budget, Followed, PLAN_PATHS, Step, fault, link, put, release_stale, remove, replacement_held, select_behind, stage_ahead, tend_resolutions};
use semio_framework_replica_git::index_realm;
use semio_framework_replica_journal::{blob::blob_path, event::{Event, Kind, Operation}};
use semio_framework_replica_packgate::pack_parts;
use serde_json::{Value, json};
use std::{fs, collections::BTreeMap};
use crate::compare::Compare;
use crate::drift::DriftSteps;
use crate::proof::Proof;
use crate::proof::ProofSteps;
use crate::publish::PublishSteps;
use crate::rejudge::RejudgeSteps;

/// 🧯️ Sets one failed step of a follow turn aside: the failure is noted as an open fault of the step (`step-failed`, the step named in its path) and the turn goes on, so one bad release row, one unreadable journal or one failing hand-over can never keep the queue from being applied; a kill and a cancellation still end the turn.
fn aside<T>(replica: &mut Replica, step: &str, outcome: Result<T, Error>) -> Result<Option<T>, Error> {
    match outcome {
        Ok(value) => { replica.faults.resolve_path(&format!("turn:{step}")); Ok(Some(value)) }
        Err(Error::Killed) => Err(Error::Killed),
        Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)) => Err(Error::Journal(semio_framework_replica_journal::Error::Cancelled)),
        Err(error) => {
            let now = wall(&replica.settings);
            let reason = match &error { Error::Journal(inner) => inner.message(semio_framework_replica_journal::Language::En), Error::Io(inner) => inner.to_string(), other => format!("{other:?}") };
            replica.faults.note(semio_framework_replica_journal::faults::Fault { kind: "step-failed", origin: replica.settings.origin.clone(), path: Some(format!("turn:{step}")), segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
            Ok(None)
        }
    }
}

pub trait Follow {
    /// 🛬️ Reads the new journal events of the other origins and applies every path whose manifest entry differs from what this replica holds, the whole queue in one call; a path that is not shared or refused is dropped for that entry, a put whose blob is missing stays queued. Use `follow_within` where the thread must stay responsive.
    fn follow_once(&mut self) -> Result<Followed, Error>;
    /// ⏱️ One bounded follow turn: applies the first paths of the queue (by apply class, newest first) that lie behind the cursor of the pass, at most `budget.paths` of them and only while `budget.slice` lasts and `budget.stop` is false, then returns with `more` set while paths remain. The apply itself always gets half of the slice (`applying`), however much of it the steps before it (refresh, seed, proof, re-judge, absorb, register repair) spent: on a replica with a queue of 250k paths those steps took the whole slice and the apply did 1 to 5 paths a turn. A path that stays queued (blob missing, refused rename) is passed over and tried again when the pass wraps, so it cannot starve the paths behind it; the order of one pass is the strict apply class (`apply_class`), newest first inside a class. Cost per call is linear in the queue (a partial selection, no full sort and no copy of the queue).
    fn follow_within(&mut self, budget: &Budget<'_>) -> Result<Followed, Error>;
}

impl Follow for Replica {
    fn follow_once(&mut self) -> Result<Followed, Error> { self.follow_within(&Budget::unbounded()) }
    fn follow_within(&mut self, budget: &Budget<'_>) -> Result<Followed, Error> {
        let turn = std::time::Instant::now();
        let bounded = budget.paths != usize::MAX;
        { let outcome = self.refresh_within(if bounded { budget.slice } else { None }); aside(self, "refresh", outcome)?; }
        self.jump_step();
        self.seed_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.proof_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.rejudge_step(budget.slice.map_or(std::time::Duration::MAX, |slice| slice / 4));
        self.refold_step();
        { let outcome = tend_resolutions(self); aside(self, "resolutions", outcome)?; }
        self.at("releases");
        { let outcome = self.drain_releases(); aside(self, "releases", outcome)?; }
        self.at("reassertions");
        if !self.receive_only { let outcome = self.publish_reasserted(); aside(self, "reassertions", outcome)?; }
        self.at("gate-settle");
        while let Some((origin, events)) = self.gate.settle(&self.settings) { let outcome = self.fold(&origin, events); aside(self, "gate-settle", outcome)?; }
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
        let landed = follow::sets::gate_sets(self, &queue, budget);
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
            if done == Step::Kept { self.faults.resolve_path_kept(&path); } else if done != Step::Skipped || !matches!(entry.operation, Operation::Put { .. }) { self.faults.resolve_path(&path); }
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
        { let outcome = self.tend_blobs(); aside(self, "blobs", outcome)?; }
        followed.more = bounded && (!queue.is_empty() || capped || handled == budget.paths || !self.pending.is_empty());
        if bounded { self.follow_plan = queue; }
        self.alive_ms = wall(&self.settings);
        Ok(followed)
    }
}

pub(crate) trait FollowSteps {
    /// 🔓️ Applies the puts a release sweep queued in `.cache/f/release-queue.jsonl` (`{origin,event}` rows): they enter like any event of that origin and each row is audited as `released` (twin of `drainReleases`).
    fn drain_releases(&mut self) -> Result<(), Error>;
    /// 🪞️ The rows a receive-only replica took for applied that never were: a row of the head that `keep_local` wrote (stamp 0, never seen) whose file is missing or holds other bytes than the head. Such a row is dropped and its path queued, so the next apply installs the head and keeps the local bytes under `lost/`. At most `limit` files are looked at; a row that matches the disk gets its real stamp and is not looked at again. The count of rows queued again.
    fn reapply_kept_rows(&mut self, limit: usize) -> usize;
    /// 🩹️ The self-repair of a retired origin (receive-only, nothing is published): when its applied register lags behind the fleet head it folded (`register_lag`) and every origin is read to its head with nothing left to apply, the queue is computed again from register against head, so the follow turns that come restore every missing file. Once per lag: the queue it makes ends the lag verdict until the apply drained it. The count of rows queued again.
    fn repair_register_gap(&mut self) -> usize;
}

impl FollowSteps for Replica {
    fn drain_releases(&mut self) -> Result<(), Error> {
        let directory = self.settings.worktree.join(".cache").join("f");
        let (file, taking) = (directory.join("release-queue.jsonl"), directory.join(format!("release-queue.jsonl.{}.taking", std::process::id())));
        if fs::rename(&file, &taking).is_err() { return Ok(()); }
        let mut by_origin: BTreeMap<String, Vec<Event>> = BTreeMap::new();
        for line in fs::read_to_string(&taking).unwrap_or_default().lines() {
            let Ok(row) = serde_json::from_str::<Value>(line) else { continue };
            let (Some(origin), event) = (row["origin"].as_str(), &row["event"]) else { continue };
            let (Some(hlc), Some(path), Some(sha), Some(bytes), Some(executable)) = (event["hlc"].as_str(), event["path"].as_str(), event["sha256"].as_str(), event["bytes"].as_u64(), event["executable"].as_bool()) else { continue };
            if event["operation"] != "put" { continue; }
            by_origin.entry(origin.to_owned()).or_default().push(Event { hlc: hlc.to_owned(), path: path.to_owned(), operation: Operation::Put { sha256: sha.to_owned(), bytes, executable }, base: event["base"].as_str().map(str::to_owned), kind: Some(Kind::File { executable: None }) });
        }
        let now = wall(&self.settings);
        for (origin, events) in by_origin {
            for event in &events { self.audit_held(json!({"version": 1, "wallMs": now, "origin": origin, "hlc": event.hlc, "path": event.path, "operation": "put", "reason": "released"})); }
            self.fold(&origin, events)?;
        }
        let _ = fs::remove_file(&taking);
        Ok(())
    }
    fn reapply_kept_rows(&mut self, limit: usize) -> usize {
        let marked: Vec<String> = self.files.iter().filter(|(path, known)| known.mtime_ms == 0.0 && known.seen_ms.is_none() && matches!(known.entry.operation, Operation::Put { .. }) && !path.starts_with(".git/") && !path.starts_with(".cache/f/")).map(|(path, _)| path.clone()).take(limit).collect();
        let (mut queued, wall_ms) = (0, wall(&self.settings) as f64);
        for path in marked {
            let Some(Known { entry, .. }) = self.files.get(&path).cloned() else { continue };
            let Operation::Put { sha256, bytes, .. } = &entry.operation else { continue };
            let target = absolute(&self.settings.worktree, &path);
            match fs::symlink_metadata(&target) {
                Ok(meta) if meta.is_file() && meta.len() == *bytes && hash_file(&target).is_ok_and(|hashed| hashed.stable && hashed.sha256 == *sha256) => { self.files.insert(path, Known { entry, mtime_ms: mtime_of(&meta), seen_ms: Some(wall_ms), unverified: false }); }
                Ok(meta) if meta.is_dir() => {}
                Ok(_) if self.edited_after_rebaseline(&path, &target) && !self.is_stale_copy(&path, &target) => {}
                _ => { self.files.remove(&path); self.queue.insert(path); queued += 1; }
            }
        }
        self.stats.repaired += queued as u64;
        queued
    }
    fn repair_register_gap(&mut self) -> usize {
        if self.has_open_queue() || !self.own_retired() || !self.register_lag() || !self.rebaseline_caught_up() { return 0; }
        self.requeue();
        self.lag_checked = (wall(&self.settings), false);
        self.stats.repaired += self.queue.len() as u64;
        self.queue.len()
    }
}
