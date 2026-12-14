//! 🧯️ The mass-delete circuit breaker of the shared worktree replica in Rust, the twin of `./🟦️.ts`: more than `maximumDeletes` deletes of one origin within the window, or the delete of a root manifest, latches the breaker until the operator confirms. Every number comes from `./🧬️schema/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap}, sync::LazyLock};

#[path = "🗑️ledger/🦀️.rs"]
pub mod ledger;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const TEXTS: &str = include_str!("📖️texts/🔣️.json");

static POLICY: LazyLock<Policy> = LazyLock::new(|| Policy::from_value(&serde_json::from_str::<Value>(SCHEMA).expect("breaker schema")["definitions"]["Policy"]["const"]));
static SHARE: LazyLock<ShareRule> = LazyLock::new(|| ShareRule::from_value(&serde_json::from_str::<Value>(SCHEMA).expect("breaker schema")["definitions"]["Share"]["const"]));
static VACANT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("breaker schema")["definitions"]["Vacant"]["const"].clone());
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(TEXTS).expect("breaker texts")["messages"].clone());

/// 🌐️ The language of a message; there is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { En, De }

/// 📐️ The numbers of the breaker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy { pub window_milliseconds: u64, pub maximum_deletes: u64, pub sample_limit: usize, pub quarantine_maximum_events: u64, pub root_manifests: Vec<String> }

impl Policy {
    /// 📖️ The policy of a JSON object shaped like the schema constant.
    pub fn from_value(value: &Value) -> Policy {
        let number = |key: &str| value[key].as_u64().unwrap_or_else(|| panic!("breaker policy {key}"));
        Policy { window_milliseconds: number("windowMilliseconds"), maximum_deletes: number("maximumDeletes"), sample_limit: number("sampleLimit") as usize, quarantine_maximum_events: number("quarantineMaximumEvents"), root_manifests: value["rootManifests"].as_array().expect("root manifests").iter().map(|name| name.as_str().expect("root manifest").to_owned()).collect() }
    }

    /// 📜️ The policy the schema declares.
    pub fn standard() -> &'static Policy { &POLICY }
}

/// 🌳️ The subtree rule of the schema: the share of one directory, the number of deletes below which it never fires and how many segments deep directories are judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShareRule { pub basis_points: u64, pub minimum_deletes: u64, pub depth: usize }

impl ShareRule {
    /// 📖️ The rule of a JSON object shaped like the schema constant.
    pub fn from_value(value: &Value) -> ShareRule {
        let number = |key: &str| value[key].as_u64().unwrap_or_else(|| panic!("share rule {key}"));
        ShareRule { basis_points: number("basisPoints"), minimum_deletes: number("minimumDeletes"), depth: number("depth") as usize }
    }

    /// 📜️ The rule the schema declares.
    pub fn standard() -> ShareRule { *SHARE }
}

/// 🪟️ One delete group the share rule remembers: when, below which directory, how many.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareRow { pub ms: u64, pub prefix: String, pub count: u64 }

/// 🌳️ What the share rule needs: its rule, the rows of the window (owned by the caller, updated in place) and the live tracked files below a directory.
pub struct Share<'a> { pub rule: ShareRule, pub rows: &'a mut Vec<ShareRow>, pub tracked: &'a dyn Fn(&str) -> u64 }

/// 🌳️ The directories a deleted path lies in, from the top down to `depth` segments (the path itself is no directory).
pub fn ancestors(path: &str, depth: usize) -> Vec<String> {
    let parts: Vec<&str> = path.split('/').collect();
    (1..parts.len()).take_while(|length| *length <= depth).map(|length| parts[..length].join("/")).collect()
}

/// 🕳️ Whether a publish is the wipe of an unmounted volume or an emptied directory and no intent: the worktree root is missing or not a directory, or the publish deletes all but at most `survivorBasisPoints` of `minimumTracked` or more tracked files, or every one of `minimumEmptyTracked` or more tracked files while the root holds nothing but the daemon's own entries.
pub fn vacant(root_present: bool, root_empty: bool, tracked: u64, deleting: u64) -> bool {
    if deleting == 0 { return false; }
    if !root_present { return true; }
    if root_empty && tracked >= empty_minimum() && deleting >= tracked { return true; }
    tracked >= VACANT["minimumTracked"].as_u64().expect("minimumTracked") && tracked.saturating_sub(deleting) * 10000 <= VACANT["survivorBasisPoints"].as_u64().expect("survivorBasisPoints") * tracked
}

