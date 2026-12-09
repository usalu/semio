//! 👁️ The one watch and replication policy of the repository in Rust: the path classifier, the backlog and tool-output findings and the churn gate, twin of `🟦️.ts` and checked by the same language-agnostic fixture and the Python oracle.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_boundary::normalize::nfc;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

/// 📜️ The declared policy value of the schema, read once.
pub fn policy() -> &'static Value {
    static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("watch policy schema")["definitions"]["Policy"]["const"].clone());
    &POLICY
}

fn plain(text: &str) -> String { nfc(text).replace('\u{fe0f}', "") }

fn strings(value: &Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(|item| item.as_str().map(plain)).collect() }

/// 🧮️ A compiled policy: the first class that matches a path decides, a path no class names is `source`.
pub struct Classifier { root: Vec<String>, scripts: String, proof: String, classes: Vec<(String, Option<String>, Vec<String>, HashSet<String>)> }

impl Classifier {
    /// 🧮️ Compiles `policy` (the `Policy` value).
    pub fn new(policy: &Value) -> Self {
        let classes = policy["classes"].as_array().into_iter().flatten().map(|item| (item["id"].as_str().unwrap_or_default().to_owned(), item["ticket"].as_str().map(str::to_owned), strings(&item["rooted"]), strings(&item["names"]).into_iter().collect())).collect();
        Self { root: plain(policy["ticketRoot"].as_str().unwrap_or_default()).split('/').map(str::to_owned).collect(), scripts: plain(policy["ticketScripts"].as_str().unwrap_or_default()), proof: policy["ticketProofPrefix"].as_str().unwrap_or_default().to_owned(), classes }
    }

    fn scope(&self, parts: &[&str]) -> Option<&'static str> {
        if parts.len() <= self.root.len() || self.root.iter().zip(parts).any(|(left, right)| left != right) { return None; }
        let rest = &parts[self.root.len()..];
        let Some(at) = rest.iter().position(|part| *part == self.scripts) else { return Some("input") };
        if rest.len() > at + 3 && rest[at + 2].starts_with(&self.proof) { Some("proof") } else { Some("script") }
    }

    /// 🏷️ The class id of a worktree-relative path.
    pub fn classify(&self, path: &str) -> String {
        let text = plain(path);
        let parts: Vec<&str> = text.split('/').collect();
        let ticket = self.scope(&parts);
        for (id, scope, rooted, names) in &self.classes {
            if let Some(scope) = scope { if Some(scope.as_str()) == ticket { return id.clone(); } continue; }
            if rooted.iter().any(|prefix| text == *prefix || text.starts_with(&format!("{prefix}/"))) || parts.iter().any(|part| names.contains(*part)) { return id.clone(); }
        }
        "source".to_owned()
    }
}

/// 🏷️ The class id of a path under the declared policy.
pub fn classify_path(path: &str) -> String {
    static CLASSIFIER: LazyLock<Classifier> = LazyLock::new(|| Classifier::new(policy()));
    CLASSIFIER.classify(path)
}

/// 🩺️ True when a path never makes a tree count as diverged.
pub fn divergence_excluded(path: &str) -> bool {
    let id = classify_path(path);
    policy()["classes"].as_array().into_iter().flatten().find(|item| item["id"].as_str() == Some(&id)).is_some_and(|item| item["divergence"] == "excluded")
}

/// 🧭️ The names and rooted paths one consumer (`nx`, `vite`, `replica`) must never watch.
pub fn consumer_list(consumer: &str) -> (Vec<String>, Vec<String>) {
    let used = policy()["classes"].as_array().into_iter().flatten().filter(|item| item["unwatched"].as_array().into_iter().flatten().any(|name| name == consumer));
    let (mut names, mut roots) = (vec![], vec![]);
    for item in used {
        names.extend(item["names"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_owned)));
        roots.extend(item["rooted"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_owned)));
    }
    (names, roots)
}

