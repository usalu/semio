//! 🧾️ The proof of the manifest of a replica: a save carries what it claims (rows and digest of the live shared paths it covers), a load compares them with the manifest it rebuilt, and a disagreement is proven against the journals (a sliced, read-only fold into a compact table at the cursors of the load) before anything is dropped; only a proven loss refolds the manifest, once, with the register and the files kept.
//! @see ../../💽️engine-persist/🦀️.rs

use super::{absolute, faults, list_origins, never, seed, wall, Error, Replica};
use semio_framework_replica_manifest_proof::digest::{self, after, mix, Ledger, Naming, EXAMPLES, NAMED_LIMIT, REFOLD_ATTEMPTS, STAGGER_MILLISECONDS, TABLE_SAVE_MILLISECONDS};
pub use semio_framework_replica_manifest_proof::digest::{Pass, proof_row, rows_proof, LEDGER_FILE, PROOF_MEMO, REFOLD_FILE, TABLE_FILE};
use semio_framework_replica_boundary::{ignore::IgnoreRules, policy::{link_refusal, shared}};
use semio_framework_replica_journal::{event::{Cursor, Entry, Operation}, hlc, read::read_event_spans};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, io::{BufRead, Write}, path::PathBuf, time::{Duration, Instant}};

impl Replica {
    fn ledger_path(&self) -> PathBuf { absolute(&self.settings.worktree, LEDGER_FILE) }

    fn read_ledger(&self) -> Ledger { digest::read_ledger(&self.ledger_path()) }

    fn write_ledger(&self, ledger: &Ledger) -> Result<(), Error> { Ok(digest::write_ledger(&self.ledger_path(), ledger)?) }