/// 🕳️ The tracked files from which an emptied worktree root counts as a wipe.
pub fn empty_minimum() -> u64 { VACANT["minimumEmptyTracked"].as_u64().expect("minimumEmptyTracked") }

/// 🕳️ The entries a worktree root may hold and still count as empty: the daemon's own directories.
pub fn daemon_entries() -> Vec<String> { VACANT["daemonEntries"].as_array().expect("daemonEntries").iter().filter_map(|name| name.as_str().map(str::to_owned)).collect() }

/// 🗑️ The files a vacant check needs to know of the rule: the tracked count from which a wipe counts and the share that may survive.
pub fn vacant_rule() -> (u64, u64) { (VACANT["minimumTracked"].as_u64().expect("minimumTracked"), VACANT["survivorBasisPoints"].as_u64().expect("survivorBasisPoints")) }

/// 🏷️ A declared large delete: the origin may delete up to `maximum` paths at or below `prefix` until `until_ms`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intent { pub id: String, pub origin: String, pub prefix: String, pub maximum: u64, pub wall_ms: u64, pub until_ms: u64, pub reason: String, pub agent: Option<String>, pub revert: bool }

/// 🏷️ The paths an intent covers and the ones it does not, with the budget left per intent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cover { pub covered: Vec<String>, pub uncovered: Vec<String>, pub remaining: BTreeMap<String, u64> }

/// 🏷️ Splits `paths` of `origin` into the ones the intents in force at `now_ms` cover and the rest: the first intent of the origin that is not expired, still has budget and whose prefix is the path or a directory above it covers a path; so a root manifest is covered only by an intent whose prefix is exactly its path. `used` holds the budget spent so far per intent.
pub fn cover(intents: &[Intent], origin: &str, now_ms: u64, paths: &[String], used: &mut HashMap<String, u64>) -> Cover { cover_kind(false, intents, origin, now_ms, paths, used) }

/// ↩️ Splits `paths` of `origin` into the ones a revert intent in force at `now_ms` covers and the rest: the rule of `cover` over the intents of kind `revert`; twin of `coverRevertsV1`.
pub fn cover_reverts(intents: &[Intent], origin: &str, now_ms: u64, paths: &[String], used: &mut HashMap<String, u64>) -> Cover { cover_kind(true, intents, origin, now_ms, paths, used) }

fn cover_kind(revert: bool, intents: &[Intent], origin: &str, now_ms: u64, paths: &[String], used: &mut HashMap<String, u64>) -> Cover {
    let live: Vec<&Intent> = intents.iter().filter(|intent| intent.origin == origin && intent.until_ms > now_ms && intent.revert == revert).collect();
    let (mut covered, mut uncovered) = (vec![], vec![]);
    for path in paths {
        let found = live.iter().find(|intent| used.get(&intent.id).copied().unwrap_or(0) < intent.maximum && (*path == intent.prefix || path.starts_with(&format!("{}/", intent.prefix))));
        match found {
            Some(intent) => { *used.entry(intent.id.clone()).or_default() += 1; covered.push(path.clone()); }
            None => uncovered.push(path.clone()),
        }
    }
    Cover { covered, uncovered, remaining: live.iter().map(|intent| (intent.id.clone(), intent.maximum - used.get(&intent.id).copied().unwrap_or(0))).collect() }
}

/// 🧯️ One delete the breaker judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item { pub ms: u64, pub path: String }

/// 🛑️ Why the breaker tripped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { Rate, Root, Share, Vacant }

impl Reason {
    fn name(self) -> &'static str { match self { Reason::Rate => "rate", Reason::Root => "root", Reason::Share => "share", Reason::Vacant => "vacant" } }
}