/// 🪆️ The names one consumer drops below any folder, not only as top-level trees: the names of the classes that list it in `nested`.
pub fn nested_names(consumer: &str) -> Vec<String> {
    let used = policy()["classes"].as_array().into_iter().flatten().filter(|item| item["nested"].as_array().into_iter().flatten().any(|name| name == consumer));
    used.flat_map(|item| item["names"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_owned))).collect()
}

/// 📊️ One origin further behind than the bound.
#[derive(Debug, PartialEq, Eq)]
pub struct Over { pub origin: String, pub events: u64, pub bound: u64 }

/// 📊️ One path class that fills the journal tail.
#[derive(Debug, PartialEq, Eq)]
pub struct Top { pub source: String, pub events: u64, pub share: u64 }

/// 🌊️ Reports every origin over the declared bound, worst first, with the busiest classes of the tail.
pub fn backlog_report(behind: &[(String, u64)], tail: &[String]) -> (Vec<Over>, Vec<Top>) {
    let backlog = &policy()["backlog"];
    let bound = backlog["maximumBehindEvents"].as_u64().unwrap_or(0);
    let mut counts: HashMap<String, u64> = HashMap::new();
    for path in tail { *counts.entry(classify_path(path)).or_default() += 1; }
    let mut over: Vec<Over> = behind.iter().filter(|(_, events)| *events > bound).map(|(origin, events)| Over { origin: origin.clone(), events: *events, bound }).collect();
    over.sort_by(|left, right| right.events.cmp(&left.events).then_with(|| left.origin.cmp(&right.origin)));
    let mut top: Vec<(String, u64)> = counts.into_iter().collect();
    top.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let limit = backlog["topSources"].as_u64().unwrap_or(0) as usize;
    let top = top.into_iter().take(limit).map(|(source, events)| Top { share: ((100.0 * events as f64 / tail.len() as f64) + 0.5).floor() as u64, source, events }).collect();
    (over, top)
}

/// 🧾️ One path with its journal activity.
#[derive(Clone, Debug)]
pub struct Activity { pub path: String, pub bytes: u64, pub rewrites: u64 }

