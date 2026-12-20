//! 🧾️ The proof of the manifest of a replica: a save carries what it claims (rows and digest of the live shared paths it covers), a load compares them with the manifest it rebuilt, and a disagreement is proven against the journals (a sliced, read-only fold into a compact table at the cursors of the load) before anything is dropped; only a proven loss refolds the manifest, once, with the register and the files kept.
//! @see ../../💽️engine-persist/🦀️.rs

use super::{absolute, faults, list_origins, wall, Error, Replica};
use semio_framework_replica_manifest_proof::digest::{self, after, mix, Ledger};
pub use semio_framework_replica_manifest_proof::digest::{Pass, proof_row, rows_proof, LEDGER_FILE, PROOF_MEMO, REFOLD_FILE, TABLE_FILE};
use semio_framework_replica_boundary::{ignore::IgnoreRules, policy::shared};
use semio_framework_replica_journal::{event::{Cursor, Operation}, hlc};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, path::PathBuf, time::Duration};

impl Replica {
    fn ledger_path(&self) -> PathBuf { absolute(&self.settings.worktree, LEDGER_FILE) }

    #[doc(hidden)]
    pub fn read_ledger(&self) -> Ledger { digest::read_ledger(&self.ledger_path()) }

    #[doc(hidden)]
    pub fn write_ledger(&self, ledger: &Ledger) -> Result<(), Error> { Ok(digest::write_ledger(&self.ledger_path(), ledger)?) }

    #[doc(hidden)]
    pub fn live_paths(&self) -> impl Iterator<Item = &str> {
        let rules = self.rules();
        self.manifest.iter().filter(move |(path, entry)| !matches!(entry.operation, Operation::Delete) && proof_row(path) && shared(path, false, &rules)).map(|(path, _)| path.as_str())
    }

    /// 🩹️ Queues every head, put or delete, that neither the register (at the same hlc) nor the queue covers and that this machine did not decide against: the state saves only the register and the queue, so such a head would be gone from the manifest after a restart while the cursors say the head was folded. Returns how many were healed; a typed finding names the first.
    pub fn heal_orphans(&mut self) -> usize {
        let mut healed: Vec<String> = Vec::new();
        for (path, entry) in &self.manifest {
            if (matches!(entry.operation, Operation::Delete) && !self.files.contains_key(path)) || semio_framework_replica_git::index_realm(path) || self.queue.contains(path) || self.unshared(path, &entry.hlc) { continue; }
            if self.files.get(path).is_some_and(|known| known.entry.hlc == entry.hlc) { continue; }
            healed.push(path.clone());
        }
        if healed.is_empty() { return 0; }
        self.stats.healed += healed.len() as u64;
        let (count, first) = (healed.len(), healed[0].clone());
        self.queue.extend(healed);
        let now = wall(&self.settings);
        self.faults.note(faults::Fault { kind: "manifest-gap", origin: self.settings.origin.clone(), path: Some(first), segment: None, byte: None, event: None, reason: format!("{count} heads were in neither the register nor the queue"), since_ms: now, last_ms: now, count: 0 }, now);
        count
    }

    /// 🔎️ The number of remembered row verdicts of `manifest_rows` (test accessor: a pass judges only the rows it does not remember).
    pub fn verdict_count(&self) -> usize { self.verdicts.borrow().1.len() }

    /// 🧪️ Overwrites the remembered verdict of a row (test accessor: proves that a later pass reads the memory and does not judge the row again).
    pub fn remember_verdict(&self, path: &str, verdict: bool) { self.verdicts.borrow_mut().1.insert(path.to_owned(), verdict); }

    /// 🧮️ The number and the digest of the live shared paths of the manifest (what the attestation carries as `manifestRows` and `manifestDigest`): two replicas at the same cursors hold the same live paths, so a smaller number names a manifest that lost rows. Kept until the next fold; the verdict "shared" of a path (a function of the path and the ignore digest, since no row below `.git/objects/` is judged) is remembered per ignore digest, so a fold costs the changed paths and a pass over the table, not a policy judgement of every row.
    pub fn manifest_rows(&self) -> (u64, String) {
        let epoch = (self.stats.folded_events, self.manifest.len() as u64);
        if let Some((seen, count, known, _)) = &*self.proof.borrow() { if (*seen, *count) == epoch { return known.clone(); } }
        let rules = self.rules();
        let mut verdicts = self.verdicts.borrow_mut();
        if verdicts.0 != rules.digest() || verdicts.1.len() > 2 * self.manifest.len() + 1024 { *verdicts = (rules.digest().to_owned(), HashMap::new()); }
        let (found, heads) = digest::rows_heads_proof(self.manifest.iter().filter(|(path, entry)| !matches!(entry.operation, Operation::Delete) && proof_row(path) && match verdicts.1.get(path.as_str()) { Some(known) => *known, None => { let known = shared(path, false, &rules); verdicts.1.insert((*path).clone(), known); known } }).map(|(path, entry)| (path.as_str(), entry.hlc.as_str())));
        drop(verdicts);
        *self.proof.borrow_mut() = Some((epoch.0, epoch.1, found.clone(), heads));
        found
    }

