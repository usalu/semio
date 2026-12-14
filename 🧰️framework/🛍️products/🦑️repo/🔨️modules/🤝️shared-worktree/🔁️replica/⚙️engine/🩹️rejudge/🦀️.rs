//! 🩹️ The blobs a replica waits for and the re-judge of a head that nobody can supply: the wants are announced in the store and answered for the others (twin of `tendBlobsV1`), and a head whose blob stays absent past the bound is judged again against the newest entry of the snapshot and the journals whose blob exists; that entry goes through the ordinary fold and becomes the head.
//! @see ../../../🎣️tiers/🧬️schema/🔣️.json `RejudgePolicy`
//! @see ../../🩹️blobs/🧬️schema/🔣️.json

use super::{absolute, list_origins, never, seed, wall, Replica};
use semio_framework_replica_apply::{blobs::{read_others_wants, write_wants, Wants}, wants::Queue};
use semio_framework_replica_journal::{blob::{blob_path, repair_blob, Repair}, event::{Cursor, Event, Operation}, read::read_event_spans};
use semio_framework_replica_manifest_proof::digest::after;
use semio_framework_replica_tiers::{rejudge_policy, rejudge_verdict, Rejudged};
use std::{collections::{BTreeMap, HashMap, HashSet}, time::{Duration, Instant}};

const TEND_MILLISECONDS: u64 = 20_000;
const OFFER_PAUSE_MILLISECONDS: u64 = 300_000;
const PAUSES_LIMIT: usize = 4096;
const CANDIDATES_PER_PATH: usize = 64;
const QUEUE_BLOBS: usize = 4096;

/// 🩹️ A re-judge in progress: the snapshot rows and then the journal events of the stranded paths, collected slice by slice.
struct Pass { heads: HashMap<String, String>, found: HashMap<String, Vec<Event>>, seed: Option<seed::Seed>, at: BTreeMap<String, Cursor>, target: BTreeMap<String, Cursor> }

/// 🙋️ Everything a replica keeps about blobs it cannot read: the wants queue and what was announced, the offers it paused, the heads whose blob is absent (path to hlc, sha256 and the time it was first missed) and the running re-judge.
#[derive(Default)]
pub struct Strand { pub(crate) wants: Queue, announced: Option<String>, offered: HashMap<String, u64>, tended_ms: u64, stranded: HashMap<String, (String, String, u64)>, pass: Option<Pass>, next_ms: u64 }

impl Strand {
    /// 🙋️ Notes that the head `hlc` of `path` waits for the blob `sha256`: it is wanted from the fleet and the first miss of this head is remembered.
    pub fn miss(&mut self, path: &str, hlc: &str, sha256: &str, now: u64) {
        self.wants.want_blob(path, sha256);
        match self.stranded.get(path) { Some((held, sha, _)) if held == hlc && sha == sha256 => {} _ => { self.stranded.insert(path.to_owned(), (hlc.to_owned(), sha256.to_owned(), now)); } }
    }

    /// ✅️ The head of `path` was applied or left: its want and its miss end.
    pub fn settle(&mut self, path: &str) {
        if let Some((_, sha, _)) = self.stranded.remove(path) { self.wants.release_blob(&sha); }
    }

    /// 🔢️ How many heads are stranded.
    pub fn stranded(&self) -> usize { self.stranded.len() }

    /// 🔢️ How many hashes are wanted.
    pub fn wanted(&self) -> usize { self.wants.len() }
}