/// 🧾️ The ticket files that look like tool output outside the generated folder, largest traffic first.
pub fn tool_output_findings(activity: &[Activity]) -> Vec<Activity> {
    let tool = &policy()["toolOutput"];
    let known: HashSet<&str> = tool["extensions"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let (minimum_bytes, minimum_rewrites, listed) = (tool["minimumBytes"].as_u64().unwrap_or(0), tool["minimumRewrites"].as_u64().unwrap_or(0), tool["listed"].as_u64().unwrap_or(0) as usize);
    let mut found: Vec<Activity> = activity.iter().filter(|row| {
        let name = &row.path[row.path.rfind('/').map_or(0, |at| at + 1)..];
        let Some(dot) = name.rfind('.').filter(|dot| *dot > 0) else { return false };
        known.contains(name[dot + 1..].to_lowercase().as_str()) && classify_path(&row.path) == "ticket-input" && (row.bytes >= minimum_bytes || row.rewrites >= minimum_rewrites)
    }).cloned().collect();
    found.sort_by(|left, right| (right.bytes * right.rewrites).cmp(&(left.bytes * left.rewrites)).then_with(|| left.path.cmp(&right.path)));
    found.truncate(listed);
    found
}

/// 🌀️ The answer of the churn gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admit { Publish, Hold }

struct Row { since: u64, count: u64, last: u64, stamp: String, holds: u32, ship_since: u64, ship_bytes: u64, held_since: Option<u64>, until: Option<u64> }

/// 🌀️ Coalesces rewrites of one path whatever the path is (the exempt classes keep their order); the table keeps at most `retainedPaths` paths and never evicts a held one.
pub struct ChurnGate { now: Box<dyn Fn() -> u64>, rows: HashMap<String, Row>, coalesce: Value, exempt: HashSet<String>, classify: Box<dyn Fn(&str) -> String> }

impl ChurnGate {
    /// 🌀️ A gate on the declared policy with the injected clock.
    pub fn new(now: impl Fn() -> u64 + 'static) -> Self { Self::with(now, policy()["coalesce"].clone()) }

    /// 🌀️ A gate on explicit `coalesce` values.
    pub fn with(now: impl Fn() -> u64 + 'static, coalesce: Value) -> Self {
        let exempt = coalesce["exemptClasses"].as_array().into_iter().flatten().filter_map(|id| id.as_str().map(str::to_owned)).collect();
        Self { now: Box::new(now), rows: HashMap::new(), coalesce, exempt, classify: Box::new(classify_path) }
    }

    fn number(&self, key: &str) -> u64 { self.coalesce[key].as_u64().unwrap_or(0) }

    fn trim(&mut self) {
        if (self.rows.len() as u64) < self.number("retainedPaths") { return; }
        let limit = self.number("retainedPaths");
        let victims: Vec<String> = self.rows.iter().filter(|(_, row)| row.held_since.is_none() && row.until.is_none()).map(|(path, _)| path.clone()).collect();
        for path in victims { if (self.rows.len() as u64) < limit { return; } self.rows.remove(&path); }
    }

    /// 🌀️ Whether a publish of `path` in the state `stamp` (size `bytes`) goes out now or waits.
    pub fn admit(&mut self, path: &str, stamp: &str, bytes: u64) -> Admit {
        if self.exempt.contains(&(self.classify)(path)) { return Admit::Publish; }
        let time = (self.now)();
        let (window, free_changes, window_budget, minimum_free) = (self.number("windowMilliseconds"), self.number("freeChanges"), self.number("windowByteBudget"), self.number("minimumFreeChanges"));
        let (byte_window, byte_budget, quiet_ms, first_hold, max_hold) = (self.number("byteWindowMilliseconds"), self.number("byteWindowBudget"), self.number("quietMilliseconds"), self.number("firstHoldMilliseconds"), self.number("maximumHoldMilliseconds"));
        if !self.rows.contains_key(path) {
            self.trim();
            self.rows.insert(path.to_owned(), Row { since: time, count: 1, last: time, stamp: stamp.to_owned(), holds: 0, ship_since: time, ship_bytes: bytes, held_since: None, until: None });
            return Admit::Publish;
        }
        let free = minimum_free.max(free_changes.min(window_budget / bytes.max(1)));
        let row = self.rows.get_mut(path).expect("row");
        let idle = time.saturating_sub(row.last);
        let changed = row.stamp != stamp;
        if changed { row.stamp = stamp.to_owned(); row.last = time; }
        let ship = |row: &mut Row| -> Admit {
            if time.saturating_sub(row.ship_since) >= byte_window { row.ship_since = time; row.ship_bytes = 0; }
            if row.ship_bytes > 0 && row.ship_bytes + bytes > byte_budget { row.until = Some(row.ship_since + byte_window); return Admit::Hold; }
            row.ship_bytes += bytes;
            Admit::Publish
        };
        if let Some(until) = row.until {
            if time < until { return Admit::Hold; }
            row.since = time; row.count = 1; row.until = None; row.held_since = None; row.ship_since = time; row.ship_bytes = 0;
            return ship(row);
        }
        if let Some(held) = row.held_since {
            let duration = max_hold.min(first_hold.saturating_mul(1u64 << (row.holds.saturating_sub(1)).min(40)));
            let quiet = !changed && idle >= quiet_ms;
            if !quiet && time.saturating_sub(held) < duration { return Admit::Hold; }
            if quiet { row.holds = 0; }
            row.since = time; row.count = if quiet { 1 } else { free }; row.held_since = None;
            return ship(row);
        }
        if time.saturating_sub(row.since) >= window {
            let churning = row.holds > 0 && idle < window;
            row.since = time; row.count = if churning { free } else { 0 };
            if idle >= window { row.holds = 0; }
        }
        if !changed { return Admit::Publish; }
        row.count += 1;
        if row.count <= free { return ship(row); }
        row.held_since = Some(time); row.holds += 1;
        Admit::Hold
    }
}

#[path = "🌳️roots/🦀️.rs"]
pub mod roots;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
