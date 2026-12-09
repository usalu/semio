//! 🧩️ How a machine that differs from the fleet in a field that is not a shared file mends itself: the remedy per field, the record of one judgement and the tend loop that clears private exclude rules. Twin of `🟦️.ts`; both play `🧪️tests/🧫️fixtures/🔣️.json` and the same sequences of the tend loop.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_journal::store::{replace_origin_file, store_paths};
use serde_json::{json, Value};
use std::{fs, path::Path, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("converge schema")["definitions"].clone());

/// 🧩️ The policy rows of the schema: fields, remedies, statuses, cadences.
pub fn policy() -> &'static Value { &DEFINITIONS["Policy"]["const"] }

fn limit(name: &str) -> u64 { policy()[name].as_u64().unwrap_or_else(|| panic!("converge policy {name}")) }

fn remedies() -> Vec<&'static str> { policy()["remedies"].as_array().unwrap().iter().filter_map(Value::as_str).collect() }

/// 🧴️ One message in English and in German.
pub fn texts(key: &str, values: &[(&str, String)]) -> (String, String) {
    let say = |language: &str| {
        let mut message = DEFINITIONS["Messages"]["const"]["messages"][key][language].as_str().unwrap_or_else(|| panic!("converge message {key}")).to_owned();
        for (name, value) in values { message = message.replace(&format!("{{{name}}}"), value); }
        message
    };
    (say("en"), say("de"))
}

/// 🧴️ One message in both languages joined by ` / `.
pub fn text(key: &str, values: &[(&str, String)]) -> String { let (en, de) = texts(key, values); format!("{en} / {de}") }

/// 🗺️ One row of the plan: a remedy, whether this machine applies it itself and the fields it mends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRow { pub remedy: String, pub auto: bool, pub fields: Vec<String> }

/// 🗺️ The remedy per differing field: fields with the same remedy are one row, rows in the order of the remedies of the policy, fields in the order they were given.
pub fn plan(fields: &[String], exclude_present: bool, pending_refused: bool) -> Vec<PlanRow> {
    let mut rows: Vec<PlanRow> = Vec::new();
    for field in fields {
        let found = policy()["rules"].as_array().unwrap().iter().find(|rule| {
            rule["field"] == field.as_str()
                && rule.get("exclude").is_none_or(|value| *value == if exclude_present { "present" } else { "absent" })
                && rule.get("pending").is_none_or(|value| *value == if pending_refused { "refused" } else { "none" })
        });
        let Some(rule) = found else { continue };
        let remedy = rule["remedy"].as_str().unwrap();
        match rows.iter_mut().find(|row| row.remedy == remedy) {
            Some(row) => row.fields.push(field.clone()),
            None => rows.push(PlanRow { remedy: remedy.to_owned(), auto: rule["auto"] == true, fields: vec![field.clone()] }),
        }
    }
    let order = remedies();
    rows.sort_by_key(|row| order.iter().position(|name| *name == row.remedy).unwrap_or(usize::MAX));
    rows
}

/// 🚦️ The status name of a plan: `converged` without rows, `blocked` while a row needs another change than this machine can make, `healing` when a remedy was applied in this very round, else `waiting`.
pub fn status(rows: &[PlanRow], healed: bool) -> &'static str { if rows.is_empty() { "converged" } else if rows.iter().any(|row| !row.auto) { "blocked" } else if healed { "healing" } else { "waiting" } }

/// 🔭️ What the fleet verdict says about one origin.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Judgement { pub fields: Vec<String>, pub refused: Option<(String, String)> }