impl Replica {
    /// 📣️ Announces the blobs this replica cannot read in `origins/<origin>/wants.json` whenever they change and puts back every blob another origin announces that this replica still holds as a live, applied file whose bytes hash to the blob name; a hash is offered once per five minutes. At most every twenty seconds. Returns how many wants are announced and how many blobs were repaired.
    pub fn tend_blobs(&mut self) -> Result<(usize, usize), super::Error> {
        let now = wall(&self.settings);
        if self.strand.tended_ms != 0 && now.saturating_sub(self.strand.tended_ms) < TEND_MILLISECONDS { return Ok((0, 0)); }
        self.strand.tended_ms = now;
        let mine = self.strand.wants.announcement();
        let signature = mine.iter().map(|want| format!("{}:{}", want.sha256, want.path)).collect::<Vec<_>>().join("\n");
        if signature != self.strand.announced.clone().unwrap_or_default() {
            write_wants(&self.settings.store, &Wants { origin_id: self.settings.origin.clone(), wall_ms: now, wants: mine.clone() })?;
            self.strand.announced = Some(signature);
        }
        let others = read_others_wants(&self.settings.store, &self.settings.origin);
        let open: HashSet<&str> = others.iter().flat_map(|record| record.wants.iter()).filter(|want| self.strand.offered.get(&want.sha256).is_none_or(|until| now >= *until)).map(|want| want.sha256.as_str()).collect();
        if open.is_empty() { return Ok((mine.len(), 0)); }
        let holders = self.holders_of(&open);
        let mut repaired = 0;
        for record in &others {
            for want in &record.wants {
                let now = wall(&self.settings);
                if self.strand.offered.get(&want.sha256).is_some_and(|until| now < *until) { continue; }
                let Some(path) = holders.get(want.sha256.as_str()) else { continue };
                if self.strand.offered.len() >= PAUSES_LIMIT { self.strand.offered.clear(); }
                self.strand.offered.insert(want.sha256.clone(), now + OFFER_PAUSE_MILLISECONDS);
                if matches!(repair_blob(&self.settings.store, &self.settings.origin, &want.sha256, &absolute(&self.settings.worktree, path), &never), Ok(Repair::Repaired)) { repaired += 1; }
            }
        }
        Ok((mine.len(), repaired))
    }

    /// 🧺️ The blobs of the queued puts this replica has not applied yet, the unappliable ones first and then in path order, at most `Attestation.queue.blobs` of them: the attestation names them so the compaction of the store keeps what a worker still has to apply (twin of `queuedBlobsV1`).
    pub fn queue_blobs(&self) -> Vec<String> {
        let (mut first, mut rest, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        for path in &self.queue {
            if semio_framework_replica_git::index_realm(path) { continue; }
            let Some(Operation::Put { sha256, .. }) = self.manifest.get(path).map(|entry| &entry.operation) else { continue };
            if !seen.insert(sha256.as_str()) { continue; }
            if self.unappliable(path) { first.push(sha256.clone()); } else if rest.len() < QUEUE_BLOBS { rest.push(sha256.clone()); }
        }
        first.extend(rest);
        first.truncate(QUEUE_BLOBS);
        first
    }

    /// 🔍️ For each wanted hash the lowest path whose entry this machine holds as an applied, unmodified-looking live file.
    fn holders_of(&self, shas: &HashSet<&str>) -> HashMap<String, String> {
        let mut found: HashMap<String, String> = HashMap::new();
        for (path, entry) in &self.manifest {
            let Operation::Put { sha256, .. } = &entry.operation else { continue };
            if !shas.contains(sha256.as_str()) || self.queue.contains(path) || semio_framework_replica_git::index_realm(path) { continue; }
            if !self.files.get(path).is_some_and(|known| known.entry.hlc == entry.hlc && matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if held == sha256)) { continue; }
            if found.get(sha256).is_none_or(|held| path < held) { found.insert(sha256.clone(), path.clone()); }
        }
        found
    }