    /// 🧮️ The digest of the live shared paths with the hlc of their heads (`manifestHeads`): informational, because two replicas at equal cursors can hold different heads of a path (held stale puts, refused retired puts, kept or dropped rows decide at fold time); a difference at equal `manifestDigest` is named as a finding, never a block.
    pub fn manifest_heads(&self) -> String {
        self.manifest_rows();
        self.proof.borrow().as_ref().map(|(_, _, _, heads)| heads.clone()).unwrap_or_default()
    }

    /// 🪞️ The bounded summary of the heads of the live shared paths (`origins/<origin>/heads.json`, record `Heads` of the attest schema): the buckets, their root and the newest `sample_limit` heads, over the same rows as `manifest_rows` (whose verdicts it reads), so a reader locates a difference of heads between two replicas at equal cuts to a bucket and to a path.
    /// @see ../../../🎣️tiers/🪞️heads/🧬️schema/🔣️.json
    pub fn heads_summary(&self, sample_limit: usize) -> Value {
        self.manifest_rows();
        let verdicts = self.verdicts.borrow();
        semio_framework_replica_tiers::heads::summary(self.manifest.iter().filter(|(path, entry)| !matches!(entry.operation, Operation::Delete) && proof_row(path) && verdicts.1.get(path.as_str()).copied().unwrap_or(false)).map(|(path, entry)| (path.as_str(), entry.hlc.as_str())), sample_limit)
    }

    /// ⚖️ How far the manifest stands from the plain fold of the journals because of the verdicts of this replica (`manifestJudged`): the rows and the digest of `manifest_rows` corrected by it are equal on every replica at equal cursors, so a difference in `manifestDigest` is either explained by it or a real divergence.
    pub fn manifest_judgement(&self) -> digest::Judgement {
        let rules = self.rules();
        self.judged.judgement(&self.manifest, &|path| shared(path, false, &rules))
    }

    /// 🧾️ The basis of the manifest: `none` while it was only trusted as saved (the journals were compacted and no proof could read them), `save` once it equals what a save of this replica covers. Lift checks and the fleet verdict treat `none` as not proven.
    pub fn manifest_basis(&self) -> &'static str { if self.trusted_only { "none" } else if self.journaled { "journal" } else { "save" } }

    /// 🚧️ Whether publishing waits: during a refold always, during a proof only for a replica that is retired or not yet synced (a synced publisher goes on).
    pub fn publish_blocked(&self) -> bool { self.refolding || (self.trusted_only && self.proof_withhold) || self.seed.as_ref().is_some_and(|seed| seed.why != "proof" && seed.why != "naming") || (self.proving.is_some() && self.proof_withhold) }

    /// 🌱️ Whether a seed from the newest snapshot runs.
    pub fn seed_active(&self) -> bool { self.seed.is_some() }

    /// 🌱️ Starts the seed from the newest snapshot of the store on a thread of its own (cold start without cursors, refold, proof, or the jump over a segment that is gone).
    pub fn start_seed(&mut self, why: &'static str) {
        if self.seed.is_none() { self.seed = Some(super::seed::start(self.settings.store.clone(), why)); }
    }

