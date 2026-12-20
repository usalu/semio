//! 🧾️ The proof step of a replica: the rolling check of the manifest against the journal, its explanation of a difference and the refold that follows.
//! @see ../../🧾️manifest-proof/🦀️.rs

use semio_framework_replica_boundary::policy::{link_refusal, shared};
use semio_framework_replica_engine::{never, Replica};
use semio_framework_replica_engine_base::{Error, absolute, policy, wall};
use semio_framework_replica_journal::{faults, hlc, event::{Entry, Event, Operation}, read::read_event_spans, store::list_origins};
use semio_framework_replica_manifest_proof::{digest, digest::{EXAMPLES, Ledger, NAMED_LIMIT, Naming, REFOLD_ATTEMPTS, STAGGER_MILLISECONDS, TABLE_SAVE_MILLISECONDS, after, mix}};
use serde_json::json;
use std::{fs, collections::{BTreeMap, HashMap, HashSet}, time::{Duration, Instant}};
use semio_framework_replica_manifest_proof::digest::{Pass, proof_row, rows_proof, REFOLD_FILE, TABLE_FILE};

pub trait Proof {
    /// 🔬️ One slice of the running proof, called every turn behind the refresh: reads the events of every origin up to the cursors of the load into the table, keeps the table for a restart once a minute, and at the end judges the difference.
    fn proof_step(&mut self, slice: Duration);
}