    /// 🩹️ One slice of the re-judge, called every turn: when heads are stranded past the bound a pass reads the newest snapshot and then the journals for the entries of those paths, and each path is judged by `rejudge_verdict`; an adopted entry goes through `admit`, the ordinary fold of this replica, and a path without a candidate stays unappliable and is tried again after the pause of the policy.
    pub fn rejudge_step(&mut self, slice: Duration) {
        let now = wall(&self.settings);
        if self.strand.pass.is_none() {
            if now < self.strand.next_ms { return; }
            let wait = rejudge_policy("waitMilliseconds");
            let mut due: Vec<(String, String)> = self.strand.stranded.iter()
                .filter(|(path, (hlc, sha, since))| now.saturating_sub(*since) >= wait && self.manifest.get(*path).is_some_and(|entry| entry.hlc == *hlc) && blob_path(&self.settings.store, sha).is_ok_and(|blob| !blob.exists()))
                .map(|(path, (hlc, _, _))| (path.clone(), hlc.clone())).collect();
            if due.is_empty() { return; }
            due.sort();
            due.truncate(rejudge_policy("paths") as usize);
            self.strand.pass = Some(Pass { heads: due.into_iter().collect(), found: HashMap::new(), seed: Some(seed::start(self.settings.store.clone(), "rejudge")), at: BTreeMap::new(), target: self.cursors.clone() });
        }
        let Some(mut pass) = self.strand.pass.take() else { return };
        let started = Instant::now();
        if let Some(mut snapshot) = pass.seed.take() {
            let (heads, found) = (&pass.heads, &mut pass.found);
            let done = snapshot.drain(slice, &mut |path, entry| {
                if !matches!(entry.operation, Operation::Put { .. }) || !heads.get(&path).is_some_and(|head| entry.hlc.as_str() > head.as_str()) { return; }
                found.entry(path.clone()).or_default().push(Event { hlc: entry.hlc, path, operation: entry.operation, base: None, kind: None });
            });
            if !done { pass.seed = Some(snapshot); self.strand.pass = Some(pass); return; }
            pass.at = snapshot.cursors.clone();
        }
        let Ok(origins) = list_origins(&self.settings.store) else { self.strand.pass = Some(pass); return };
        let limit = super::policy("readEvents") as usize;
        let mut over = false;
        'turn: loop {
            let mut moved = false;
            for origin in &origins {
                let target = pass.target.get(origin).copied().unwrap_or_default();
                let from = pass.at.get(origin).copied().unwrap_or_default();
                if after(from, target) { continue; }
                let cursor = match read_event_spans(&self.settings.store, origin, Some(from), None, None, Some(limit), &never) {
                    Ok(spans) => {
                        let mut cursor = from;
                        let mut cut = false;
                        for (event, end) in spans.events.iter().zip(spans.ends.iter()) {
                            if !after(target, *end) { cut = true; break; }
                            cursor = *end;
                            if matches!(event.operation, Operation::Put { .. }) && pass.heads.get(&event.path).is_some_and(|head| event.hlc.as_str() > head.as_str()) { pass.found.entry(event.path.clone()).or_default().push(event.clone()); }
                        }
                        if !cut && !spans.events.is_empty() && after(target, spans.cursor) { cursor = spans.cursor; }
                        if spans.events.is_empty() || cut { target } else { cursor }
                    }
                    Err(_) => target,
                };
                pass.at.insert(origin.clone(), cursor);
                moved = true;
                if started.elapsed() >= slice { over = true; break 'turn; }
            }
            if !moved { break; }
        }
        if over { self.strand.pass = Some(pass); return; }
        self.rejudge_settle(pass, now);
    }

    fn rejudge_settle(&mut self, pass: Pass, now: u64) {
        let mut adopted: Vec<(String, Vec<Event>)> = Vec::new();
        for (path, head_hlc) in &pass.heads {
            let Some((hlc, sha, since)) = self.strand.stranded.get(path).cloned() else { continue };
            if hlc != *head_hlc || !self.manifest.get(path).is_some_and(|entry| entry.hlc == hlc) { continue; }
            let events = pass.found.get(path).cloned().unwrap_or_default();
            let mut candidates: Vec<(String, bool)> = events.iter().map(|event| (event.hlc.clone(), matches!(&event.operation, Operation::Put { sha256, .. } if blob_path(&self.settings.store, sha256).is_ok_and(|blob| blob.exists())))).collect();
            candidates.sort();
            candidates.dedup();
            candidates.reverse();
            candidates.truncate(CANDIDATES_PER_PATH);
            let present = blob_path(&self.settings.store, &sha).is_ok_and(|blob| blob.exists());
            if let Rejudged::Adopt(chosen) = rejudge_verdict(&hlc, present, now.saturating_sub(since), &candidates) {
                if let Some(event) = events.into_iter().find(|event| event.hlc == chosen) { adopted.push((path.clone(), vec![event])); }
            }
        }
        self.strand.next_ms = now.saturating_add(rejudge_policy("passPauseMilliseconds"));
        for (path, events) in adopted {
            let origin = super::hlc_origin(&events[0].hlc).to_owned();
            self.strand.settle(&path);
            self.stuck.remove(&path);
            let _ = self.admit(&origin, events);
        }
    }
}