/// 🔭️ The differing fields of a `diverged` row of the fleet report (none for every other verdict) and the refused code verdict of the attester.
pub fn judgement_of(report: &Value, origin: &str, pending: Option<(String, String)>) -> Judgement {
    let row = report["rows"].as_array().and_then(|rows| rows.iter().find(|item| item["originId"] == origin));
    let fields = row.filter(|row| row["verdict"] == "diverged").and_then(|row| row["differs"].as_array()).map(|list| list.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    Judgement { fields, refused: pending }
}

/// 🧹️ The private exclude rules a clear moved away and where they were kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleared { pub rules: Vec<String>, pub kept: String }

/// 🪪️ One remedy of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item { pub remedy: String, pub auto: bool, pub fields: Vec<String>, pub paths: Vec<String>, pub healed: bool, pub detail: String }

/// 🪪️ The record of one judgement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record { pub origin: String, pub at_ms: u64, pub status: &'static str, pub items: Vec<Item> }

impl Record {
    /// 🧾️ The record as the store holds it.
    pub fn to_value(&self) -> Value {
        let items: Vec<Value> = self.items.iter().map(|item| json!({"remedy": item.remedy, "auto": item.auto, "fields": item.fields, "paths": item.paths, "healed": item.healed, "detail": item.detail})).collect();
        json!({"version": 1, "origin": self.origin, "atMs": self.at_ms, "status": self.status, "items": items})
    }
    fn same(&self, other: &Record) -> bool { self.origin == other.origin && self.status == other.status && self.items == other.items }
}

fn clip(text: &str, units: usize) -> String { let mut out = String::new(); let mut used = 0; for letter in text.chars() { used += letter.len_utf16(); if used > units { break; } out.push(letter); } out }

fn listed(paths: &[String], separator: &str) -> String { format!("{}{}", paths.iter().take(3).cloned().collect::<Vec<_>>().join(separator), if paths.len() > 3 { format!(" +{}", paths.len() - 3) } else { String::new() }) }

fn detail(row: &PlanRow, paths: &[String], refused: &Option<(String, String)>) -> String {
    let variables: Vec<(&str, String)> = match row.remedy.as_str() {
        "clear-exclude" => vec![("paths", listed(paths, ", "))],
        "guards-differ" => vec![("fields", row.fields.join(", "))],
        "code-refused" => vec![("digest", clip(refused.as_ref().map_or("", |item| item.0.as_str()), 12)), ("reason", clip(refused.as_ref().map_or("", |item| item.1.as_str()), limit("maximumReasonCharacters") as usize))],
        _ => Vec::new(),
    };
    text(&format!("detail.{}", row.remedy), &variables)
}

/// 🪪️ The record of one judgement: the plan rows with the paths they name, the detail in both languages and whether the remedy was applied in this round.
pub fn record(origin: &str, at_ms: u64, judgement: &Judgement, cleared: Option<&Cleared>) -> Record {
    let rows = plan(&judgement.fields, cleared.is_some(), judgement.refused.is_some());
    let items: Vec<Item> = rows.iter().map(|row| {
        let healed = row.remedy == "clear-exclude" && cleared.is_some();
        let paths: Vec<String> = if healed { cleared.map(|found| found.rules.iter().take(limit("maximumPaths") as usize).cloned().collect()).unwrap_or_default() } else { Vec::new() };
        Item { remedy: row.remedy.clone(), auto: row.auto, fields: row.fields.clone(), detail: detail(row, &paths, &judgement.refused), paths, healed }
    }).collect();
    Record { origin: origin.to_owned(), at_ms, status: status(&rows, items.iter().any(|item| item.healed)), items }
}

/// 📣️ What the daemon says about the convergence: one event when rules were cleared, one when the machine agrees again, one when a remedy is blocked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event { pub reason: String, pub path: String, pub count: u64, pub message: String, pub en: String, pub de: String }

fn event(reason: &str, path: &str, count: u64, key: &str, values: &[(&str, String)]) -> Event { let (en, de) = texts(key, values); Event { reason: reason.to_owned(), path: path.to_owned(), count, message: format!("{en} / {de}"), en, de } }

/// 🔌️ What the tend loop needs from the machine; ports never throw into the loop.
pub trait Ports {
    /// 🪪️ The origin of this machine.
    fn origin(&self) -> String;
    /// 🕰️ The wall clock in milliseconds.
    fn now(&self) -> u64;
    /// 🧹️ Moves private exclude rules away; `None` when there are none.
    fn clear(&mut self) -> Result<Option<Cleared>, String>;
    /// 📮️ States a record.
    fn publish(&mut self, record: &Record) -> Result<(), String>;
    /// 📣️ Says one event.
    fn say(&mut self, event: Event);
}

/// 🧩️ The convergence of one replica.
pub struct Converge<P: Ports> { ports: P, last: Option<Record>, published_at: u64, tended_at: Option<u64>, judgement: Judgement, cleared: Option<Cleared> }

impl<P: Ports> Converge<P> {
    /// 🏭️ Creates the convergence over its ports.
    pub fn new(ports: P) -> Self { Self { ports, last: None, published_at: 0, tended_at: None, judgement: Judgement::default(), cleared: None } }
    /// 🪪️ The record stated last.
    pub fn last(&self) -> Option<&Record> { self.last.as_ref() }
    /// 🔌️ The ports.
    pub fn ports(&mut self) -> &mut P { &mut self.ports }

    fn publish(&mut self, next: Record) {
        let changed = !self.last.as_ref().is_some_and(|last| last.same(&next));
        let due = self.ports.now().saturating_sub(self.published_at) >= limit("heartbeatMilliseconds");
        if !changed && !due { return; }
        let before = self.last.replace(next.clone());
        self.published_at = self.ports.now();
        if self.ports.publish(&next).is_err() { self.published_at = 0; }
        if next.status == "converged" && before.as_ref().is_some_and(|earlier| earlier.status != "converged") { self.ports.say(event("converged", "", 0, "notice.converged", &[])); }
        let blocked: Vec<&Item> = next.items.iter().filter(|item| !item.auto).collect();
        if !blocked.is_empty() && !before.as_ref().is_some_and(|earlier| earlier.same(&next)) {
            let remedies = blocked.iter().map(|item| item.remedy.clone()).collect::<Vec<_>>().join(", ");
            let fields = blocked.iter().flat_map(|item| item.fields.clone()).collect::<Vec<_>>().join(", ");
            self.ports.say(event(&blocked[0].remedy, "", blocked.len() as u64, "notice.blocked", &[("remedies", remedies), ("fields", fields)]));
        }
    }

    fn clear(&mut self) {
        let Ok(Some(found)) = self.ports.clear() else { return };
        self.ports.say(event("clear-exclude", &found.kept, found.rules.len() as u64, "notice.cleared", &[("count", found.rules.len().to_string()), ("rules", listed(&found.rules, "; ")), ("kept", found.kept.clone())]));
        self.cleared = Some(found);
    }

    /// 🧹️ Runs every tend interval at most (or at once with `force`) and clears private exclude rules that appeared after the start.
    pub fn tend(&mut self, force: bool) {
        let now = self.ports.now();
        if !force && self.tended_at.is_some_and(|at| now.saturating_sub(at) < limit("tendMilliseconds")) { return; }
        self.tended_at = Some(now);
        self.clear();
        if let Some(cleared) = self.cleared.clone() {
            let mut fields = self.judgement.fields.clone();
            if !fields.iter().any(|field| field == "guards.infoExclude") { fields.insert(0, "guards.infoExclude".to_owned()); }
            let next = record(&self.ports.origin(), now, &Judgement { fields, refused: self.judgement.refused.clone() }, Some(&cleared));
            self.publish(next);
        }
    }

    /// 🔭️ Takes what the fleet verdict says about this machine and states the plan.
    pub fn judge(&mut self, judged: Judgement) -> Record {
        self.judgement = judged.clone();
        if plan(&judged.fields, true, false).iter().any(|row| row.remedy == "clear-exclude") { self.clear(); }
        let next = record(&self.ports.origin(), self.ports.now(), &judged, self.cleared.as_ref());
        if next.items.iter().all(|item| !item.healed) { self.cleared = None; }
        self.publish(next.clone());
        next
    }
}

/// 🧹️ Clears the per-machine `.git/info/exclude` of a worktree: its rules hide files from the git status of this machine only, so the fleet does not use them. The rules are kept in `.cache/f/lost/<ms>-info-exclude` first; returns the rules (comments and blank lines left out) and where they were kept, or `None` when there was nothing to clear or the file could not be replaced. Twin of `clearInfoExcludeV1`.
/// @see ../../🌿️git/🟦️.ts
pub fn clear_info_exclude(worktree: &Path) -> Option<Cleared> {
    let exclude = worktree.join(".git").join("info").join("exclude");
    let text = fs::read_to_string(&exclude).unwrap_or_default();
    let rules: Vec<String> = text.split('\n').map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_owned).collect();
    if rules.is_empty() { return None; }
    let milliseconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let kept = worktree.join(".cache").join("f").join("lost").join(format!("{milliseconds:013}-info-exclude"));
    let temporary = exclude.with_extension(format!("{}.tmp", std::process::id()));
    let done = kept.parent().is_some_and(|directory| fs::create_dir_all(directory).is_ok()) && fs::write(&kept, &text).is_ok()
        && fs::write(&temporary, "# semio fleet: rules of this file hide files from the git status of this machine only, so they are not used; the previous rules are under .cache/f/lost\n").is_ok() && fs::rename(&temporary, &exclude).is_ok();
    if !done { let _ = fs::remove_file(&temporary); return None; }
    Some(Cleared { rules, kept: kept.to_string_lossy().into_owned() })
}