/// 🔒️ The latch of a tripped breaker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Latch { pub reason: Reason, pub since_ms: u64, pub count: u64, pub roots: Vec<String>, pub sample: Vec<String> }

/// 🧮️ The state of one breaker: the stamps of the admitted deletes inside the window, the latch and the confirmed allowance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State { pub stamps: Vec<u64>, pub latched: Option<Latch>, pub allowance: u64 }

/// ⚖️ The verdict of one judgement; `reason` is `None` when the batch was admitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict { pub admit: bool, pub reason: Option<Reason>, pub count: u64, pub roots: Vec<String>, pub sample: Vec<String> }

impl Verdict {
    fn admitted(count: u64) -> Verdict { Verdict { admit: true, reason: None, count, roots: vec![], sample: vec![] } }

    /// 📤️ The JSON object of the verdict.
    pub fn to_value(&self) -> Value { json!({"admit": self.admit, "reason": self.reason.map_or("none", Reason::name), "count": self.count, "roots": self.roots, "sample": self.sample}) }
}

impl State {
    /// 📤️ The JSON object of the state.
    pub fn to_value(&self) -> Value {
        let latched = self.latched.as_ref().map_or(Value::Null, |latch| json!({"reason": latch.reason.name(), "sinceMs": latch.since_ms, "count": latch.count, "roots": latch.roots, "sample": latch.sample}));
        json!({"stamps": self.stamps, "latched": latched, "allowance": self.allowance})
    }

    /// ⚖️ Judges one batch of deletes of one origin: a confirmed allowance admits it, a latched breaker refuses it, otherwise a root manifest among the paths, more than `maximum_deletes` deletes inside the window or, with `share`, more than its share of one directory trips the breaker.
    pub fn judge(&mut self, policy: &Policy, items: &[Item], mut share: Option<Share<'_>>) -> Verdict {
        if items.is_empty() { return Verdict::admitted(0); }
        let mut roots: Vec<String> = vec![];
        for item in items { if policy.root_manifests.contains(&item.path) && !roots.contains(&item.path) { roots.push(item.path.clone()); } }
        let last = items.iter().map(|item| item.ms).max().unwrap_or(0);
        let mut sample = roots.clone();
        sample.extend(items.iter().map(|item| item.path.clone()).filter(|path| !roots.contains(path)));
        sample.truncate(policy.sample_limit);
        let count = items.len() as u64;
        if self.allowance > 0 { self.allowance = self.allowance.saturating_sub(count); return Verdict::admitted(count); }
        if let Some(latch) = &mut self.latched {
            latch.count = latch.count.max(count);
            for root in roots { if !latch.roots.contains(&root) { latch.roots.push(root); } }
            return Verdict { admit: false, reason: Some(latch.reason), count: latch.count, roots: latch.roots.clone(), sample: latch.sample.clone() };
        }
        self.stamps.retain(|stamp| stamp + policy.window_milliseconds > last);
        let mut reason = if !roots.is_empty() { Some(Reason::Root) } else if self.stamps.len() as u64 + count > policy.maximum_deletes { Some(Reason::Rate) } else { None };
        let mut flagged = roots;
        let measured = share.as_mut().map(|share| over_share(share, policy.window_milliseconds, items, last));
        if reason.is_none() { if let Some((prefixes, _)) = measured.as_ref().filter(|(prefixes, _)| !prefixes.is_empty()) { reason = Some(Reason::Share); flagged = prefixes.clone(); } }
        let Some(reason) = reason else {
            self.stamps.extend(items.iter().map(|item| item.ms));
            self.stamps.sort_unstable();
            if let (Some(share), Some((_, counts))) = (share, measured) { for (prefix, count) in counts { share.rows.push(ShareRow { ms: last, prefix, count }); } }
            return Verdict::admitted(count);
        };
        self.latched = Some(Latch { reason, since_ms: last, count, roots: flagged.clone(), sample: sample.clone() });
        Verdict { admit: false, reason: Some(reason), count, roots: flagged, sample }
    }

    /// ✅️ The operator confirmed `count` deletes: the latch is lifted and the next `count` deletes pass.
    pub fn confirm(&mut self, count: u64) { self.latched = None; self.allowance = count; self.stamps.clear(); }
}