    /// 🌱️ One slice of the running seed, called every turn: the rows of the snapshot are folded into the manifest (newest hlc wins) or into the table of the proof; when the thread ended the cursors of the snapshot are taken where they are ahead and the queue is computed again. A snapshot that cannot be read leaves the replica as it is, names the failure and retries a refold after a minute.
    pub fn seed_step(&mut self, slice: Duration) {
        let Some(mut seed) = self.seed.take() else { return };
        let naming = seed.why == "naming";
        let proof = seed.why == "proof" || naming;
        let done = if proof {
            let rules = super::rules::rules_of(&self.ignore, &self.manifest, &self.settings.worktree);
            let proving = &mut self.proving;
            seed.drain(slice, &mut |path, entry| {
                if !shared(&path, false, &rules) { return; }
                if naming { if let Some(found) = proving.as_mut().and_then(|pass| pass.naming.as_mut()) { if found.needles.contains(&mix(&path)) && hlc::wins(&entry.hlc, found.found.get(&path).map(|held| held.hlc.as_str())) { found.found.insert(path, entry); } } }
                else if let Some(pass) = proving.as_mut() { pass.take(&path, &entry.hlc, !matches!(entry.operation, Operation::Delete)); }
            })
        } else {
            let manifest = &mut self.manifest;
            seed.drain(slice, &mut |path, entry| { if hlc::wins(&entry.hlc, manifest.get(&path).map(|held| held.hlc.as_str())) { manifest.insert(path, entry); } })
        };
        if !done { self.seed = Some(seed); return; }
        let now = wall(&self.settings);
        if let Some(text) = seed.failure.clone() {
            self.faults.note(faults::Fault { kind: "manifest-unprovable", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason: format!("the newest snapshot could not be read: {text}"), since_ms: now, last_ms: now, count: 0 }, now);
            if proof { self.proving = None; self.trusted_only = true; self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag(); }
            if self.refolding { self.seed_retry_ms = Some(now.saturating_add(60_000)); }
            return;
        }
        if proof {
            let beyond = self.proving.as_ref().is_some_and(|pass| seed.cursors.iter().any(|(origin, cursor)| !pass.target.get(origin).is_some_and(|target| after(*target, *cursor))));
            if beyond { self.proving = None; self.trusted_only = true; self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag(); return; }
            if let Some(pass) = self.proving.as_mut() {
                let at = match pass.naming.as_mut() { Some(found) if naming => &mut found.at, _ => &mut pass.at };
                for (origin, cursor) in &seed.cursors { if !at.get(origin).is_some_and(|held| after(*held, *cursor)) { at.insert(origin.clone(), *cursor); } }
            }
            return;
        }
        for (origin, cursor) in &seed.cursors { if !self.cursors.get(origin).is_some_and(|held| after(*held, *cursor)) { self.cursors.insert(origin.clone(), *cursor); } }
        if !seed.hlc.is_empty() { if let Ok(clock) = hlc::merge(self.clock, &seed.hlc, now.saturating_add(super::policy("futureMilliseconds"))) { self.clock = clock; } }
        *self.proof.borrow_mut() = None;
        self.faults.resolve_kind("journal-gap");
        self.seeded = true;
        self.requeue();
        self.stats.unsaved_events += 1;
        self.stats.folded_events += seed.rows;
    }

    /// 🌱️ Starts the jump over a segment that is gone (the older events live in the snapshot only) at most every five minutes.
    pub fn jump_step(&mut self) {
        let now = wall(&self.settings);
        if self.jump_wanted && self.seed.is_none() && now >= self.seed_next_ms { self.jump_wanted = false; self.seed_next_ms = now.saturating_add(300_000); self.start_seed("jump"); }
    }

    /// 🔁️ Whether a refold runs.
    pub fn refold_active(&self) -> bool { self.refolding }

    /// 🔬️ How many origins the running proof has read at least one slice of (what a restart resumed from its table).
    pub fn proof_origins_read(&self) -> usize { self.proving.as_ref().map_or(0, |pass| pass.at.len()) }

    /// 🔬️ Whether a proof runs.
    pub fn proof_active(&self) -> bool { self.proving.is_some() }

    /// 🔁️ How far the proof or the refold is: the segments read of all origins against the segments they hold (a coarse, steadily growing figure for the progress of the beat), and `(0, 0)` while none runs.
    pub fn refold_progress(&self) -> (u64, u64) {
        if let Some(seed) = &self.seed { let read = seed.progress(); return (read, read.max(1_100_000)); }
        if let Some(pass) = &self.proving {
            let (done, total) = pass.target.iter().fold((0u64, 0u64), |(done, total), (origin, target)| (done + pass.at.get(origin).map_or(0, |cursor| cursor.segment.min(target.segment)), total + target.segment));
            return (done, total.max(1));
        }
        if !self.refolding { return (0, 0); }
        let Ok(origins) = list_origins(&self.settings.store) else { return (0, 0) };
        let (mut done, mut total) = (0u64, 0u64);
        for origin in origins {
            let Ok(Some(head)) = semio_framework_replica_journal::read::read_head(&self.settings.store, &origin) else { continue };
            total += head.segment + 1;
            done += self.cursors.get(&origin).map_or(0, |cursor| (cursor.segment + 1).min(head.segment + 1));
        }
        (done, total)
    }