impl Proof for Replica {
    fn proof_step(&mut self, slice: Duration) {
        if self.seed.is_some() { return; }
        let Some(mut pass) = self.proving.take() else { return };
        let started = Instant::now();
        self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag();
        let Ok(origins) = list_origins(&self.settings.store) else { self.proving = Some(pass); return };
        let limit = policy("readEvents") as usize;
        let store = self.settings.store.clone();
        let rules = semio_framework_replica_engine::rules::rules_of(&self.ignore, &self.manifest, &self.settings.worktree);
        let (mut over, mut gone) = (false, None::<String>);
        'turn: loop {
            let mut moved = false;
            for origin in &origins {
                let target = pass.target.get(origin).copied().unwrap_or_default();
                let (naming, from) = match &pass.naming { Some(found) => (true, found.at.get(origin).copied().unwrap_or_default()), None => (false, pass.at.get(origin).copied().unwrap_or_default()) };
                if after(from, target) { continue; }
                let spans = match read_event_spans(&store, origin, Some(from), None, None, Some(limit), &never) {
                    Ok(spans) => spans,
                    Err(semio_framework_replica_journal::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => { gone = Some(origin.clone()); break 'turn; }
                    Err(_) => { over = true; break 'turn; }
                };
                let mut cursor = from;
                let mut cut = false;
                for (event, end) in spans.events.iter().zip(spans.ends.iter()) {
                    if !after(target, *end) { cut = true; break; }
                    cursor = *end;
                    if let Some(found) = pass.naming.as_mut() { if found.needles.contains(&mix(&event.path)) && hlc::wins(&event.hlc, found.found.get(&event.path).map(|held| held.hlc.as_str())) { found.found.insert(event.path.clone(), event.entry()); } }
                    else if shared(&event.path, false, &rules) { pass.take(&event.path, &event.hlc, !matches!(event.operation, Operation::Delete)); }
                }
                if !cut && !spans.events.is_empty() && after(target, spans.cursor) { cursor = spans.cursor; }
                if spans.events.is_empty() || cut { cursor = target; }
                if naming { if let Some(found) = pass.naming.as_mut() { found.at.insert(origin.clone(), cursor); } } else { pass.at.insert(origin.clone(), cursor); }
                moved = true;
                if started.elapsed() >= slice { over = true; break 'turn; }
            }
            if !moved { break; }
        }
        if let Some(origin) = gone {
            let now = wall(&self.settings);
            self.faults.note(faults::Fault { kind: "manifest-unprovable", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason: format!("the journal of {origin} does not start where the proof reads and no snapshot supplies the older events"), since_ms: now, last_ms: now, count: 0 }, now);
            self.trusted_only = true;
            self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag();
            return;
        }
        if over {
            if pass.naming.is_none() && wall(&self.settings).saturating_sub(pass.saved_ms) >= TABLE_SAVE_MILLISECONDS { self.save_table(&pass); pass.saved_ms = wall(&self.settings); }
            self.proving = Some(pass);
            return;
        }
        if pass.naming.is_none() { self.judge_proof(pass); } else { self.explain_difference(pass); }
    }
}

pub(crate) trait ProofSteps {
    /// 🔬️ Explains every differing row by its path: held by the publish gate (the origin of the winning event is held), unshared by the rules of this machine, or lost. Explained rows are counted per reason in the attestation (`manifestExplained`); a lost row is put into the manifest and queued again with a `manifest-gap` finding; only more than a thousandth of the rows lost, or more differences than can be named, refolds the whole manifest.
    fn explain_difference(&mut self, pass: Pass);
    fn judge_proof(&mut self, pass: Pass);
    /// 🔬️ Starts a proof against the journals for a receive-only restart: it names the paths whose head in the manifest is older than the newest event of the journals (`judge_proof`), however that came about, so the compare takes the fleet head for each of them.
    fn prove_heads(&mut self);
    fn refold_after_proof(&mut self, full: String);
    /// 🔁️ Orders a refold after the stagger of this replica (`refold_delay_ms`, only for a replica that is retired or not yet synced, so that a fleet does not read the whole store at once); until then it publishes nothing and attests no sync.
    fn refold_later(&mut self, reason: String) -> Result<(), Error>;
    /// 🔁️ One step of a running refold, called every turn behind the refresh: when every origin is read to its head, nothing is pending and no origin is capped, the queue is computed again from the register against the whole manifest, the complete state is saved with its proof, the ledger records the rows of the completed refold and the marker goes.
    fn refold_step(&mut self);
    fn save_table(&self, pass: &Pass);
}

impl ProofSteps for Replica {
    fn explain_difference(&mut self, pass: Pass) {
        let Some(naming) = pass.naming else { return };
        self.proving = None;
        let unnamed = naming.missing.saturating_sub(naming.found.len() as u64);
        let judged: Vec<(String, Entry, bool)> = { let rules = self.rules(); naming.found.into_iter().map(|(path, entry)| {
            let refused = match &entry.operation { Operation::Link { target } => !shared(&path, false, &rules) || link_refusal(&path, target).is_some(), Operation::Put { .. } => !shared(&path, false, &rules), Operation::Delete => false };
            (path, entry, refused)
        }).collect() };
        for (path, entry, _) in &judged { self.judged.keep(path, &entry.hlc, !matches!(entry.operation, Operation::Delete)); }
        let origins: HashSet<String> = judged.iter().filter_map(|(_, entry, _)| hlc::parse_hlc(&entry.hlc).ok().map(|parsed| parsed.origin)).collect();
        let held: HashSet<String> = origins.into_iter().filter(|origin| *origin != self.settings.origin && self.publisher_held(origin)).collect();
        let audit = digest::read_audit(&absolute(&self.settings.worktree, ".cache/f/held-stale.jsonl"));
        let audited: Vec<(String, Entry)> = judged.iter().filter(|(path, entry, _)| matches!(entry.operation, Operation::Put { .. }) && audit.contains(&(path.to_owned(), entry.hlc.clone()))).map(|(path, entry, _)| (path.clone(), entry.clone())).collect();
        for (path, entry) in audited { self.remember_hold(&Event { hlc: entry.hlc, path, operation: entry.operation, base: None, kind: None }); }
        let (mut explained, lost) = digest::classify(judged, &self.settings.origin, &|origin| held.contains(origin), &|path, hlc| audit.contains(&(path.to_owned(), hlc.to_owned())));
        if !naming.extra.is_empty() { explained.insert("extra".into(), naming.extra.len() as u64); }
        if !lost.is_empty() {
            let rows: String = lost.iter().take(NAMED_LIMIT).map(|(path, entry)| format!("{}\n", json!({"path": path, "hlc": entry.hlc, "operation": match &entry.operation { Operation::Put { .. } => "put", Operation::Link { .. } => "link", Operation::Delete => "delete" }}))).collect();
            let target = absolute(&self.settings.worktree, ".cache/f/boot/proof-lost.jsonl");
            if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
            let _ = fs::write(target, rows);
        }
        let gap = lost.iter().filter(|(path, _)| !self.manifest.get(path).is_some_and(|entry| !matches!(entry.operation, Operation::Delete))).count() as u64;
        let cannot_name = unnamed > 0;
        let ledger = self.read_ledger();
        let spent = ledger.completed.is_some() || ledger.attempts >= REFOLD_ATTEMPTS;
        if digest::needs_refold(gap, cannot_name, naming.manifest_rows, naming.journal_rows) && spent && cannot_name {
            let reason = format!("the journals hold {} live rows, the manifest {}; {} lost, {} not named after {} refolds", naming.journal_rows, naming.manifest_rows, lost.len(), unnamed, ledger.attempts);
            let now = wall(&self.settings);
            self.faults.note(faults::Fault { kind: "manifest-unproven", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason: reason.clone(), since_ms: now, last_ms: now, count: 0 }, now);
            self.manifest_finding = Some(reason);
            self.manifest_explained = explained;
            return;
        }
        if !spent && digest::needs_refold(gap, cannot_name, naming.manifest_rows, naming.journal_rows) {
            let examples: Vec<&str> = lost.iter().take(EXAMPLES).map(|(path, _)| path.as_str()).collect();
            let reason = format!("the journals hold {} live rows, the manifest {}; {} lost, {} not named, {:?} explained, e.g. {}", naming.journal_rows, naming.manifest_rows, lost.len(), unnamed, explained, examples.join(", "));
            self.manifest_explained = explained;
            self.refold_after_proof(reason);
            return;
        }
        let count = lost.len();
        let first = lost.first().map(|(path, _)| path.clone());
        for (path, entry) in lost { if hlc::wins(&entry.hlc, self.manifest.get(&path).map(|held| held.hlc.as_str())) { self.manifest.insert(path.clone(), entry); } self.queue.insert(path); }
        if count > 0 {
            let now = wall(&self.settings);
            self.faults.note(faults::Fault { kind: "manifest-gap", origin: self.settings.origin.clone(), path: first, segment: None, byte: None, event: None, reason: format!("{count} live rows of the journals were missing from the manifest and are queued again individually"), since_ms: now, last_ms: now, count: 0 }, now);
        }
        self.manifest_explained = explained;
        self.journaled = true;
            self.trusted_only = false;
        let _ = self.write_ledger(&Ledger::default());
        self.stats.unsaved_events += 1;
        *self.proof.borrow_mut() = None;
    }
    fn judge_proof(&mut self, mut pass: Pass) {
        let live: HashSet<u64> = pass.table.iter().filter(|(_, (_, live))| *live).map(|(key, _)| *key).collect();
        let missing: HashSet<u64> = live.iter().filter(|key| !pass.loaded.contains(key)).copied().collect();
        let extra: HashSet<u64> = pass.loaded.iter().filter(|key| !live.contains(key)).copied().collect();
        let behind: HashSet<u64> = { let rules = self.rules(); self.manifest.iter().filter(|(path, entry)| !matches!(entry.operation, Operation::Delete) && proof_row(path) && shared(path, false, &rules) && pass.table.get(&mix(path)).is_some_and(|(newest, alive)| *alive && hlc::wins(newest, Some(entry.hlc.as_str())))).map(|(path, _)| mix(path)).collect() };
        let _ = fs::remove_file(absolute(&self.settings.worktree, TABLE_FILE));
        if missing.is_empty() && extra.is_empty() && behind.is_empty() {
            let _ = self.write_ledger(&Ledger::default());
            self.manifest_explained.clear();
            self.journaled = true;
            self.trusted_only = false;
            self.stats.unsaved_events += 1;
            *self.proof.borrow_mut() = None;
            self.proving = None;
            return;
        }
        let named: Vec<String> = self.manifest.keys().filter(|path| extra.contains(&mix(path))).take(NAMED_LIMIT).cloned().collect();
        for path in &named { if let Some((hlc_text, false)) = pass.table.get(&mix(path)) { self.judged.keep(path, hlc_text, false); } }
        let needles: HashSet<u64> = if missing.len() <= NAMED_LIMIT { missing.union(&behind).copied().take(NAMED_LIMIT.max(missing.len())).collect() } else { HashSet::new() };
        let (journal_rows, manifest_rows, count) = (live.len() as u64, pass.rows, (missing.len() as u64).max(needles.len() as u64));
        pass.table = HashMap::new();
        pass.loaded = HashSet::new();
        let naming = Naming { needles, found: BTreeMap::new(), at: BTreeMap::new(), extra: named, journal_rows, manifest_rows, missing: count };
        let wanted = !naming.needles.is_empty();
        pass.naming = Some(naming);
        if !wanted { self.explain_difference(pass); return; }
        self.proving = Some(pass);
        if self.compacted_origin().is_some() { self.start_seed("naming"); }
    }
    fn prove_heads(&mut self) {
        let rebuilt = rows_proof(self.live_paths());
        self.start_proof(&rebuilt);
    }
    fn refold_after_proof(&mut self, full: String) {
        let delay = if self.proof_withhold { STAGGER_MILLISECONDS * (mix(&self.settings.origin) % 1_000) / 1_000 } else { 0 };
        self.refold_delay_ms = delay;
        let _ = self.refold_later(full);
    }
    fn refold_later(&mut self, reason: String) -> Result<(), Error> {
        self.refolding = true;
        if self.refold_delay_ms == 0 { return self.begin_refold(reason); }
        self.refold_due = Some((wall(&self.settings).saturating_add(self.refold_delay_ms), reason));
        Ok(())
    }
    fn refold_step(&mut self) {
        if !self.refolding { return; }
        if let Some((due, _)) = &self.refold_due {
            if wall(&self.settings) < *due { return; }
            let (_, reason) = self.refold_due.take().unwrap_or_default();
            if self.begin_refold(reason).is_err() { self.refold_due = Some((wall(&self.settings).saturating_add(60_000), "the drop could not be saved".to_owned())); }
            return;
        }
        if let Some(due) = self.seed_retry_ms { if self.seed.is_none() && !self.seeded && wall(&self.settings) >= due { self.seed_retry_ms = None; self.start_seed("refold"); } }
        if self.seed.is_some() || !self.seeded || !self.pending.is_empty() || !self.capped.is_empty() { return; }
        let Ok(origins) = list_origins(&self.settings.store) else { return };
        for origin in origins {
            let Ok(Some(head)) = semio_framework_replica_journal::read::read_head(&self.settings.store, &origin) else { continue };
            if !self.cursors.get(&origin).is_some_and(|cursor| (cursor.segment, cursor.bytes) >= (head.segment, head.bytes)) { return; }
        }
        self.requeue();
        if self.save_state(&|| false).is_err() { return; }
        let rows = rows_proof(self.live_paths());
        let mut ledger = self.read_ledger();
        ledger.completed = Some(rows);
        if self.write_ledger(&ledger).is_err() { return; }
        let _ = fs::remove_file(absolute(&self.settings.worktree, REFOLD_FILE));
        self.refolding = false;
        self.journaled = true;
            self.trusted_only = false;
        *self.proof.borrow_mut() = None;
        self.faults.resolve_kind("manifest-refold");
    }
    fn save_table(&self, pass: &Pass) { digest::save_table(&absolute(&self.settings.worktree, TABLE_FILE), pass) }
}