    fn live_paths(&self) -> impl Iterator<Item = &str> {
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

    /// ⚖️ How far the manifest stands from the plain fold of the journals because of the verdicts of this replica (`manifestJudged`): the rows and the digest of `manifest_rows` corrected by it are equal on every replica at equal cursors, so a difference in `manifestDigest` is either explained by it or a real divergence.
    pub fn manifest_judgement(&self) -> digest::Judgement {
        let rules = self.rules();
        self.judged.judgement(&self.manifest, &|path| shared(path, false, &rules))
    }

    /// 🧾️ The basis of the manifest: `none` while it was only trusted as saved (the journals were compacted and no proof could read them), `save` once it equals what a save of this replica covers. Lift checks and the fleet verdict treat `none` as not proven.
    pub fn manifest_basis(&self) -> &'static str { if self.trusted_only { "none" } else if self.journaled { "journal" } else { "save" } }

    /// 🚧️ Whether publishing waits: during a refold always, during a proof only for a replica that is retired or not yet synced (a synced publisher goes on).
    pub fn publish_blocked(&self) -> bool { self.refolding || (self.trusted_only && self.proof_withhold) || self.seed.as_ref().is_some_and(|seed| (seed.why != "proof" && seed.why != "naming")) || (self.proving.is_some() && self.proof_withhold) }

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
    pub(crate) fn compacted_origin(&self) -> Option<(String, u64)> {
        let origins = list_origins(&self.settings.store).ok()?;
        for origin in origins {
            let directory = semio_framework_replica_journal::store::store_paths(&self.settings.store).origins.join(&origin).join("segments");
            let Ok(listing) = fs::read_dir(directory) else { continue };
            let first = listing.filter_map(Result::ok).filter_map(|file| file.file_name().to_string_lossy().split('.').next().and_then(|stem| stem.parse::<u64>().ok())).min();
            if let Some(first) = first.filter(|first| *first > 0) { return Some((origin, first)); }
        }
        None
    }

    fn start_proof(&mut self, rebuilt: &(u64, String)) {
        let target = self.cursors.clone();
        let loaded: HashSet<u64> = self.live_paths().map(mix).collect();
        let (at, table) = self.resume_table(&target).unwrap_or_default();
        self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag();
        let compacted = at.is_empty() && self.compacted_origin().is_some();
        self.proving = Some(Pass { target, at, table, loaded, rows: rebuilt.0, digest: rebuilt.1.clone(), saved_ms: wall(&self.settings), naming: None });
        if compacted { self.start_seed("proof"); }
    }

    fn resume_table(&self, target: &BTreeMap<String, Cursor>) -> Option<(BTreeMap<String, Cursor>, HashMap<u64, (String, bool)>)> { digest::resume_table(&absolute(&self.settings.worktree, TABLE_FILE), target) }

    fn save_table(&self, pass: &Pass) { digest::save_table(&absolute(&self.settings.worktree, TABLE_FILE), pass) }

    /// 🔬️ One slice of the running proof, called every turn behind the refresh: reads the events of every origin up to the cursors of the load into the table, keeps the table for a restart once a minute, and at the end judges the difference.
    pub fn proof_step(&mut self, slice: Duration) {
        if self.seed.is_some() { return; }
        let Some(mut pass) = self.proving.take() else { return };
        let started = Instant::now();
        self.proof_withhold = self.own_retired() || self.rebaseline_active() || self.register_lag();
        let Ok(origins) = list_origins(&self.settings.store) else { self.proving = Some(pass); return };
        let limit = super::policy("readEvents") as usize;
        let store = self.settings.store.clone();
        let rules = super::rules::rules_of(&self.ignore, &self.manifest, &self.settings.worktree);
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

    fn judge_proof(&mut self, mut pass: Pass) {
        let live: HashSet<u64> = pass.table.iter().filter(|(_, (_, live))| *live).map(|(key, _)| *key).collect();
        let missing: HashSet<u64> = live.iter().filter(|key| !pass.loaded.contains(key)).copied().collect();
        let extra: HashSet<u64> = pass.loaded.iter().filter(|key| !live.contains(key)).copied().collect();
        let _ = fs::remove_file(absolute(&self.settings.worktree, TABLE_FILE));
        if missing.is_empty() && extra.is_empty() {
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
        let (journal_rows, manifest_rows, count) = (live.len() as u64, pass.rows, missing.len() as u64);
        let needles: HashSet<u64> = if missing.len() <= NAMED_LIMIT { missing } else { HashSet::new() };
        pass.table = HashMap::new();
        pass.loaded = HashSet::new();
        let naming = Naming { needles, found: BTreeMap::new(), at: BTreeMap::new(), extra: named, journal_rows, manifest_rows, missing: count };
        let wanted = !naming.needles.is_empty();
        pass.naming = Some(naming);
        if !wanted { self.explain_difference(pass); return; }
        self.proving = Some(pass);
        if self.compacted_origin().is_some() { self.start_seed("naming"); }
    }

    /// 🔬️ Explains every differing row by its path: held by the publish gate (the origin of the winning event is held), unshared by the rules of this machine, or lost. Explained rows are counted per reason in the attestation (`manifestExplained`); a lost row is put into the manifest and queued again with a `manifest-gap` finding; only more than a thousandth of the rows lost, or more differences than can be named, refolds the whole manifest.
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
        let (mut explained, lost) = digest::classify(judged, &self.settings.origin, &|origin| held.contains(origin), &|path, hlc| audit.contains(&(path.to_owned(), hlc.to_owned())));
        if !naming.extra.is_empty() { explained.insert("extra".into(), naming.extra.len() as u64); }
        if !lost.is_empty() {
            let rows: String = lost.iter().take(NAMED_LIMIT).map(|(path, entry)| format!("{}\n", json!({"path": path, "hlc": entry.hlc, "operation": match &entry.operation { Operation::Put { .. } => "put", Operation::Link { .. } => "link", Operation::Delete => "delete" }}))).collect();
            let target = absolute(&self.settings.worktree, ".cache/f/boot/proof-lost.jsonl");
            if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
            let _ = fs::write(target, rows);
        }
        let cannot_name = unnamed > 0;
        let ledger = self.read_ledger();
        let spent = ledger.completed.is_some() || ledger.attempts >= REFOLD_ATTEMPTS;
        if digest::needs_refold(lost.len() as u64, cannot_name, naming.manifest_rows, naming.journal_rows) && spent && cannot_name {
            let reason = format!("the journals hold {} live rows, the manifest {}; {} lost, {} not named after {} refolds", naming.journal_rows, naming.manifest_rows, lost.len(), unnamed, ledger.attempts);
            let now = wall(&self.settings);
            self.faults.note(faults::Fault { kind: "manifest-unproven", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason: reason.clone(), since_ms: now, last_ms: now, count: 0 }, now);
            self.manifest_finding = Some(reason);
            self.manifest_explained = explained;
            return;
        }
        if !spent && digest::needs_refold(lost.len() as u64, cannot_name, naming.manifest_rows, naming.journal_rows) {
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

    fn refold_after_proof(&mut self, full: String) {
        let delay = if self.proof_withhold { STAGGER_MILLISECONDS * (mix(&self.settings.origin) % 1_000) / 1_000 } else { 0 };
        self.refold_delay_ms = delay;
        let _ = self.refold_later(full);
    }

    /// 🔁️ Orders a refold after the stagger of this replica (`refold_delay_ms`, only for a replica that is retired or not yet synced, so that a fleet does not read the whole store at once); until then it publishes nothing and attests no sync.
    fn refold_later(&mut self, reason: String) -> Result<(), Error> {
        self.refolding = true;
        if self.refold_delay_ms == 0 { return self.begin_refold(reason); }
        self.refold_due = Some((wall(&self.settings).saturating_add(self.refold_delay_ms), reason));
        Ok(())
    }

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

    /// 🔁️ One step of a running refold, called every turn behind the refresh: when every origin is read to its head, nothing is pending and no origin is capped, the queue is computed again from the register against the whole manifest, the complete state is saved with its proof, the ledger records the rows of the completed refold and the marker goes.
    pub fn refold_step(&mut self) {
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
}