    /// 🧾️ Decides at open whether the manifest rebuilt from the state can be trusted. A marker of a refold in progress continues it. A state whose proof equals the rebuilt rows is trusted. Any other state (no proof, or a different one) is proven against the journals before anything is dropped, a proof only reads, so it runs at every open; once a refold completed or failed twice the proof repairs the named lost rows individually and never refolds again, and a difference it cannot name is a finding of the attestation.
    pub fn judge_loaded_manifest(&mut self) -> Result<(), Error> {
        let marker = fs::read_to_string(absolute(&self.settings.worktree, REFOLD_FILE)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
        if let Some(found) = marker {
            if found["phase"] == "fold" { self.refolding = true; self.seeded = false; self.start_seed("refold"); return Ok(()); }
            return self.drop_for_refold(found["reason"].as_str().unwrap_or("refold marker").to_owned());
        }
        let rebuilt = rows_proof(self.live_paths());
        let saved = self.memos.get(PROOF_MEMO).and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok()).and_then(|value| Some((value["rows"].as_u64()?, value["digest"].as_str()?.to_owned())));
        self.trusted_only = self.memos.get(PROOF_MEMO).and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok()).is_some_and(|value| value["basis"] == "none");
        let basis = self.memos.get(PROOF_MEMO).and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok()).and_then(|value| value["basis"].as_str().map(str::to_owned));
        if saved.as_ref() == Some(&rebuilt) && basis.as_deref() == Some("journal") { self.journaled = true;
            self.trusted_only = false; return self.write_ledger(&Ledger::default()); }
        self.start_proof(&rebuilt);
        Ok(())
    }

    /// 🗜️ The first origin whose journal no longer starts at segment 0 (its older events live in snapshots only) with the number of its first segment: a proof or refold from the segments alone cannot read such a store.
    #[doc(hidden)]
    pub fn compacted_origin(&self) -> Option<(String, u64)> {
        let origins = list_origins(&self.settings.store).ok()?;
        for origin in origins {
            let directory = semio_framework_replica_journal::store::store_paths(&self.settings.store).origins.join(&origin).join("segments");
            let Ok(listing) = fs::read_dir(directory) else { continue };
            let first = listing.filter_map(Result::ok).filter_map(|file| file.file_name().to_string_lossy().split('.').next().and_then(|stem| stem.parse::<u64>().ok())).min();
            if let Some(first) = first.filter(|first| *first > 0) { return Some((origin, first)); }
        }
        None
    }


    #[doc(hidden)]
    pub fn start_proof(&mut self, rebuilt: &(u64, String)) {
        let target = self.cursors.clone();
        let loaded: HashSet<u64> = self.live_paths().map(mix).collect();
        let (at, table) = self.resume_table(&target).unwrap_or_default();
        self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag();
        let compacted = at.is_empty() && self.compacted_origin().is_some();
        self.proving = Some(Pass { target, at, table, loaded, rows: rebuilt.0, digest: rebuilt.1.clone(), saved_ms: wall(&self.settings), naming: None });
        if compacted { self.start_seed("proof"); }
    }

    fn resume_table(&self, target: &BTreeMap<String, Cursor>) -> Option<(BTreeMap<String, Cursor>, HashMap<u64, (String, bool)>)> { digest::resume_table(&absolute(&self.settings.worktree, TABLE_FILE), target) }







    /// 🔁️ Counts the attempt in the ledger, then drops the manifest and the cursors and keeps the register and the files: the next rounds fold every origin again from its first segment, in slices, while nothing is published (`refolding`). The marker is written first, the emptied state is saved, then the marker says `fold`; a kill at any point repeats the step and a state saved during the fold resumes at its cursors.
    pub fn begin_refold(&mut self, reason: String) -> Result<(), Error> {
        let mut ledger = self.read_ledger();
        ledger.attempts += 1;
        self.write_ledger(&ledger)?;
        self.drop_for_refold(reason)
    }

    fn drop_for_refold(&mut self, reason: String) -> Result<(), Error> {
        let marker = absolute(&self.settings.worktree, REFOLD_FILE);
        let now = wall(&self.settings);
        let write = |phase: &str, why: &str| -> Result<(), Error> {
            if let Some(parent) = marker.parent() { fs::create_dir_all(parent)?; }
            let temp = marker.with_extension("json.tmp");
            fs::write(&temp, json!({"version": 1, "phase": phase, "atMs": now, "reason": why}).to_string())?;
            fs::rename(&temp, &marker)?;
            Ok(())
        };
        write("clear", &reason)?;
        self.manifest.clear();
        self.judged.clear();
        self.cursors.clear();
        self.queue.clear();
        self.pending.clear();
        self.dropped.clear();
        self.stuck.clear();
        *self.proof.borrow_mut() = None;
        self.refolding = true;
        self.seeded = false;
        self.save_state(&|| false)?;
        write("fold", &reason)?;
        self.start_seed("refold");
        self.faults.note(faults::Fault { kind: "manifest-refold", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
        Ok(())
    }

}