fn over_share(share: &mut Share<'_>, window_milliseconds: u64, items: &[Item], last: u64) -> (Vec<String>, BTreeMap<String, u64>) {
    share.rows.retain(|row| row.ms + window_milliseconds > last);
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for item in items { for directory in ancestors(&item.path, share.rule.depth) { *counts.entry(directory).or_default() += 1; } }
    let mut before: HashMap<&str, u64> = HashMap::new();
    for row in share.rows.iter() { *before.entry(row.prefix.as_str()).or_default() += row.count; }
    let mut prefixes: Vec<String> = counts.iter().filter(|(prefix, count)| {
        let earlier = before.get(prefix.as_str()).copied().unwrap_or(0);
        let total = **count + earlier;
        total >= share.rule.minimum_deletes && total * 10000 > share.rule.basis_points * ((share.tracked)(prefix) + earlier)
    }).map(|(prefix, _)| prefix.clone()).collect();
    prefixes.sort_by(|left, right| left.split('/').count().cmp(&right.split('/').count()).then_with(|| left.cmp(right)));
    (prefixes, counts)
}

/// 🧪️ Expands the groups of a fixture (`count` generated paths `f/<index>`, or one `path`, at `ms`) into items.
pub fn expand(groups: &[Value]) -> Vec<Item> {
    groups.iter().flat_map(|group| {
        let ms = group["ms"].as_u64().expect("group ms");
        match group["path"].as_str() {
            Some(path) => vec![Item { ms, path: path.to_owned() }],
            None => (0..group["count"].as_u64().unwrap_or(0)).map(|index| Item { ms, path: format!("f/{index}") }).collect(),
        }
    }).collect()
}

/// 💬️ Renders one catalogue message in one language.
pub fn text(language: Language, key: &str, variables: &HashMap<&str, String>) -> String {
    let message = MESSAGES[key][match language { Language::En => "en", Language::De => "de" }].as_str().unwrap_or_else(|| panic!("declared delete breaker message required: {key}"));
    let mut out = String::new();
    let mut rest = message;
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}').map(|offset| open + offset).unwrap_or_else(|| panic!("unclosed variable in {key}"));
        out.push_str(&rest[..open]);
        out.push_str(variables.get(&rest[open + 1..close]).unwrap_or_else(|| panic!("delete breaker message variable missing: {}", &rest[open + 1..close])));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// 🩺️ The bilingual finding of a latched breaker for the health record; `kind` is `publish-paused` or `apply-quarantined`.
pub fn finding(kind: &str, origin: &str, latch: &Latch, count: u64, policy: &Policy) -> Value {
    let variables = HashMap::from([("count", count.to_string()), ("origin", origin.to_owned()), ("limit", policy.maximum_deletes.to_string()), ("seconds", ((policy.window_milliseconds + 500) / 1000).to_string()), ("percent", (ShareRule::standard().basis_points as f64 / 100.0).to_string()), ("roots", latch.roots.iter().take(policy.sample_limit).cloned().collect::<Vec<_>>().join(", ")), ("paths", latch.sample.join(", "))]);
    let key = format!("finding.{kind}.{}", latch.reason.name());
    json!({"version": 1, "kind": kind, "origin": origin, "reason": latch.reason.name(), "count": count, "sinceMs": latch.since_ms, "sample": latch.sample, "en": text(Language::En, &key, &variables), "de": text(Language::De, &key, &variables)})
}

/// 🔬️ The latch of its JSON object.
pub fn latch_from_value(value: &Value) -> Latch {
    let list = |key: &str| value[key].as_array().expect("list").iter().map(|item| item.as_str().expect("path").to_owned()).collect();
    Latch { reason: match value["reason"].as_str() { Some("root") => Reason::Root, Some("share") => Reason::Share, Some("vacant") => Reason::Vacant, _ => Reason::Rate }, since_ms: value["sinceMs"].as_u64().expect("sinceMs"), count: value["count"].as_u64().expect("count"), roots: list("roots"), sample: list("sample") }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
