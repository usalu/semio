//! 🧯️ The mass-delete breaker of one replica: the own deletes of a publish are judged and paused, the deletes of another origin are judged and kept in `.cache/f/quarantine/<origin>.jsonl` until the operator confirms or discards them; twin of `🧯️delete-breaker/🔗️replica/🟦️.ts`.
//! @see ../../🧯️delete-breaker/🧬️schema/🔣️.json

use super::{wall, Error, Known, Settings};
use semio_framework_replica_delete_breaker::{cover, finding, latch_from_value, ledger, vacant, vacant_rule, Intent, Item, Latch, Policy, Reason, Share, ShareRow, ShareRule, State};
use semio_framework_replica_journal::{event::{Event, Operation}, hlc::parse_hlc};
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap}, fs, io::Write, path::PathBuf};

const INTENT_CACHE_MS: u64 = 1000;

/// 🧾️ What the audit record of a published delete batch names: the intent that covered some of it and the agent that declared it.
#[derive(Default, Clone, Debug)]
pub struct Audit { pub intent: Option<String>, pub process: Option<String> }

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
pub struct Gate { pub publish: State, pub origins: HashMap<String, State>, pub quarantined: HashMap<String, u64>, loaded: std::collections::HashSet<String>, release: std::collections::HashSet<String>, rows: HashMap<String, Vec<ShareRow>>, used: HashMap<String, u64>, intents: HashMap<String, (u64, Vec<Intent>)>, vacant: Option<(u64, u64, Vec<String>)> }

fn local(settings: &Settings) -> PathBuf { settings.worktree.join(".cache").join("f") }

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
    /// 🔓️ Lifts the pause of the own deletes when the operator confirmed it; true when it did.
    pub fn lift_publish(&mut self, settings: &Settings) -> bool {
        if self.publish.latched.is_none() { return false; }
        let Some(taken) = take_confirm(settings, &|value| value["scope"] == "publish" && value["decision"] == "confirm") else { return false };
        self.publish.confirm(taken["count"].as_u64().unwrap_or(0));
        true
    }

    fn intents_of(&mut self, settings: &Settings, origin: &str, now: u64) -> Vec<Intent> {
        if let Some((at, list)) = self.intents.get(origin) { if now.saturating_sub(*at) < INTENT_CACHE_MS { return list.clone(); } }
        let list = ledger::read_intents(&settings.store, origin, 0);
        self.intents.insert(origin.to_owned(), (now, list.clone()));
        list
    }

    /// 🚦️ Lets the own deletes pass or pauses them. First the local fault rule: a missing or emptied worktree root is an unmounted volume or a wiped directory, never an intent, so every delete is dropped and a `root-vacant` finding is raised until the files are back. Then the declared intents of this origin cover their paths; the breaker (rate, root manifest, share of a directory) judges the rest, and a paused rest is dropped from the batch while the covered paths stay.
    pub fn admit_own(&mut self, settings: &Settings, deletions: &mut Vec<String>, tracked: &dyn Fn(&str) -> u64, live: &dyn Fn() -> u64) -> Admit {
        self.lift_publish(settings);
        if deletions.is_empty() { self.vacant = None; return Admit::default(); }
        let now = wall(settings);
        let root_present = settings.worktree.is_dir();
        let (minimum, survivors) = vacant_rule();
        let counted = if root_present && deletions.len() as u64 >= minimum * (10000 - survivors) / 10000 { live() } else { 0 };
        if vacant(root_present, counted, deletions.len() as u64) {
            let since = self.vacant.as_ref().map_or(now, |known| known.0);
            self.vacant = Some((since, deletions.len() as u64, deletions.iter().take(Policy::standard().sample_limit).cloned().collect()));
            deletions.clear();
            return Admit { paused: true, audit: Audit::default() };
        }
        self.vacant = None;
        let origin = settings.origin.clone();
        let (before, intents) = (self.used.clone(), self.intents_of(settings, &origin, now));
        let covered = cover(&intents, &origin, now, deletions, &mut self.used);
        let spent = self.used.iter().find(|(id, count)| **count > before.get(*id).copied().unwrap_or(0)).map(|(id, _)| id.clone());
        let audit = Audit { process: spent.as_ref().and_then(|id| intents.iter().find(|row| &row.id == id)).and_then(|row| row.agent.clone()), intent: spent };
        if covered.uncovered.is_empty() { return Admit { paused: false, audit }; }
        let items: Vec<Item> = covered.uncovered.iter().map(|path| Item { ms: now, path: path.clone() }).collect();
        let rows = self.rows.entry("publish".to_owned()).or_default();
        if self.publish.judge(Policy::standard(), &items, Some(Share { rule: ShareRule::standard(), rows, tracked })).admit { return Admit { paused: false, audit }; }
        *deletions = covered.covered;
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
        let batch = ledger::Batch { id: id.clone(), origin: settings.origin.clone(), wall_ms, count: deletions.len() as u64, sample: deletions.iter().take(Policy::standard().sample_limit).cloned().collect(), process: audit.process.clone(), intent: audit.intent.clone() };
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
        handle.sync_all()?;
        *self.quarantined.entry(origin.to_owned()).or_default() += deletes.len() as u64;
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
            return Some((origin, events));
        }
        let taken = take_confirm(settings, &|value| value["scope"] == "origin" && value["origin"].is_string())?;
        let origin = taken["origin"].as_str()?.to_owned();
        let file = quarantine_path(settings, &origin);
        let confirm = taken["decision"] == "confirm";
        let events: Vec<Event> = if confirm { fs::read_to_string(&file).unwrap_or_default().lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).collect() } else { Vec::new() };
        self.origin_state(settings, &origin).confirm(if confirm { taken["count"].as_u64().unwrap_or(0) } else { 0 });
        let _ = fs::remove_file(&file);
        self.quarantined.remove(&origin);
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
