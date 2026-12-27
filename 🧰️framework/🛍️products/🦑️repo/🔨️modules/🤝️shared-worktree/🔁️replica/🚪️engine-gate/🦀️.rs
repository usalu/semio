//! 🧯️ The mass-delete breaker of one replica: the own deletes of a publish are judged and paused, the deletes of another origin are judged and kept in `.cache/f/quarantine/<origin>.jsonl` until the operator confirms or discards them; twin of `🧯️delete-breaker/🔗️replica/🟦️.ts`.
//! @see ../🧯️delete-breaker/🧬️schema/🔣️.json

use semio_framework_replica_engine_base::{wall, Error, Known, Settings};
use semio_framework_replica_delete_breaker::{cover, cover_reverts, daemon_entries, finding, latch_from_value, ledger, vacant, vacant_rule, Intent, Item, Latch, Policy, Reason, Share, ShareRow, ShareRule, State};
use semio_framework_replica_journal::{event::{Event, Operation}, hlc::parse_hlc};
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap}, fs, io::Write, path::PathBuf};

const INTENT_CACHE_MS: u64 = 1000;

/// 🧾️ What the audit record of a published delete batch names: the intent that covered some of it and the agent that declared it.
#[derive(Default, Clone, Debug)]
pub struct Audit { pub intent: Option<String>, pub process: Option<String>, pub note: Option<String>, pub reason: Option<&'static str> }

/// 🚦️ What the gate decided about the own deletes of a publish: whether the batch was paused or dropped, and the audit of what passes.
#[derive(Default, Clone, Debug)]
pub struct Admit { pub paused: bool, pub audit: Audit }

/// 🌳️ The live tracked files below a directory of the replica's files.
pub fn tracked_below(files: &BTreeMap<String, Known>, prefix: &str) -> u64 {
    let start = format!("{prefix}/");
    files.range(start.clone()..).take_while(|(path, _)| path.starts_with(&start)).filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).count() as u64
}

/// 🧯️ The breaker states of a replica and the number of quarantined deletes per origin.
#[derive(Default)]
pub struct Gate { quarantined_events: Vec<(String, String)>, pub publish: State, pub origins: HashMap<String, State>, pub quarantined: HashMap<String, u64>, loaded: std::collections::HashSet<String>, release: std::collections::HashSet<String>, rows: HashMap<String, Vec<ShareRow>>, used: HashMap<String, u64>, intents: HashMap<String, (u64, Vec<Intent>)>, vacant: Option<(u64, u64, Vec<String>)> }

fn local(settings: &Settings) -> PathBuf { settings.worktree.join(".cache").join("f") }

/// 🧾️ Appends one decision of the daemon to its audit log; a log that cannot be written never stops a publish.
fn decide(settings: &Settings, kind: &str, origin: &str, count: u64, reason: &str, sample: &[String]) {
    let decision = ledger::Decision { wall_ms: wall(settings), kind: kind.to_owned(), origin: origin.to_owned(), machine: ledger::machine(), pid: u64::from(std::process::id()), count, reason: reason.to_owned(), sample: sample.iter().take(Policy::standard().sample_limit).cloned().collect() };
    let _ = ledger::append_decision(&local(settings), &decision);
}

/// 📂️ The file that keeps the quarantined deletes of one origin.
pub fn quarantine_path(settings: &Settings, origin: &str) -> PathBuf { local(settings).join("quarantine").join(format!("{origin}.jsonl")) }

fn take_confirm(settings: &Settings, wanted: &dyn Fn(&Value) -> bool) -> Option<Value> {
    let file = local(settings).join("delete-breaker-confirm.json");
    let value: Value = serde_json::from_str(&fs::read_to_string(&file).ok()?).ok()?;
    if value["version"] != 1 || !wanted(&value) { return None; }
    fs::remove_file(&file).ok()?;
    Some(value)
}

impl Gate {
    /// 💾️ Keeps the window of the own deletes, its share rows and the pause in `.cache/f/delete-breaker-publish.json`, so that a restart never starts the count over.
    fn keep_publish(&self, settings: &Settings) {
        let rows: Vec<Value> = self.rows.get("publish").into_iter().flatten().map(|row| serde_json::json!([row.ms, row.prefix, row.count])).collect();
        let _ = fs::write(local(settings).join("delete-breaker-publish.json"), serde_json::json!({"version": 1, "state": self.publish.to_value(), "rows": rows}).to_string());
    }