/// 📮️ States the record in `.cache/f/converge.json` of the worktree first and in the store after; never fails the loop.
pub fn write(store: &Path, worktree: &Path, record: &Record) -> Result<(), semio_framework_replica_journal::Error> {
    let body = record.to_value().to_string();
    let local = worktree.join(".cache").join("f").join(policy()["localName"].as_str().unwrap());
    let temporary = local.with_extension(format!("json.{}.tmp", std::process::id()));
    let staged = local.parent().is_some_and(|directory| fs::create_dir_all(directory).is_ok()) && fs::write(&temporary, &body).is_ok() && fs::rename(&temporary, &local).is_ok();
    if !staged { let _ = fs::remove_file(&temporary); }
    replace_origin_file(store, &record.origin, policy()["recordName"].as_str().unwrap(), &body)
}

/// 👀️ Reads the record of an origin; `None` when missing, torn or not of the closed shape.
pub fn read(store: &Path, origin: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(&fs::read_to_string(store_paths(store).origins.join(origin).join(policy()["recordName"].as_str()?)).ok()?).ok()?;
    let names: Vec<&str> = policy()["statuses"].as_array()?.iter().filter_map(Value::as_str).collect();
    let order = remedies();
    let valid = value["version"] == 1 && value["origin"].is_string() && value["atMs"].as_u64().is_some_and(|at| at <= 9_007_199_254_740_991) && value["status"].as_str().is_some_and(|name| names.contains(&name))
        && value["items"].as_array().is_some_and(|items| items.iter().all(|item| item["remedy"].as_str().is_some_and(|name| order.contains(&name)) && item["fields"].is_array() && item["paths"].is_array()));
    valid.then_some(value)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