    /// 📂️ Takes up the kept window of the own deletes once.
    fn restore_publish(&mut self, settings: &Settings) {
        if !self.loaded.insert("publish:own".to_owned()) { return; }
        let Some(value) = fs::read_to_string(local(settings).join("delete-breaker-publish.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).filter(|value| value["version"] == 1) else { return };
        let state = &value["state"];
        self.publish = State { stamps: state["stamps"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect(), latched: (!state["latched"].is_null()).then(|| latch_from_value(&state["latched"])), allowance: state["allowance"].as_u64().unwrap_or(0) };
        self.rows.insert("publish".to_owned(), value["rows"].as_array().into_iter().flatten().filter_map(|row| Some(ShareRow { ms: row[0].as_u64()?, prefix: row[1].as_str()?.to_owned(), count: row[2].as_u64()? })).collect());
    }

    /// 🔓️ Lifts the pause of the own deletes when the operator confirmed it; true when it did.
    pub fn lift_publish(&mut self, settings: &Settings) -> bool {
        if self.publish.latched.is_none() { return false; }
        let Some(taken) = take_confirm(settings, &|value| value["scope"] == "publish" && value["decision"] == "confirm") else { return false };
        let count = taken["count"].as_u64().unwrap_or(0);
        self.publish.confirm(count);
        self.keep_publish(settings);
        decide(settings, "confirmed", &settings.origin, count, "operator", &[]);
        true
    }

    /// ↩️ Whether a revert intent of `origin` covers `path` at `now`: the disk content of the path is then published although it is an older copy of the head, once per path of the budget; twin of the revert cover of the TS publish round.
    pub fn revert_covers(&mut self, settings: &Settings, origin: &str, now: u64, path: &str) -> bool {
        let intents = self.intents_of(settings, origin, now);
        !cover_reverts(&intents, origin, now, &[path.to_owned()], &mut self.used).covered.is_empty()
    }

    fn intents_of(&mut self, settings: &Settings, origin: &str, now: u64) -> Vec<Intent> {
        if let Some((at, list)) = self.intents.get(origin) { if now.saturating_sub(*at) < INTENT_CACHE_MS { return list.clone(); } }
        let list = ledger::read_intents(&settings.store, origin, 0);
        self.intents.insert(origin.to_owned(), (now, list.clone()));
        list
    }

    /// 🚦️ Lets the own deletes pass or pauses them. First the local fault rule: a missing or emptied worktree root is an unmounted volume or a wiped directory, never an intent, so every delete is dropped and a `root-vacant` finding is raised until the files are back. Then the declared intents of this origin cover their paths; the breaker (rate, root manifest, share of a directory) judges the rest, and a paused rest is dropped from the batch while the covered paths stay.
    pub fn admit_own(&mut self, settings: &Settings, deletions: &mut Vec<String>, tracked: &dyn Fn(&str) -> u64, live: &dyn Fn() -> u64) -> Admit {
        self.restore_publish(settings);
        self.lift_publish(settings);
        if deletions.is_empty() { self.vacant = None; return Admit::default(); }
        let now = wall(settings);
        let root_present = settings.worktree.is_dir();
        let names = daemon_entries();
        let root_empty = root_present && fs::read_dir(&settings.worktree).is_ok_and(|entries| entries.flatten().all(|entry| names.iter().any(|name| entry.file_name().to_string_lossy() == name.as_str())));
        let (minimum, survivors) = vacant_rule();
        let counted = if root_present && (root_empty || deletions.len() as u64 >= minimum * (10000 - survivors) / 10000) { live() } else { 0 };
        if vacant(root_present, root_empty, counted, deletions.len() as u64) {
            let since = self.vacant.as_ref().map_or(now, |known| known.0);
            let fresh = self.vacant.is_none();
            self.vacant = Some((since, deletions.len() as u64, deletions.iter().take(Policy::standard().sample_limit).cloned().collect()));
            if fresh { decide(settings, "vacant", &settings.origin, deletions.len() as u64, "vacant", deletions); }
            deletions.clear();
            return Admit { paused: true, audit: Audit::default() };
        }
        self.vacant = None;
        let origin = settings.origin.clone();
        let (before, intents) = (self.used.clone(), self.intents_of(settings, &origin, now));
        let covered = cover(&intents, &origin, now, deletions, &mut self.used);
        let spent = self.used.iter().find(|(id, count)| **count > before.get(*id).copied().unwrap_or(0)).map(|(id, _)| id.clone());
        let row = spent.as_ref().and_then(|id| intents.iter().find(|row| &row.id == id));
        let mut audit = Audit { process: row.and_then(|row| row.agent.clone()), note: row.map(|row| row.reason.chars().take(256).collect()), reason: Some("intent"), intent: spent };
        if covered.uncovered.is_empty() { return Admit { paused: false, audit }; }
        let (allowed, was_latched) = (self.publish.allowance > 0, self.publish.latched.is_some());
        let items: Vec<Item> = covered.uncovered.iter().map(|path| Item { ms: now, path: path.clone() }).collect();
        let rows = self.rows.entry("publish".to_owned()).or_default();
        let verdict = self.publish.judge(Policy::standard(), &items, Some(Share { rule: ShareRule::standard(), rows, tracked }));
        self.keep_publish(settings);
        if verdict.admit {
            audit.reason = Some(if audit.intent.is_some() { "intent" } else if allowed { "confirmed" } else { "within-limits" });
            return Admit { paused: false, audit };
        }
        *deletions = covered.covered;
        if !was_latched { decide(settings, "paused", &settings.origin, verdict.count, verdict.to_value()["reason"].as_str().unwrap_or("rate"), &verdict.sample); }
        Admit { paused: true, audit }
    }

    /// 🧾️ Publishes the audit record of the delete batch in the store before its events are appended.
    pub fn record_batch(&self, settings: &Settings, deletions: &[String], files: &BTreeMap<String, Known>, audit: &Audit) -> std::io::Result<String> {
        let wall_ms = wall(settings);
        let id = ledger::new_batch_id(wall_ms);
        let rows: Vec<ledger::Row> = deletions.iter().map(|path| {
            let (base, kind) = match files.get(path).map(|known| &known.entry.operation) {
                Some(Operation::Put { sha256, executable, .. }) => (Some(sha256.clone()), ledger::RowKind::File { executable: *executable }),
                Some(Operation::Link { target }) => (None, ledger::RowKind::Link { target: target.clone() }),
                _ => (None, ledger::RowKind::None),
            };
            ledger::Row { path: path.clone(), base, kind }
        }).collect();
        let batch = ledger::Batch { id: id.clone(), origin: settings.origin.clone(), wall_ms, count: deletions.len() as u64, sample: deletions.iter().take(Policy::standard().sample_limit).cloned().collect(), machine: ledger::machine(), pid: u64::from(std::process::id()), reason: audit.reason.unwrap_or("within-limits").to_owned(), process: audit.process.clone(), intent: audit.intent.clone(), note: audit.note.clone() };
        ledger::write_batch(&settings.store, &batch, &rows)?;
        Ok(id)
    }

    fn origin_state(&mut self, settings: &Settings, origin: &str) -> &mut State {
        if self.loaded.insert(origin.to_owned()) {
            let lines: Vec<String> = fs::read_to_string(quarantine_path(settings, origin)).unwrap_or_default().lines().filter(|line| !line.is_empty()).map(str::to_owned).collect();
            let mut state = State::default();
            let manifest = |line: &String| serde_json::from_str::<Value>(line).ok().and_then(|value| value["path"].as_str().map(|path| Policy::standard().root_manifests.iter().any(|name| name == path))).unwrap_or(false);
            let releasable = !lines.is_empty() && lines.len() as u64 <= Policy::standard().maximum_deletes && !lines.iter().any(manifest);
            if releasable { self.release.insert(origin.to_owned()); }
            if !lines.is_empty() && !releasable {
                let paths: Vec<String> = lines.iter().filter_map(|line| serde_json::from_str::<Value>(line).ok()?["path"].as_str().map(str::to_owned)).collect();
                let policy = Policy::standard();
                let roots: Vec<String> = paths.iter().filter(|path| policy.root_manifests.contains(path)).cloned().collect();
                let mut sample: Vec<String> = Vec::new();
                for path in roots.iter().chain(paths.iter()) { if !sample.contains(path) { sample.push(path.clone()); } }
                sample.truncate(policy.sample_limit);
                let mut unique = roots.clone();
                unique.dedup();
                state.latched = Some(latch_from_value(&serde_json::json!({"reason": if roots.is_empty() { "rate" } else { "root" }, "sinceMs": wall(settings), "count": lines.len(), "roots": unique, "sample": sample})));
                self.quarantined.insert(origin.to_owned(), lines.len() as u64);
            }
            self.origins.insert(origin.to_owned(), state);
        }
        self.origins.entry(origin.to_owned()).or_default()
    }

    /// 🛑️ Whether the quarantine of an origin is full: that origin is not read until the operator answers.
    pub fn full(&mut self, settings: &Settings, origin: &str) -> bool {
        self.origin_state(settings, origin);
        self.quarantined.get(origin).copied().unwrap_or(0) >= Policy::standard().quarantine_maximum_events
    }

    /// 🧯️ The path and hlc of every delete `quarantine_incoming` kept out since the last call.
    pub fn take_quarantined(&mut self) -> Vec<(String, String)> { std::mem::take(&mut self.quarantined_events) }

    /// 🧯️ Splits the events of a peer into the ones to apply and the deletes of a burst, which go to the quarantine file of that origin.
    pub fn quarantine_incoming(&mut self, settings: &Settings, origin: &str, events: Vec<Event>, ) -> Result<Vec<Event>, Error> {
        let all: Vec<&Event> = events.iter().filter(|event| matches!(event.operation, Operation::Delete)).collect();
        if all.is_empty() { return Ok(events); }
        let last = all.iter().map(|event| parse_hlc(&event.hlc).map_or(0, |parsed| parsed.ms)).max().unwrap_or(0);
        let intents = self.intents_of(settings, origin, wall(settings));
        let paths: Vec<String> = all.iter().map(|event| event.path.clone()).collect();
        let covered = cover(&intents, origin, last, &paths, &mut self.used);
        let deletes: Vec<&Event> = all.into_iter().filter(|event| !covered.covered.contains(&event.path)).collect();
        if deletes.is_empty() { return Ok(events); }
        let items: Vec<Item> = deletes.iter().map(|event| Item { ms: parse_hlc(&event.hlc).map_or(0, |parsed| parsed.ms), path: event.path.clone() }).collect();
        self.origin_state(settings, origin);
        let verdict = self.origins.get_mut(origin).expect("origin state").judge(Policy::standard(), &items, None);
        if verdict.admit { return Ok(events); }
        let file = quarantine_path(settings, origin);
        if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
        let mut handle = fs::OpenOptions::new().append(true).create(true).open(&file)?;
        for event in &deletes { writeln!(handle, "{}", event.to_line())?; }
        self.quarantined_events.extend(deletes.iter().map(|event| (event.path.clone(), event.hlc.clone())));
        handle.sync_all()?;
        *self.quarantined.entry(origin.to_owned()).or_default() += deletes.len() as u64;
        decide(settings, "quarantined", origin, deletes.len() as u64, verdict.to_value()["reason"].as_str().unwrap_or("rate"), &verdict.sample);
        let kept: std::collections::HashSet<String> = deletes.iter().map(|event| event.path.clone()).collect();
        Ok(events.into_iter().filter(|event| !(matches!(event.operation, Operation::Delete) && kept.contains(&event.path))).collect())
    }

    /// 📤️ Applies an operator answer for one origin: `confirm` returns the kept deletes, `discard` drops them; either way the latch is lifted.
    pub fn settle(&mut self, settings: &Settings) -> Option<(String, Vec<Event>)> {
        if let Some(origin) = self.release.iter().next().cloned() {
            self.release.remove(&origin);
            let file = quarantine_path(settings, &origin);
            let events: Vec<Event> = fs::read_to_string(&file).unwrap_or_default().lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).collect();
            let _ = fs::remove_file(&file);
            self.quarantined.remove(&origin);
            decide(settings, "released", &origin, events.len() as u64, "auto-release", &[]);
            return Some((origin, events));
        }
        let taken = take_confirm(settings, &|value| value["scope"] == "origin" && value["origin"].is_string())?;
        let origin = taken["origin"].as_str()?.to_owned();
        let file = quarantine_path(settings, &origin);
        let confirm = taken["decision"] == "confirm";
        let events: Vec<Event> = if confirm { fs::read_to_string(&file).unwrap_or_default().lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).collect() } else { Vec::new() };
        self.origin_state(settings, &origin).confirm(if confirm { taken["count"].as_u64().unwrap_or(0) } else { 0 });
        let _ = fs::remove_file(&file);
        decide(settings, if confirm { "confirmed" } else { "discarded" }, &origin, self.quarantined.remove(&origin).unwrap_or(0), "operator", &[]);
        Some((origin, events))
    }

    /// 🩺️ The findings that wait for the operator, at most eight.
    pub fn findings(&self, origin: &str) -> Vec<Value> {
        let policy = Policy::standard();
        let mut found = Vec::new();
        if let Some((since, count, sample)) = &self.vacant { found.push(finding("root-vacant", origin, &Latch { reason: Reason::Vacant, since_ms: *since, count: *count, roots: vec![], sample: sample.clone() }, *count, policy)); }
        if let Some(latch) = &self.publish.latched { found.push(finding("publish-paused", origin, latch, latch.count, policy)); }
        let mut names: Vec<&String> = self.origins.keys().collect();
        names.sort();
        for name in names {
            if let Some(latch) = &self.origins[name].latched { found.push(finding("apply-quarantined", name, latch, latch.count.max(self.quarantined.get(name).copied().unwrap_or(0)), policy)); }
        }
        found.truncate(8);
        found
    }
}
