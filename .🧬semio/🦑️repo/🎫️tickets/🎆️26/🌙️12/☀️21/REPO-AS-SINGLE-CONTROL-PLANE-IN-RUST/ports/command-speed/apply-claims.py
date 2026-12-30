"""📮️ Unconfirmed claims while the claim store does not answer: exact hunks and new files, nothing written when one no longer fits. Apply after apply.py and apply-local.py. Usage: python3 apply-claims.py [--check]"""
import os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
CLI = MODULES + "⌨️cli/"
CLAIMS = "🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/"
FEATURE = MODULES + "📚️library/🏗️build/🏷️claims/"
COMMAND = FEATURE + "⌨️command/🦀️.rs"
SCRIPT = FEATURE + "⌨️command/🟦️.ts"
HUNKS = []
FILES = {}


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


LIBRARY = CLAIMS + "🦀️.rs"
hunk(LIBRARY, "pub use model::{Query, Status};\n", """pub use model::{Query, Status};

#[path = "📮️deferred/🦀️.rs"]
pub mod deferred;
""")
hunk(LIBRARY, """    let nonce = RandomState::new().hash_one((at, std::process::id(), agent, path));
    let id = format!("{:08x}", nonce as u32);
    let mut row = json!({"version":1,"id":id,"kind":kind,"agent":agent,"path":path,"atMs":at});
    if let Some(ticket) = ticket { row["ticket"] = json!(ticket); }
    if let Some(note) = note { row["note"] = json!(note); }
    let file""", """    let mut row = json!({"version":1,"kind":kind,"agent":agent,"path":path,"atMs":at});
    if let Some(ticket) = ticket { row["ticket"] = json!(ticket); }
    if let Some(note) = note { row["note"] = json!(note); }
    publish(directory, row)
}

/// 🖋️ Writes one event row of an agent as its own file under a new id, whole or not at all.
fn publish(directory: &Path, mut row: Value) -> io::Result<()> {
    let at = row["atMs"].as_u64().unwrap_or(0);
    let agent = row["agent"].as_str().unwrap_or_default().to_owned();
    let nonce = RandomState::new().hash_one((at, std::process::id(), &agent, row["path"].as_str()));
    let id = format!("{:08x}", nonce as u32);
    row["id"] = json!(id);
    let file""")
hunk(LIBRARY, "fn overlaps(left: &str, right: &str) -> bool {", """/// 🔀️ Whether two claim paths touch the same files.
pub fn overlaps(left: &str, right: &str) -> bool {""")

FILES[CLAIMS + "📮️deferred/🦀️.rs"] = r'''//! 📮️ Claims made while the claim store does not answer: events of one journal on this machine (`deferred`, then
//! `confirmed`, `refused` or `withdrawn`), and their confirmation once the store answers. A confirmation is an ordinary
//! `claimed` event written then, so an earlier confirmed claim of another agent wins and the fold of every machine
//! lists the loser among its conflicts. See `../🧬️schema/🔣️.json` (`Deferred`).

use super::{append, fold as folded, is_journal_file, limit, policy, publish, verdict, Directories, Query};
use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 🧷️ One claim that waits for the store, or that the store refused, then naming the holder and the held path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub agent: String,
    pub path: String,
    pub since: u64,
    pub at: u64,
    pub ticket: Option<String>,
    pub note: Option<String>,
    pub refused: Option<(String, String)>,
}

/// 🗂️ What one confirmation round did: the claims it found held by another agent, and whether any still wait.
#[derive(Debug, Default)]
pub struct Settled {
    pub refused: Vec<Claim>,
    pub waiting: bool,
}

/// 📁️ The journal of this checkout.
pub fn journal(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let parts: Vec<_> = policy()["unconfirmedDirectory"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    machine_state::path(root, parts, env)
}

/// ✍️ Appends one event of `kind` about `claim` to the journal.
pub fn record(directory: &Path, kind: &str, claim: &Claim, at: u64) -> io::Result<()> {
    let mut row = json!({"version":1,"kind":kind,"agent":claim.agent,"path":claim.path,"atMs":at});
    if let Some(ticket) = &claim.ticket { row["ticket"] = json!(ticket); }
    if let Some(note) = &claim.note { row["note"] = json!(note); }
    if let Some((holder, held)) = &claim.refused {
        row["heldBy"] = json!(holder);
        row["heldPath"] = json!(held);
    }
    publish(directory, row)
}

/// 🧮️ Folds the journal events in time order into the claims that wait or were refused and have not outlived a claim.
pub fn fold(events: &[Value], now: u64) -> Vec<Claim> {
    let mut ordered: Vec<_> = events.iter().filter_map(|event| Some((event["atMs"].as_u64()?, event["id"].as_str()?, event))).collect();
    ordered.sort_by_key(|(at, id, _)| (*at, *id));
    let mut claims: Vec<Claim> = Vec::new();
    for (at, _, event) in ordered {
        let text = |key: &str| event[key].as_str().map(str::to_owned);
        let (Some(kind), Some(agent), Some(path)) = (text("kind"), text("agent"), text("path")) else { continue; };
        let found = claims.iter().position(|claim| claim.agent == agent && claim.path == path);
        match (kind.as_str(), found) {
            ("deferred", found) => {
                let since = found.map(|index| claims.remove(index)).filter(|claim| claim.refused.is_none()).map_or(at, |claim| claim.since);
                claims.push(Claim { agent, path, since, at, ticket: text("ticket"), note: text("note"), refused: None });
            }
            ("confirmed" | "withdrawn", Some(index)) => { claims.remove(index); }
            ("refused", Some(index)) => {
                claims[index].at = at;
                claims[index].refused = text("heldBy").zip(text("heldPath"));
            }
            _ => {}
        }
    }
    claims.retain(|claim| now.saturating_sub(claim.at) < limit("timeToLiveMilliseconds"));
    claims.sort_by(|left, right| (&left.path, &left.agent).cmp(&(&right.path, &right.agent)));
    claims
}

/// 📖️ The claims of the journal at `directory`.
pub fn read(directory: &Path, now: u64) -> Vec<Claim> {
    let maximum = limit("maximumEventBytes");
    let events: Vec<Value> = fs::read_dir(directory).into_iter().flatten().filter_map(Result::ok).map(|entry| entry.path())
        .filter(|path| is_journal_file(path) && fs::metadata(path).is_ok_and(|facts| facts.len() <= maximum))
        .filter_map(|path| serde_json::from_slice(&fs::read(path).ok()?).ok()).collect();
    fold(&events, now)
}

fn open(directory: &Path, now: u64) -> Vec<Claim> {
    read(directory, now).into_iter().filter(|claim| claim.refused.is_none()).collect()
}

/// 🤝️ Confirms the waiting claims of `root` if the store answers; nothing is decided while it does not.
pub fn settle(root: &Path, env: &dyn Fn(&str) -> Option<String>, now: u64) -> Settled {
    let journal = journal(root, env);
    let waiting = open(&journal, now);
    let mut settled = Settled { refused: Vec::new(), waiting: !waiting.is_empty() };
    if waiting.is_empty() { return settled; }
    let directories = Directories::resolve(root, env);
    if directories.skipped.is_some() { return settled; }
    let query = Query { now, cancelled: &|| false, progress: &|_, _| {} };
    let answered = || directories.observe(&query).ok().filter(|(_, status)| status.fresh()).map(|(events, _)| events);
    if answered().is_none() { return settled; }
    if waiting.iter().any(|claim| append(&directories.write, "claimed", &claim.agent, &claim.path, now, claim.ticket.as_deref(), claim.note.as_deref()).is_err()) { return settled; }
    let Some(events) = answered() else { return settled; };
    let state = folded(&events, now);
    let current = open(&journal, now);
    for mut claim in waiting {
        if !current.iter().any(|entry| entry.agent == claim.agent && entry.path == claim.path) {
            let _ = append(&directories.write, "released", &claim.agent, &claim.path, now + 1, None, None);
            continue;
        }
        let answer = verdict(&state, &claim.agent, &claim.path);
        claim.refused = answer["holder"].as_str().zip(answer["heldPath"].as_str()).map(|(holder, held)| (holder.to_owned(), held.to_owned()));
        let kind = if claim.refused.is_some() { "refused" } else { "confirmed" };
        if record(&journal, kind, &claim, now).is_ok() && claim.refused.is_some() { settled.refused.push(claim); }
    }
    settled.waiting = !open(&journal, now).is_empty();
    settled
}
'''

SHAPE = CLAIMS + "🧬️schema/🔣️.json"
hunk(SHAPE, '''        "localDirectory": [".cache", "f", "claims"],
''', '''        "localDirectory": [".cache", "f", "claims"],
        "unconfirmedDirectory": [".cache", "f", "unconfirmed"],
''')
hunk(SHAPE, '"output-too-long"]', '"output-too-long", "unconfirmed"]')
hunk(SHAPE, '''          "reason.held": {''', '''          "reason.unconfirmed": { "en": "{agent} claims {path}, unconfirmed: the claim store does not answer; repo confirms it by itself as soon as it does", "de": "{agent} beansprucht {path}, unbestätigt: der Anspruchsspeicher antwortet nicht; repo bestätigt den Anspruch selbst, sobald er antwortet" },
          "reason.held": {''')
hunk(SHAPE, '''    "Scenario": {''', '''    "Deferred": {
      "type": "object",
      "additionalProperties": false,
      "required": ["version", "id", "kind", "agent", "path", "atMs"],
      "properties": {
        "version": { "const": 1 },
        "id": { "type": "string", "pattern": "^[0-9a-f]{8}$" },
        "kind": { "enum": ["deferred", "confirmed", "refused", "withdrawn"] },
        "agent": { "type": "string", "minLength": 1 },
        "path": { "type": "string", "minLength": 1 },
        "atMs": { "type": "integer", "minimum": 0 },
        "ticket": { "type": "string" },
        "note": { "type": "string" },
        "heldBy": { "type": "string" },
        "heldPath": { "type": "string" }
      }
    },
    "Scenario": {''')

hunk(COMMAND, "use semio_framework_filesystem_file_claims as claims;\n", """use semio_framework_filesystem_file_claims as claims;
use semio_framework_repo_blockers as blockers;
""")
hunk(COMMAND, """const READ_PROGRESS_DELAY""", """/// 🤝️ The private argument of the detached process that confirms the waiting claims; the checkout root follows it.
pub const CONFIRM_ARGUMENT: &str = "--confirm-claims-v1";

#[path = "🤝️confirmer/🦀️.rs"]
mod confirmer;
pub use confirmer::{confirm, confirming, confirming_facts};

const READ_PROGRESS_DELAY""")
hunk(COMMAND, '"interrupted", "copy", "access", "en", "de"];', '"interrupted", "copy", "access", "en", "de", "unconfirmed", "refused"];')
hunk(COMMAND, """    status: &'a claims::Status,
    ticket""", """    status: &'a claims::Status,
    journal: &'a Path,
    ticket""")
hunk(COMMAND, """    fn run(&self, mut events: Vec<claims::Event>) -> Result<(i32, String), String> {
""", """    fn run(&self, mut events: Vec<claims::Event>) -> Result<(i32, String), String> {
        let unanswered = self.directories.skipped.is_some() || !self.status.fresh();
        let waiting = claims::deferred::read(self.journal, sessions::now());
        if self.command == "add" && unanswered {
            events.extend(waiting.iter().filter(|claim| claim.refused.is_none() && claim.agent != self.agent).map(|claim| claims::Event {
                id: "00000000".into(), kind: "claimed".into(), agent: claim.agent.clone(), path: claim.path.clone(), at: claim.at, ticket: claim.ticket.clone(), note: claim.note.clone(),
            }));
        }
        let claimed_unconfirmed = |path: &str| waiting.iter().any(|claim| claim.refused.is_none() && claims::overlaps(&claim.path, path));
""")
hunk(COMMAND, """                if rows.is_empty() { lines.push(say("list.empty", &[])); }""", """                if rows.is_empty() && waiting.iter().all(|claim| claim.refused.is_some()) { lines.push(say("list.empty", &[])); }""")
hunk(COMMAND, """                for path in self.paths {
                    if state.claims.iter().any(""", """                for path in self.paths {
                    if let Some(claim) = waiting.iter().find(|claim| claim.agent == self.agent && &claim.path == path) {
                        if claims::deferred::record(self.journal, "withdrawn", claim, sessions::now()).is_ok() { done.insert(path); }
                    }
                    if state.claims.iter().any(""")
hunk(COMMAND, """                        if verdicts[index]["granted"] != true { continue; }
                        claims::append""", """                        if verdicts[index]["granted"] != true { continue; }
                        let now = sessions::now();
                        let own = claims::deferred::Claim { agent: self.agent.into(), path: path.clone(), since: now, at: now, ticket: self.ticket.map(str::to_owned), note: self.note.map(str::to_owned), refused: None };
                        if unanswered {
                            claims::deferred::record(self.journal, "deferred", &own, now).map_err(|_| format!("claims folder {} cannot be written", self.journal.display()))?;
                            verdicts[index] = json!({"path":path,"granted":false,"reason":"unconfirmed"});
                            code = sessions::number(&policy()["unconfirmedExit"]) as i32;
                            continue;
                        }
                        if waiting.iter().any(|claim| claim.agent == self.agent && &claim.path == path) {
                            let _ = claims::deferred::record(self.journal, "confirmed", &own, now);
                        }
                        claims::append""")
hunk(COMMAND, """                    if self.command == "who" && reason == "granted" {
                        lines.push(say("who.nobody", &[("path", sessions::text(&verdict["path"]))]));
                    } else""", """                    if self.command == "who" && reason == "granted" {
                        let path = sessions::text(&verdict["path"]);
                        if !claimed_unconfirmed(path) { lines.push(say("who.nobody", &[("path", path)])); }
                    } else""")
hunk(COMMAND, """        if !json_output {
            let mut header = Vec::new();
""", """        let (mut unconfirmed, mut refused, mut told) = (Vec::new(), Vec::new(), Vec::new());
        for claim in claims::deferred::read(self.journal, sessions::now()) {
            if let Some((holder, held)) = &claim.refused {
                if self.command != "list" && claim.agent != self.agent { continue; }
                refused.push(json!({"path":claim.path,"agent":claim.agent,"atMs":claim.at,"heldBy":holder,"heldPath":held}));
                told.push(say("claim.refused", &[("agent", &claim.agent), ("path", &claim.path), ("holder", holder), ("heldPath", held)]));
                continue;
            }
            if !(self.command == "list" || self.command == "who" && self.paths.iter().any(|path| claims::overlaps(&claim.path, path))) { continue; }
            let mut row = json!({"path":claim.path,"agent":claim.agent,"atMs":claim.at,"sinceMs":claim.since});
            if let Some(ticket) = &claim.ticket { row["ticket"] = json!(ticket); }
            if let Some(note) = &claim.note { row["note"] = json!(note); }
            unconfirmed.push(row);
            let minutes = (sessions::now().saturating_sub(claim.since) / 60000).to_string();
            let ticket = claim.ticket.as_ref().map(|value| format!(" ({value})")).unwrap_or_default();
            let note = claim.note.as_ref().map(|value| format!(": {value}")).unwrap_or_default();
            let key = if self.command == "list" { "list.unconfirmed" } else { "who.unconfirmed" };
            lines.push(say(key, &[("path", &claim.path), ("agent", &claim.agent), ("minutes", &minutes), ("ticket", &ticket), ("note", &note)]));
        }
        if json_output {
            if !unconfirmed.is_empty() { result["unconfirmed"] = json!(unconfirmed); }
            if !refused.is_empty() { result["refused"] = json!(refused); }
        }
        if !json_output {
            let mut header = told;
""")
hunk(COMMAND, """/// 🚦️ Dispatches a supported claim""", """/// 📮️ Puts a refused claim on the blocker list of this checkout.
fn tell(root: &Path, env: sessions::Environment<'_>, claim: &claims::deferred::Claim) {
    let Some((holder, held)) = &claim.refused else { return };
    let Ok(log) = blockers::Blockers::open(root, &blockers::origin(root, env)) else { return };
    let both = |key: &str| {
        let text = |language| message(&SCHEMA, language, key, &[("agent", &claim.agent), ("path", &claim.path), ("holder", holder), ("heldPath", held)]);
        format!("{} / {}", text("en"), text("de"))
    };
    let suggestion = blockers::Suggestion { summary: both("blocker.suggestion"), kind: blockers::SuggestionKind::Process, scope: blockers::SuggestionScope::Fleet };
    let mut request = blockers::ReportRequest::new(&claim.agent, &both("claim.refused"), blockers::Category::Tooling, blockers::Severity::Degrading, suggestion);
    request.area = Some(claim.path.clone());
    request.ticket = claim.ticket.clone();
    let _ = log.report(request, &blockers::Uninterrupted);
}

/// 🤝️ One confirmation round; says whether claims still wait.
fn confirm_once(root: &Path, env: sessions::Environment<'_>, now: u64) -> bool {
    let settled = claims::deferred::settle(root, env, now);
    for claim in &settled.refused { tell(root, env, claim); }
    settled.waiting
}

#[cfg(not(test))]
fn detach(root: &Path) { version::detached::start(&[CONFIRM_ARGUMENT.as_ref(), root.as_os_str()]); }

/// 🚫️ No unit test starts a detached process.
#[cfg(test)]
fn detach(root: &Path) { panic!("a unit test would start a detached confirmer for {}", root.display()) }

/// 🚦️ Dispatches a supported claim""")
hunk(COMMAND, """    let invocation = Invocation { command, agent: &agent, paths: &paths, language, options: &options, directories: &directories, status: &status, ticket""", """    let journal = claims::deferred::journal(root, &env);
    let invocation = Invocation { command, agent: &agent, paths: &paths, language, options: &options, directories: &directories, status: &status, journal: &journal, ticket""")
hunk(COMMAND, """    if let Some(run) = run { run.finish(code); }
    Some(code)
""", """    confirmer::resume(&journal, sessions::now(), || detach(root));
    if let Some(run) = run { run.finish(code); }
    Some(code)
""")
hunk(COMMAND, """#[path = "../🧪️tests/🪞️copy/🦀️.rs"]
mod copy_tests;
""", """#[path = "../🧪️tests/🪞️copy/🦀️.rs"]
mod copy_tests;

#[cfg(test)]
#[path = "../🧪️tests/📮️unconfirmed/🦀️.rs"]
mod unconfirmed_tests;
""")

COPY = FEATURE + "🧪️tests/🪞️copy/"
hunk(COPY + "🦀️.rs", "directories, status, ticket: None, note: None }", 'directories, status, journal: &directories.write.with_file_name("unconfirmed"), ticket: None, note: None }')
hunk(COPY + "🔣️.json", '"path": "src/c.ts", "exit": 0, "message": "store.skipped"', '"path": "src/c.ts", "exit": 5, "message": "store.skipped"')

MESSAGES = FEATURE + "🧬️schema/🔣️.json"
hunk(MESSAGES, '''        "fallbackAgent": "agent",
''', '''        "fallbackAgent": "agent",
        "unconfirmedExit": 5,
        "confirm": { "firstMilliseconds": 15000, "maximumMilliseconds": 300000, "lifetimeMilliseconds": 1800000, "tickMilliseconds": 5000 },
''')
hunk(MESSAGES, '"warning: the claims of other machines were not read and yours stay on this machine: {reason}"', '"warning: the claim store was not read, claims of other machines may be missing and new claims stay unconfirmed: {reason}"')
hunk(MESSAGES, '"Warnung: die Ansprüche anderer Maschinen wurden nicht gelesen und deine bleiben auf dieser Maschine: {reason}"', '"Warnung: der Anspruchsspeicher wurde nicht gelesen, Ansprüche anderer Maschinen können fehlen und neue Ansprüche bleiben unbestätigt: {reason}"')
hunk(MESSAGES, '''          "land.held": {''', '''          "claim.refused": { "en": "{agent}: the claim on {path} was not confirmed, {holder} holds {heldPath}; ask {holder}, then claim again or release it", "de": "{agent}: der Anspruch auf {path} wurde nicht bestätigt, {holder} hält {heldPath}; {holder} fragen, dann erneut beanspruchen oder freigeben" },
          "confirm.running": { "en": "claims: {count} unconfirmed, confirming with the claim store; next attempt in {seconds} s, gives up in {minutes} min", "de": "Ansprüche: {count} unbestätigt, werden beim Anspruchsspeicher bestätigt; nächster Versuch in {seconds} s, Ende in {minutes} Min." },
          "blocker.suggestion": { "en": "agree with {holder} who edits {path}", "de": "mit {holder} absprechen, wer {path} bearbeitet" },
          "list.unconfirmed": { "en": "{path}  {agent}  {minutes} min, unconfirmed{ticket}{note}", "de": "{path}  {agent}  {minutes} Min., unbestätigt{ticket}{note}" },
          "who.unconfirmed": { "en": "{agent} claims {path}, unconfirmed", "de": "{agent} beansprucht {path}, unbestätigt" },
          "land.held": {''')
hunk(MESSAGES, '''    "Fixture": {''', '''    "Unconfirmed": {
      "type": "object",
      "additionalProperties": false,
      "required": ["version", "cases"],
      "properties": {
        "version": { "const": 1 },
        "cases": {
          "type": "array",
          "items": {
            "type": "object",
            "additionalProperties": false,
            "required": ["name", "steps"],
            "properties": {
              "name": { "type": "string" },
              "steps": {
                "type": "array",
                "items": {
                  "type": "object",
                  "additionalProperties": false,
                  "required": ["do", "machine", "store", "claims", "unconfirmed", "refused"],
                  "properties": {
                    "do": { "enum": ["add", "release", "confirm"] },
                    "machine": { "type": "string" },
                    "agent": { "type": "string" },
                    "path": { "type": "string" },
                    "store": { "type": "boolean" },
                    "exit": { "type": "integer" },
                    "claims": { "type": "array", "items": { "type": "string" } },
                    "unconfirmed": { "type": "array", "items": { "type": "string" } },
                    "refused": { "type": "array", "items": { "type": "string" } }
                  }
                }
              }
            }
          }
        }
      }
    },
    "Fixture": {''')

CASES = FEATURE + "🧪️tests/📮️unconfirmed/"
FILES[CASES + "🔣️.json"] = r'''{
  "version": 1,
  "cases": [
    {"name": "two machines without a store", "steps": [
      {"do": "add", "machine": "m1", "agent": "a", "path": "src/a.ts", "store": false, "exit": 5, "claims": [], "unconfirmed": ["m1 a src/a.ts"], "refused": []},
      {"do": "add", "machine": "m2", "agent": "b", "path": "src/a.ts", "store": false, "exit": 5, "claims": [], "unconfirmed": ["m1 a src/a.ts", "m2 b src/a.ts"], "refused": []},
      {"do": "add", "machine": "m1", "agent": "c", "path": "src/a.ts", "store": false, "exit": 1, "claims": [], "unconfirmed": ["m1 a src/a.ts", "m2 b src/a.ts"], "refused": []}
    ]},
    {"name": "the store returns", "steps": [
      {"do": "add", "machine": "m1", "agent": "a", "path": "src/a.ts", "store": false, "exit": 5, "claims": [], "unconfirmed": ["m1 a src/a.ts"], "refused": []},
      {"do": "confirm", "machine": "m1", "store": false, "claims": [], "unconfirmed": ["m1 a src/a.ts"], "refused": []},
      {"do": "confirm", "machine": "m1", "store": true, "claims": ["a src/a.ts"], "unconfirmed": [], "refused": []}
    ]},
    {"name": "conflict: the earlier confirmed claim wins", "steps": [
      {"do": "add", "machine": "m1", "agent": "a", "path": "src/a.ts", "store": false, "exit": 5, "claims": [], "unconfirmed": ["m1 a src/a.ts"], "refused": []},
      {"do": "add", "machine": "m2", "agent": "b", "path": "src/", "store": true, "exit": 0, "claims": ["b src/"], "unconfirmed": ["m1 a src/a.ts"], "refused": []},
      {"do": "confirm", "machine": "m1", "store": true, "claims": ["b src/"], "unconfirmed": [], "refused": ["m1 a src/a.ts b"]},
      {"do": "release", "machine": "m1", "agent": "a", "path": "src/a.ts", "store": true, "exit": 0, "claims": ["b src/"], "unconfirmed": [], "refused": []}
    ]},
    {"name": "a released unconfirmed claim is never confirmed", "steps": [
      {"do": "add", "machine": "m1", "agent": "a", "path": "src/a.ts", "store": false, "exit": 5, "claims": [], "unconfirmed": ["m1 a src/a.ts"], "refused": []},
      {"do": "release", "machine": "m1", "agent": "a", "path": "src/a.ts", "store": false, "exit": 0, "claims": [], "unconfirmed": [], "refused": []},
      {"do": "confirm", "machine": "m1", "store": true, "claims": [], "unconfirmed": [], "refused": []}
    ]}
  ]
}
'''
FILES[CASES + "🐍️.py"] = r'''"""📮️ Independent reading of the unconfirmed-claim cases: without the store a machine knows only its own waiting claims, with it the first confirmed claim holds."""
import json, os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    fixture = json.load(handle)


def touches(left, right):
    return left == right or (left.endswith("/") and right.startswith(left)) or (right.endswith("/") and left.startswith(right))


mismatches = 0
for case in fixture["cases"]:
    claims, waiting, refused = [], [], []

    def holder(agent, path, rows):
        return next((row[-2] for row in rows if row[-2] != agent and touches(row[-1], path)), None)

    for at, step in enumerate(case["steps"]):
        machine, agent, path, exit_code = step["machine"], step.get("agent"), step.get("path"), None
        if step["do"] == "add":
            own = [row for row in waiting if row[0] == machine]
            if holder(agent, path, claims if step["store"] else own):
                exit_code = 1
            elif step["store"]:
                claims.append((agent, path))
                exit_code = 0
            else:
                waiting.append((machine, agent, path))
                exit_code = 5
        elif step["do"] == "release":
            waiting = [row for row in waiting if row != (machine, agent, path)]
            refused = [row for row in refused if row[:3] != (machine, agent, path)]
            if step["store"]:
                claims = [row for row in claims if row != (agent, path)]
            exit_code = 0
        elif step["store"]:
            for row in [row for row in waiting if row[0] == machine]:
                winner = holder(row[1], row[2], claims)
                if winner:
                    refused.append(row + (winner,))
                else:
                    claims.append((row[1], row[2]))
                waiting.remove(row)
        got = {"claims": sorted(map(" ".join, claims)), "unconfirmed": sorted(map(" ".join, waiting)), "refused": sorted(map(" ".join, refused)), "exit": exit_code}
        want = {key: step.get(key) for key in got}
        if got != want:
            mismatches += 1
            print("MISMATCH", case["name"], at, got, want)
print("%d cases, %d mismatches" % (len(fixture["cases"]), mismatches))
raise SystemExit(1 if mismatches else 0)
'''
FILES[CASES + "🦀️.rs"] = r'''//! 📮️ Claims while the store does not answer, against a fake store in a temporary folder: a missing path stands for
//! a silent store, so no test ever asks the real one.

use super::*;
use std::path::PathBuf;

struct Space(PathBuf);

impl Drop for Space {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn unconfirmed_claims_follow_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for (number, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let space = Space(std::env::temp_dir().join(format!("semio-claim-unconfirmed-{number}-{}", std::process::id())));
        let _ = fs::remove_dir_all(&space.0);
        let store = space.0.join("store");
        fs::create_dir_all(&store).unwrap();
        for (at, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            std::thread::sleep(Duration::from_millis(3));
            let context = format!("{} step {at}", case["name"]);
            let machine = step["machine"].as_str().unwrap();
            let root = space.0.join(machine);
            fs::create_dir_all(&root).unwrap();
            let reachable = if step["store"] == true { store.clone() } else { space.0.join("silent") };
            let env = |name: &str| match name {
                "SEMIO_FLEET_STORE_ROOT" => Some(reachable.display().to_string()),
                "SEMIO_FLEET_ORIGIN" => Some(format!("g1-{machine}")),
                _ => None,
            };
            let command = step["do"].as_str().unwrap();
            if command == "confirm" {
                confirm_once(&root, &env, claims::now());
            } else {
                let query = claims::Query { now: claims::now(), cancelled: &|| false, progress: &|_, _| {} };
                let (directories, events, status) = read(command, &root, &env, &query, |_| {}).unwrap();
                let (options, paths) = (Options::default(), vec![step["path"].as_str().unwrap().to_owned()]);
                let journal = claims::deferred::journal(&root, &env);
                let (code, _) = Invocation { command, agent: step["agent"].as_str().unwrap(), paths: &paths, language: "en", options: &options, directories: &directories, status: &status, journal: &journal, ticket: None, note: None }.run(events).unwrap();
                assert_eq!(code as u64, step["exit"].as_u64().unwrap(), "{context}");
            }
            let mut stored = Vec::new();
            for entry in fs::read_dir(store.join("v1/origins")).into_iter().flatten().filter_map(Result::ok) {
                for file in fs::read_dir(entry.path().join("claims")).into_iter().flatten().filter_map(Result::ok) {
                    let value: Value = serde_json::from_slice(&fs::read(file.path()).unwrap()).unwrap();
                    stored.extend(claims::Event::parse(&value).unwrap());
                }
            }
            let mut held: Vec<_> = claims::fold(&stored, claims::now() + 10).claims.iter().map(|claim| format!("{} {}", claim.agent, claim.path)).collect();
            let (mut waiting, mut refused) = (Vec::new(), Vec::new());
            for name in ["m1", "m2"] {
                for claim in claims::deferred::read(&claims::deferred::journal(&space.0.join(name), &|_| None), claims::now()) {
                    match &claim.refused {
                        Some((holder, _)) => refused.push(format!("{name} {} {} {holder}", claim.agent, claim.path)),
                        None => waiting.push(format!("{name} {} {}", claim.agent, claim.path)),
                    }
                }
            }
            held.sort();
            waiting.sort();
            refused.sort();
            assert_eq!(json!(held), step["claims"], "{context}");
            assert_eq!(json!(waiting), step["unconfirmed"], "{context}");
            assert_eq!(json!(refused), step["refused"], "{context}");
            if command == "confirm" && !refused.is_empty() {
                let log = blockers::Blockers::open(&root, &blockers::origin(&root, &env)).unwrap();
                let listed = log.list(&blockers::ListQuery::default(), claims::now(), &blockers::Uninterrupted).unwrap();
                assert_eq!(listed.blockers.len(), 1, "{context}");
            }
        }
    }
}
'''
FILES[CASES + "🟦️.ts"] = r'''/** 📮️ The TypeScript claim command on the shared cases that never reach a store: it claims unconfirmed and exits 5; confirmation is the native command's.
 * @see ../../⌨️command/🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{runClaimCommandV1}from"../../⌨️command/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};

test("the cases satisfy the closed schema",()=>{
 const check=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Unconfirmed"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("without a store every step ends with the exit code of the case",async()=>{
 for(const row of fixture.cases.filter(item=>item.steps.every(step=>!step.store))){
  const roots=new Map<string,string>();
  try{
   for(const step of row.steps){
    const root=roots.get(step.machine)??mkdtempSync(join(tmpdir(),"claim-unconfirmed-"));
    roots.set(step.machine,root);
    const local=join(root,".cache","f","claims");
    const exit=await runClaimCommandV1(root,[step.do,step.path!],{environment:{SEMIO_LANGUAGE:"en"},write:()=>{},cwd:root,agent:step.agent!,directories:{write:local,read:[local],skipped:{access:"missing",en:"missing",de:"fehlt"}},journal:join(root,".cache","f","unconfirmed")});
    expect(exit,`${row.name}: ${step.agent}`).toBe(step.exit!);
   }
  }finally{for(const root of roots.values())rmSync(root,{recursive:true,force:true});}
 }
});

test("replaced folders without a named journal are refused, so no test reaches the real one",async()=>{
 const root=mkdtempSync(join(tmpdir(),"claim-unconfirmed-")),local=join(root,".cache","f","claims");
 try{await expect(runClaimCommandV1(root,["list"],{environment:{SEMIO_LANGUAGE:"en"},write:()=>{},cwd:root,agent:"a",directories:{write:local,read:[local]}})).rejects.toThrow("journal");}
 finally{rmSync(root,{recursive:true,force:true});}
});

test("add, who and list say unconfirmed in both languages",async()=>{
 for(const[language,word]of[["en","unconfirmed"],["de","unbestätigt"]]as const){
  const root=mkdtempSync(join(tmpdir(),"claim-unconfirmed-")),local=join(root,".cache","f","claims");
  let started=0;
  try{
   for(const[argv,code]of[[["add","src/a.ts"],5],[["who","src/a.ts"],0],[["list"],0]]as const){
    const lines:string[]=[];
    const exit=await runClaimCommandV1(root,argv,{environment:{SEMIO_LANGUAGE:language},write:line=>lines.push(line),cwd:root,agent:"a",directories:{write:local,read:[local],skipped:{access:"missing",en:"missing",de:"fehlt"}},journal:join(root,".cache","f","unconfirmed"),confirm:async()=>{started++;}});
    expect(exit,argv[0]).toBe(code);
    expect(lines.slice(1).join("\n"),`${language} ${argv[0]}`).toContain(word);
   }
   expect(started).toBe(3);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
'''

MANIFEST = FEATURE + "⌨️command/📦️packages/🦀️rust/Cargo.toml"
hunk(MANIFEST, "semio-framework-filesystem-file-claims = {", 'semio-framework-repo-blockers = { path = "../../../../../../🚧️blockers/📦️packages/🦀️rust" }\nsemio-framework-filesystem-file-claims = {')
hunk("Cargo.lock", '''name = "semio-framework-repo-claim-command"
version = "0.1.0"
dependencies = [
 "semio-framework-agent-sessions",
 "semio-framework-filesystem-file-claims",
 "semio-framework-process-machine-state",
''', '''name = "semio-framework-repo-claim-command"
version = "0.1.0"
dependencies = [
 "semio-framework-agent-sessions",
 "semio-framework-filesystem-file-claims",
 "semio-framework-process-machine-state",
 "semio-framework-repo-blockers",
''')

hunk(CLI + "🧭️repo-cli/🦀️.rs", "pub use semio_framework_repo_claim_command::{refresh as refresh_claims, REFRESH_ARGUMENT as CLAIM_REFRESH_ARGUMENT};\n", """pub use semio_framework_repo_claim_command::{refresh as refresh_claims, REFRESH_ARGUMENT as CLAIM_REFRESH_ARGUMENT};
pub use semio_framework_repo_claim_command::CONFIRM_ARGUMENT as CLAIM_CONFIRM_ARGUMENT;

/// 🤝️ Confirms the waiting claims of `root`, until this program is no longer the current one.
pub fn confirm_claims(root: &std::path::Path) {
    claim::confirm(root, installation::installation_root().as_deref(), &installation::active_installation)
}
""")
hunk(CLI + "🚪️entrypoint/🦀️.rs", """    if original.len() == 2 && original[0] == repo_cli::CLAIM_REFRESH_ARGUMENT {
""", """    if original.len() == 2 && original[0] == repo_cli::CLAIM_CONFIRM_ARGUMENT {
        repo_cli::confirm_claims(std::path::Path::new(&original[1]));
        std::process::exit(semio_framework_repo_outcome::Outcome::Done.exit());
    }
    if original.len() == 2 && original[0] == repo_cli::CLAIM_REFRESH_ARGUMENT {
""")

TYPES = CLAIMS + "🟦️.ts"
hunk(TYPES, 'reason:"granted"|"refreshed"|"held";holder?', 'reason:"granted"|"refreshed"|"held"|"unconfirmed";holder?')
hunk(TYPES, """export type ClaimWorldV1=""", """export type DeferredClaimEventV1=Readonly<{version:1;id:string;kind:"deferred"|"confirmed"|"refused"|"withdrawn";agent:string;path:string;atMs:number;ticket?:string;note?:string;heldBy?:string;heldPath?:string}>;
export type DeferredClaimV1=Readonly<{agent:string;path:string;sinceMs:number;atMs:number;ticket?:string;note?:string;heldBy?:string;heldPath?:string}>;

/** 📮️ Folds the events of the journal of claims made while the store did not answer: the claims that wait and those it refused (`heldBy`), as long as a claim lives.
 * @see ./📮️deferred/🦀️.rs */
export function foldDeferredClaimsV1(events:readonly DeferredClaimEventV1[],nowMs:number):readonly DeferredClaimV1[]{
 const claims=new Map<string,DeferredClaimV1>();
 for(const event of[...events].sort((left,right)=>left.atMs-right.atMs||(left.id<right.id?-1:left.id>right.id?1:0))){
  const{agent,path,atMs,ticket,note,heldBy,heldPath}=event,key=agent+"\\0"+path,found=claims.get(key);
  if(event.kind==="deferred")claims.set(key,{agent,path,sinceMs:found!==undefined&&found.heldBy===undefined?found.sinceMs:atMs,atMs,...ticket===undefined?{}:{ticket},...note===undefined?{}:{note}});
  else if(event.kind!=="refused")claims.delete(key);
  else if(found!==undefined)claims.set(key,{...found,atMs,heldBy,heldPath});
 }
 return[...claims.values()].filter(claim=>nowMs-claim.atMs<FILE_CLAIMS_POLICY_V1.timeToLiveMilliseconds).sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:left.agent<right.agent?-1:left.agent>right.agent?1:0);
}

/** 📖️ The claims of the journal at `directory`. */
export function readDeferredClaimsV1(directory:string,nowMs:number):readonly DeferredClaimV1[]{
 let names:string[];try{names=readdirSync(directory).filter(eventFile);}catch{return[];}
 const events:DeferredClaimEventV1[]=[];
 for(const name of names)try{
  const path=join(directory,name);
  if(statSync(path).size<=FILE_CLAIMS_POLICY_V1.maximumEventBytes)events.push(JSON.parse(readFileSync(path,"utf8")) as DeferredClaimEventV1);
 }catch{}
 return foldDeferredClaimsV1(events,nowMs);
}

/** ✍️ Appends one journal event; `false` when the folder cannot be written. */
export function appendDeferredClaimV1(directory:string,event:Omit<DeferredClaimEventV1,"version"|"id">):boolean{
 return appendClaimEventV1(directory,{version:1,id:randomBytes(4).toString("hex"),...event} as unknown as ClaimEventV1)!==undefined;
}

export type ClaimWorldV1=""")

hunk(SCRIPT, "type ClaimDirectoriesV1,type ClaimVerdictV1}", "type ClaimDirectoriesV1,type ClaimVerdictV1,FILE_CLAIMS_POLICY_V1,appendDeferredClaimV1,claimPathsOverlapV1,readDeferredClaimsV1}")
hunk(SCRIPT, 'import{CLAIM_COMMAND_POLICY_V1,', 'import{spawn}from"node:child_process";\nimport{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\nimport{CLAIM_COMMAND_POLICY_V1,')
hunk(SCRIPT, """ if(command==="list"){
""", """ const journal=claimJournalV1(root,context),waiting=readDeferredClaimsV1(journal,now());
 const refused=waiting.filter(claim=>claim.heldBy!==undefined&&(command==="list"||claim.agent===name)),open=waiting.filter(claim=>claim.heldBy===undefined);
 if(!json)for(const claim of refused)context.write(say("claim.refused",{agent:claim.agent,path:claim.path,holder:claim.heldBy!,heldPath:claim.heldPath!}));
 const notes=(unconfirmed:readonly unknown[])=>({...unconfirmed.length===0?{}:{unconfirmed},...refused.length===0?{}:{refused:refused.map(claim=>({path:claim.path,agent:claim.agent,atMs:claim.atMs,heldBy:claim.heldBy,heldPath:claim.heldPath}))}});
 const row=(claim:(typeof open)[number],key:"list.unconfirmed"|"who.unconfirmed")=>say(key,key==="who.unconfirmed"?{path:claim.path,agent:claim.agent}:{path:claim.path,agent:claim.agent,minutes:Math.max(0,Math.floor((now()-claim.sinceMs)/60000)),ticket:claim.ticket===undefined?"":` (${claim.ticket})`,note:claim.note===undefined?"":`: ${claim.note}`});
 if(command==="list"){
""")
hunk(SCRIPT, """conflicts:state.conflicts,...skipped===undefined?{}:{skipped}});
  else if(state.claims.length===0)context.write(say("list.empty"));
  else for(const claim of state.claims)context.write(claimRowTextV1(claim,events,now(),language));
""", """conflicts:state.conflicts,...skipped===undefined?{}:{skipped},...notes(open)});
  else{
   if(state.claims.length===0&&open.length===0)context.write(say("list.empty"));
   for(const claim of state.claims)context.write(claimRowTextV1(claim,events,now(),language));
   for(const claim of open)context.write(row(claim,"list.unconfirmed"));
  }
""")
hunk(SCRIPT, """  const ticket=claimTicketV1(context.environment),verdicts=claimFilesV1(directories,{agent:name,paths,...ticket===undefined?{}:{ticket},...values.note===undefined?{}:{note:values.note}},{now});
""", """  const ticket=claimTicketV1(context.environment),details={...ticket===undefined?{}:{ticket},...values.note===undefined?{}:{note:values.note.slice(0,FILE_CLAIMS_POLICY_V1.maximumNoteLength)}};
  const defer=(path:string):ClaimVerdictV1=>{
   const known=listClaimsV1(directories,now()),others=open.filter(claim=>claim.agent!==name);
   const before=checkClaimV1({claims:[...known.claims,...others],conflicts:[]},name,path);
   if(!before.granted)return before;
   if(!appendDeferredClaimV1(journal,{kind:"deferred",agent:name,path,atMs:now(),...details}))throw new Error(`claims folder ${journal} cannot be written`);
   return{agent:name,path,granted:false,reason:"unconfirmed"};
  };
  const verdicts=skipped===undefined?claimFilesV1(directories,{agent:name,paths,...details},{now}):paths.map(defer);
  if(skipped===undefined)for(const verdict of verdicts)if(verdict.granted&&waiting.some(claim=>claim.agent===name&&claim.path===verdict.path))appendDeferredClaimV1(journal,{kind:"confirmed",agent:name,path:verdict.path,atMs:now()});
""")
hunk(SCRIPT, "held=state.claims.find(claim=>claim.agent===verdict.holder&&claim.path===verdict.heldPath);return claimVerdictTextV1", "held=[...state.claims,...open].find(claim=>claim.agent===verdict.holder&&claim.path===verdict.heldPath);return claimVerdictTextV1")
hunk(SCRIPT, "claims folders; tests replace them. */", "claims folders, the journal of unconfirmed claims and the starter of the native confirmer; tests replace the folders and name the journal, and only the production caller hands in a starter. */")
hunk(SCRIPT, "directories?:ClaimDirectoriesV1}>;", "directories?:ClaimDirectoriesV1;journal?:string;confirm?:(root:string,environment:NodeJS.ProcessEnv)=>Promise<void>}>;")
hunk(SCRIPT, """const verdictRow=""", """/** 🤝️ Starts the installed native `repo`, detached, on a claim listing, which starts its confirmer for the waiting claims; nothing without an installed `repo` or below such a start. */
export async function startClaimConfirmerV1(root:string,environment:NodeJS.ProcessEnv):Promise<void>{
 if(environment.SEMIO_CLAIM_CONFIRMER_STARTED!==undefined)return;
 const{nativeRepoEntryV1,verifiedRepoDispatcherV1}=await import("../../🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts");
 const program=verifiedRepoDispatcherV1(environment,()=>nativeRepoEntryV1());
 if(program===undefined)return;
 const child=spawn(program,["claim","list","--json"],{cwd:root,env:{...environment,SEMIO_CLAIM_CONFIRMER_STARTED:"1"},detached:true,stdio:"ignore",windowsHide:true});
 child.on("error",()=>{});
 child.unref();
}

function claimJournalV1(root:string,context:ClaimCommandContextV1):string{
 if(context.journal!==undefined)return context.journal;
 if(context.directories!==undefined)throw new Error("Replaced claims folders need a named journal folder / Ersetzte Anspruchsordner brauchen einen genannten Journalordner");
 return machinePathV1(root,...FILE_CLAIMS_POLICY_V1.unconfirmedDirectory);
}

const verdictRow=""")
hunk(SCRIPT, """export async function runClaimCommandV1(""", """export async function runClaimCommandV1(root:string,args:readonly string[],context:ClaimCommandContextV1):Promise<number>{
 const code=await dispatchClaimV1(root,args,context);
 if(context.confirm!==undefined&&readDeferredClaimsV1(claimJournalV1(root,context),(context.now??Date.now)()).some(claim=>claim.heldBy===undefined))await context.confirm(root,context.environment);
 return code;
}

async function dispatchClaimV1(""")
hunk(SCRIPT, """  return verdicts.every(verdict=>verdict.granted)?0:1;""", """  if(verdicts.some(verdict=>verdict.reason==="held"))return 1;
  return verdicts.some(verdict=>verdict.reason==="unconfirmed")?CLAIM_COMMAND_POLICY_V1.unconfirmedExit:0;""")
hunk(SCRIPT, """  const done=new Set(releaseClaimsV1(directories,{agent:name,paths,kind:switches.has("fixed")?"fixed":"released"},{now}));
""", """  const done=new Set(releaseClaimsV1(directories,{agent:name,paths,kind:switches.has("fixed")?"fixed":"released"},{now}));
  for(const claim of waiting)if(claim.agent===name&&paths.includes(claim.path)&&appendDeferredClaimV1(journal,{kind:"withdrawn",agent:name,path:claim.path,atMs:now()}))done.add(claim.path);
""")
hunk(SCRIPT, """  return{verdict,text:verdict.reason==="granted"?say("who.nobody",{path}):""", """  const claimed=open.filter(claim=>claimPathsOverlapV1(claim.path,path));
  return{verdict,claimed,text:verdict.reason==="granted"?claimed.length===0?say("who.nobody",{path}):undefined:""")
hunk(SCRIPT, """verdicts:rows.map(row=>verdictRow(row.verdict)),...skipped===undefined?{}:{skipped}});else for(const row of rows)context.write(row.text);""", """verdicts:rows.map(row=>verdictRow(row.verdict)),...skipped===undefined?{}:{skipped},...notes(rows.flatMap(entry=>entry.claimed))});
 else for(const entry of rows){if(entry.text!==undefined)context.write(entry.text);for(const claim of entry.claimed)context.write(row(claim,"who.unconfirmed"));}""")

LAND = MODULES + "📚️library/🏗️build/🚉️land/"
HOLD = LAND + "🛎️claims/🟦️.ts"
FLOW = LAND + "🧭️flow/🟦️.ts"

hunk(HOLD, 'import{claimFilesV1,releaseClaimsV1,type ClaimDirectoriesV1}', 'import{claimFilesV1,normalizeClaimPathV1,releaseClaimsV1,type ClaimDirectoriesV1}')
hunk(HOLD, "claims folders and the agent name of the session; tests replace both. */", "claims folders, how they are asked for again and the agent name of the session; tests replace them. */")
hunk(HOLD, "export type LandClaimsPortV1=Readonly<{directories?:ClaimDirectoriesV1;agent?:string}>;", """export type LandClaimsPortV1=Readonly<{directories?:ClaimDirectoriesV1;resolve?:()=>Promise<ClaimDirectoriesV1>;agent?:string}>;

/** ⏳️ How a hold waits for a claim store that does not answer: the bound, the pause, the cancellation and the report of the seconds left. */
export type LandClaimWaitV1=Readonly<{waitMilliseconds:number;pollMilliseconds:number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;report:(seconds:number)=>void}>;""")
hunk(HOLD, """The check only reads claims; a landing is never refused, delayed or changed by it, and a claims folder that cannot be read is one line.""", """The check only reads claims; a landing is never refused, delayed or changed by these lines, and a claims folder that cannot be read is one line.""")
hunk(HOLD, """A claim is a warning, never a lock: nobody is frozen, and a claim that is not renewed ends by itself. A path another agent holds stays theirs. The returned function ends the hold (`fixed` when the landing applied, `released` otherwise); a claims folder that cannot be read or written holds nothing and never stops the landing.""", """A claim is a warning, never a lock: nobody is frozen, and a claim that is not renewed ends by itself. A path another agent holds stays theirs. A landing never goes on with a claim the claim store did not confirm: while the store does not answer, or the claim cannot be written, nothing is claimed and the hold waits within its bound. The returned function ends the hold (`fixed` when the landing applied, `released` otherwise); `undefined` says that nothing was confirmed before the bound or the cancellation.""")
hunk(HOLD, """export async function landClaimHoldV1(root:string,environment:NodeJS.ProcessEnv,lane:string,paths:readonly string[],now:()=>number,port:LandClaimsPortV1={}):Promise<(landed:boolean)=>void>{
 try{
  const directories=port.directories??await claimStoreV1(root,environment),agent=claimAgentNameV1(lane),ticket=claimTicketV1(environment);
  const held=claimFilesV1(directories,{agent,paths,...ticket===undefined?{}:{ticket},note:landTextV1("en","claims.hold")+" / "+landTextV1("de","claims.hold")},{now}).filter(verdict=>verdict.granted).map(verdict=>verdict.path);
  return landed=>{try{releaseClaimsV1(directories,{agent,paths:held,kind:landed?"fixed":"released"},{now});}catch{}};
 }catch{return()=>{};}
}""", """export async function landClaimHoldV1(root:string,environment:NodeJS.ProcessEnv,lane:string,paths:readonly string[],now:()=>number,port:LandClaimsPortV1,wait:LandClaimWaitV1):Promise<((landed:boolean)=>void)|undefined>{
 const agent=claimAgentNameV1(lane),ticket=claimTicketV1(environment),claimable=paths.filter(path=>normalizeClaimPathV1(path)!==undefined),deadline=now()+wait.waitMilliseconds;
 const resolve=port.resolve??(async()=>port.directories??await claimStoreV1(root,environment));
 while(!wait.signal?.aborted){
  try{
   const directories=await resolve();
   if(directories.skipped===undefined){
    const held=claimFilesV1(directories,{agent,paths:claimable,...ticket===undefined?{}:{ticket},note:landTextV1("en","claims.hold")+" / "+landTextV1("de","claims.hold")},{now}).filter(verdict=>verdict.granted).map(verdict=>verdict.path);
    return landed=>{try{releaseClaimsV1(directories,{agent,paths:held,kind:landed?"fixed":"released"},{now});}catch{}};
   }
  }catch{}
  const left=deadline-now();
  if(left<=0)break;
  wait.report(Math.ceil(left/1000));
  try{await wait.sleep(Math.min(wait.pollMilliseconds,left),wait.signal);}catch{break;}
 }
 return undefined;
}""")

hunk(FLOW, ''' const holding=request.mode==="land"?await landClaimHoldV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),now,ports.claims):()=>{};
''', ''' const holding=request.mode==="land"&&!request.options.dryRun?await landClaimHoldV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),now,ports.claims??{},{...limits.claims,sleep,...ports.signal?{signal:ports.signal}:{},report:seconds=>notice(text("claims.waiting",{seconds}))}):()=>{};
 if(holding===undefined)return done("refused",ports.signal?.aborted?{reason:text("cancelled")}:{reason:text("claims.unconfirmed",{seconds:Math.ceil(limits.claims.waitMilliseconds/1000)}),refusal:"unproven"});
''')
hunk(FLOW, 'refusal?:"caused"|"infrastructure";', 'refusal?:"caused"|"infrastructure"|"unproven";')

hunk(LAND + "⌨️command/🟦️.ts", "renderLandResultV1(result,shown));\n", 'renderLandResultV1(result,shown));\n  if(result.refusal==="unproven")return 5;\n')

hunk(LAND + "🔣️.json", '  "rechecks": {"maximum": 3},\n', '  "rechecks": {"maximum": 3},\n  "claims": {"waitMilliseconds": 120000, "pollMilliseconds": 5000},\n')
SHAPE_LAND = LAND + "🧬️schema/🔣️.json"
hunk(SHAPE_LAND, '"landings", "rechecks", "verify",', '"landings", "rechecks", "claims", "verify",')
hunk(SHAPE_LAND, '''        "rechecks": {''', '''        "claims": {
          "description": "How long a landing waits for a claim store that does not answer before it is refused as unproven, and how often it asks.",
          "type": "object", "additionalProperties": false, "required": ["waitMilliseconds", "pollMilliseconds"],
          "properties": { "waitMilliseconds": { "type": "integer", "minimum": 0 }, "pollMilliseconds": { "type": "integer", "minimum": 1 } }
        },
        "rechecks": {''')
hunk(SHAPE_LAND, '"enum": ["caused", "infrastructure"]', '"enum": ["caused", "infrastructure", "unproven"]')
hunk(SHAPE_LAND, "nothing was judged against the stage, requeue it as it is without a restage).", "nothing was judged against the stage, requeue it as it is without a restage). unproven: the claim store never confirmed the claim of the landing, so it did not start (exit 5).")
hunk(SHAPE_LAND, '''  "definitions": {
    "Status": {''', '''  "definitions": {
    "ClaimHoldCases": {
      "type": "object", "additionalProperties": false, "required": ["version", "lane", "paths", "waitMilliseconds", "pollMilliseconds", "cases"],
      "properties": {
        "version": { "const": 1 }, "lane": { "type": "string" }, "paths": { "type": "array", "items": { "type": "string" } },
        "waitMilliseconds": { "type": "integer" }, "pollMilliseconds": { "type": "integer" },
        "cases": { "type": "array", "items": {
          "type": "object", "additionalProperties": false, "required": ["name", "silentRounds", "holder", "confirmed", "waits", "held"],
          "properties": {
            "name": { "type": "string" }, "silentRounds": { "type": ["integer", "null"] },
            "holder": { "anyOf": [{ "type": "null" }, { "type": "object", "additionalProperties": false, "required": ["agent", "path"], "properties": { "agent": { "type": "string" }, "path": { "type": "string" } } }] },
            "confirmed": { "type": "boolean" }, "waits": { "type": "integer" }, "held": { "type": "array", "items": { "type": "string" } }
          }
        } }
      }
    },
    "Status": {''')

hunk(LAND + "📖️texts/🔣️.json", '    "claims.hold": {', '''    "claims.waiting": {
      "en": "The claim store does not answer, so the staged paths are not claimed yet: waiting up to {seconds} s more (cancel ends the wait, nothing is applied)",
      "de": "Der Anspruchsspeicher antwortet nicht, die vorbereiteten Pfade sind noch nicht beansprucht: höchstens noch {seconds} s Wartezeit (Abbrechen beendet das Warten, nichts wird angewendet)"
    },
    "claims.unconfirmed": {
      "en": "Refused: the claim store did not confirm the claim of this landing within {seconds} s; nothing was applied, land again when the store answers",
      "de": "Abgelehnt: der Anspruchsspeicher hat den Anspruch dieser Landung nicht innerhalb von {seconds} s bestätigt; nichts wurde angewendet, erneut landen, sobald der Speicher antwortet"
    },
    "claims.hold": {''')

HELD = LAND + "🛎️claims/🧪️tests/⏳️hold/"
FILES[HELD + "🔣️.json"] = r'''{
  "version": 1,
  "lane": "T1",
  "paths": ["lib/a.ts", "lib/b.ts"],
  "waitMilliseconds": 20000,
  "pollMilliseconds": 5000,
  "cases": [
    {"name": "the store answers", "silentRounds": 0, "holder": null, "confirmed": true, "waits": 0, "held": ["lib/a.ts", "lib/b.ts"]},
    {"name": "the store returns", "silentRounds": 2, "holder": null, "confirmed": true, "waits": 2, "held": ["lib/a.ts", "lib/b.ts"]},
    {"name": "the store stays silent", "silentRounds": null, "holder": null, "confirmed": false, "waits": 4, "held": []},
    {"name": "conflict: the store returns and another agent holds a path", "silentRounds": 1, "holder": {"agent": "H2", "path": "lib/a.ts"}, "confirmed": true, "waits": 1, "held": ["lib/b.ts"]}
  ]
}
'''
FILES[HELD + "🐍️.py"] = r'''"""🛎️ Independent reading of the land hold cases: ask until the store answers or the bound ends; a path another agent holds stays theirs."""
import json, os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    fixture = json.load(handle)

mismatches = 0
for case in fixture["cases"]:
    elapsed, waits, confirmed = 0, 0, False
    while True:
        if case["silentRounds"] is not None and waits >= case["silentRounds"]:
            confirmed = True
            break
        left = fixture["waitMilliseconds"] - elapsed
        if left <= 0:
            break
        elapsed += min(fixture["pollMilliseconds"], left)
        waits += 1
    taken = case["holder"]["path"] if case["holder"] else None
    got = {"confirmed": confirmed, "waits": waits, "held": [path for path in fixture["paths"] if confirmed and path != taken]}
    want = {key: case[key] for key in got}
    if got != want:
        mismatches += 1
        print("MISMATCH", case["name"], got, want)
print("%d cases, %d mismatches" % (len(fixture["cases"]), mismatches))
raise SystemExit(1 if mismatches else 0)
'''
FILES[HELD + "🟦️.ts"] = r'''/** 🛎️ Contract: a landing never goes on with a claim the claim store did not confirm; it waits within its bound, can be cancelled and is refused as unproven.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{appendClaimEventV1,claimDirectoriesV1,listClaimsV1,type ClaimDirectoriesV1}from"../../../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import policy from"../../../🔣️.json"with{type:"json"};
import schema from"../../../🧬️schema/🔣️.json"with{type:"json"};
import{landArgumentsV1,landCheckoutV1,type LandPolicyV1}from"../../../🟦️.ts";
import{landRunV1}from"../../../🧭️flow/🟦️.ts";
import{landClaimHoldV1}from"../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const NOW=1000000000000;
const silent=(root:string):ClaimDirectoriesV1=>{const local=join(root,".cache","f","claims");return{write:local,read:[local],skipped:{access:"stalled",en:"stalled",de:"antwortet nicht"}};};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};

test("the cases satisfy the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/ClaimHoldCases"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("the hold claims only once the store answers and gives up at its bound",async()=>{
 for(const row of fixture.cases){
  const root=mkdtempSync(join(tmpdir(),"land-hold-"));
  try{
   const answering=claimDirectoriesV1({root,environment:{}});
   if(row.holder!==null)appendClaimEventV1(answering.write,{version:1,id:"00000001",kind:"claimed",agent:row.holder.agent,path:row.holder.path,atMs:NOW-60000});
   let clock=NOW,waits=0;
   const hold=await landClaimHoldV1(root,{},fixture.lane,fixture.paths,()=>clock,{resolve:async()=>row.silentRounds!==null&&waits>=row.silentRounds?answering:silent(root)},{waitMilliseconds:fixture.waitMilliseconds,pollMilliseconds:fixture.pollMilliseconds,sleep:async milliseconds=>{clock+=milliseconds;waits++;},report:()=>{}});
   const mine=()=>listClaimsV1(answering,clock).claims.filter(claim=>claim.agent===fixture.lane).map(claim=>claim.path);
   expect(hold!==undefined,row.name).toBe(row.confirmed);
   expect(waits,row.name).toBe(row.waits);
   expect(mine(),row.name).toEqual(row.held);
   clock++;hold?.(false);
   expect(mine(),row.name).toEqual([]);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a landing with a silent store applies nothing and is refused, unproven or cancelled, in both languages",async()=>{
 for(const[language,waiting,refused]of[["en","claim store does not answer","did not confirm"],["de","Anspruchsspeicher antwortet nicht","nicht innerhalb"]]as const)for(const cancel of[false,true]){
  const directory=mkdtempSync(join(tmpdir(),"land-silent-"));
  try{
   const root=join(directory,"live"),stage=join(directory,"stage");
   const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],claims:{waitMilliseconds:10,pollMilliseconds:5},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:[],links:[]}} as unknown as LandPolicyV1;
   write(root,"lib/a.ts","export const a=1;\\n");
   landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},root,limits);
   write(join(stage,"tree"),"lib/a.ts","export const a=2;\\n");
   const notices:string[]=[],abort=new AbortController();
   let clock=NOW;
   const result=await landRunV1(root,{mode:"land",directory:stage,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing"},language,environment:{}},{cacheDirectory:join(directory,"cache"),now:()=>clock,signal:abort.signal,notice:line=>notices.push(line),sleep:async milliseconds=>{clock+=milliseconds;if(cancel)abort.abort();},claims:{resolve:async()=>silent(directory)}},limits);
   expect(result.status).toBe("refused");
   expect(result.refusal).toBe(cancel?undefined:"unproven");
   if(!cancel)expect(result.reason).toContain(refused);
   expect(notices.join("\\n")).toContain(waiting);
   expect(readFileSync(join(root,"lib/a.ts"),"utf8")).toBe("export const a=1;\\n");
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});
'''


CONFIRMER = FEATURE + "⌨️command/🤝️confirmer/🦀️.rs"
FILES[CONFIRMER] = r'''//! 🤝️ The confirmer of the waiting claims: one detached process per checkout that asks the store again, less and less
//! often, and ends when nothing waits, after its lifetime or when its program is no longer the current one. The next
//! claim command starts it again.

use super::{confirm_once, message, policy, SCHEMA};
use semio_framework_agent_sessions as sessions;
use semio_framework_filesystem_file_claims as claims;
use semio_framework_repo_cli_launcher_context as version;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// 🏁️ Why the confirmer ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended { Settled, Lifetime, Superseded }

/// ⏲️ What the loop asks of the world; a test brings its own clock.
pub struct World<'a> {
    pub now: &'a dyn Fn() -> u64,
    pub pause: &'a dyn Fn(u64),
    pub round: &'a dyn Fn(u64),
    pub waiting: &'a dyn Fn(u64) -> bool,
    pub current: &'a dyn Fn() -> bool,
    pub next: &'a dyn Fn(u64, u64),
}

fn rule(key: &str) -> u64 { sessions::number(&policy()["confirm"][key]) }

/// 🔁️ Runs the rounds with doubling pauses and looks every tick whether it still has a reason to run.
pub fn attend(world: &World<'_>) -> Ended {
    let mut due = (world.now)();
    let ends = due + rule("lifetimeMilliseconds");
    let mut interval = rule("firstMilliseconds");
    loop {
        let now = (world.now)();
        if !(world.current)() { return Ended::Superseded; }
        if !(world.waiting)(now) { return Ended::Settled; }
        if now >= ends { return Ended::Lifetime; }
        if now >= due {
            (world.round)(now);
            if !(world.waiting)((world.now)()) { return Ended::Settled; }
            due = (world.now)() + interval;
            interval = (interval * 2).min(rule("maximumMilliseconds"));
            (world.next)(due.min(ends), ends);
        }
        (world.pause)(rule("tickMilliseconds").min(due.min(ends).saturating_sub((world.now)())).max(1));
    }
}

fn stamp(path: &Path) -> Option<(u64, Option<SystemTime>)> {
    fs::metadata(path).ok().map(|facts| (facts.len(), facts.modified().ok()))
}

fn real(path: &Path) -> PathBuf { fs::canonicalize(path).unwrap_or_else(|_| path.into()) }

/// 🧷️ The program a process runs, as it was when it started.
pub struct Program {
    path: PathBuf,
    stamp: Option<(u64, Option<SystemTime>)>,
    installed: bool,
    generation: Option<String>,
}

impl Program {
    /// 🔎️ Records the file at `path` and, when it lies in the user installation, whether it is the active generation.
    pub fn of(path: &Path, installation: Option<&Path>, active: Option<(String, PathBuf)>) -> Self {
        let path = real(path);
        let installed = installation.is_some_and(|root| path.starts_with(real(root)));
        let generation = active.filter(|(_, frontend)| frontend.parent().map(real).as_deref() == path.parent()).map(|(id, _)| id);
        Self { stamp: stamp(&path), installed, generation, path }
    }

    /// 🩺️ Whether the file is still the same and, when installed, its generation still the active one.
    pub fn current(&self, active: Option<(String, PathBuf)>) -> bool {
        self.stamp.is_some() && stamp(&self.path) == self.stamp
            && (!self.installed || self.generation.is_some() && active.map(|(id, _)| id) == self.generation)
    }
}

fn lock_file(journal: &Path) -> PathBuf { journal.with_extension("lock") }

fn state_file(journal: &Path) -> PathBuf { journal.with_extension("confirmer.json") }

fn waits(journal: &Path, now: u64) -> usize {
    claims::deferred::read(journal, now).iter().filter(|claim| claim.refused.is_none()).count()
}

/// 🌱️ Calls `start` when claims of `journal` wait and no confirmer runs.
pub fn resume(journal: &Path, now: u64, start: impl FnOnce()) {
    if waits(journal, now) > 0 {
        version::detached::once(&lock_file(journal), start);
    }
}

/// 🤝️ What the detached process runs for `root`, one at a time.
pub fn confirm(root: &Path, installation: Option<&Path>, active: &dyn Fn() -> Option<(String, PathBuf)>) {
    let env = |name: &str| std::env::var(name).ok();
    let journal = claims::deferred::journal(root, &env);
    let Some(_held) = version::detached::hold(&lock_file(&journal)) else { return };
    let Ok(path) = std::env::current_exe() else { return };
    let program = Program::of(&path, installation, active());
    attend(&World {
        now: &sessions::now,
        pause: &|milliseconds| std::thread::sleep(Duration::from_millis(milliseconds)),
        round: &|now| { confirm_once(root, &env, now); },
        waiting: &|now| waits(&journal, now) > 0,
        current: &|| program.current(active()),
        next: &|next, ends| { let _ = fs::write(state_file(&journal), json!({"nextAtMs":next,"endsAtMs":ends}).to_string()); },
    });
    let _ = fs::remove_file(state_file(&journal));
}

/// 📡️ The waiting claims, the next attempt and the end of the confirmer of `root` while it runs.
pub fn confirming_facts(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<[u64; 3]> {
    let journal = claims::deferred::journal(root, env);
    let lock = lock_file(&journal);
    if !lock.is_file() || version::detached::hold(&lock).is_some() { return None; }
    let state: Value = serde_json::from_slice(&fs::read(state_file(&journal)).ok()?).ok()?;
    let count = waits(&journal, sessions::now()) as u64;
    Some([count, sessions::number(&state["nextAtMs"]), sessions::number(&state["endsAtMs"])])
}

/// 🗣️ The same as the line of the text summary of `repo fleet status`.
pub fn confirming(root: &Path, env: &dyn Fn(&str) -> Option<String>, language: &str) -> Option<String> {
    let [count, next, ends] = confirming_facts(root, env)?;
    let now = sessions::now();
    let (seconds, minutes) = (next.saturating_sub(now).div_ceil(1000).to_string(), ends.saturating_sub(now).div_ceil(60000).to_string());
    Some(message(&SCHEMA, language, "confirm.running", &[("count", &count.to_string()), ("seconds", &seconds), ("minutes", &minutes)]))
}

#[cfg(test)]
#[path = "../../🧪️tests/🤝️confirmer/🦀️.rs"]
mod tests;
'''

ATTEND = FEATURE + "🧪️tests/🤝️confirmer/"
FILES[ATTEND + "🔣️.json"] = r'''{
  "version": 1,
  "status": {"unconfirmed": 1, "nextAtMs": 4000000060000, "endsAtMs": 4000000600000},
  "cases": [
    {"name": "pauses grow to five minutes and it ends after thirty", "change": null, "atMs": null, "rounds": [0, 15000, 45000, 105000, 225000, 465000, 765000, 1065000, 1365000, 1665000], "ended": "lifetime", "endedAtMs": 1800000},
    {"name": "it ends when the waiting claims expired", "change": "expire", "atMs": 100000, "rounds": [0, 15000, 45000], "ended": "settled", "endedAtMs": 100000},
    {"name": "it ends when the claims are withdrawn", "change": "withdraw", "atMs": 20000, "rounds": [0, 15000], "ended": "settled", "endedAtMs": 20000},
    {"name": "it ends when its program is uninstalled", "change": "uninstall", "atMs": 50000, "rounds": [0, 15000, 45000], "ended": "superseded", "endedAtMs": 50000},
    {"name": "it ends when another generation is activated", "change": "generation", "atMs": 50000, "rounds": [0, 15000, 45000], "ended": "superseded", "endedAtMs": 50000}
  ]
}
'''
FILES[ATTEND + "🐍️.py"] = r'''"#"#"🤝️ Independent reading of the confirmer cases: rounds after 0 s with pauses doubling from 15 s to 5 min, a look every 5 s, 30 min at most."#"#"
import json, os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    fixture = json.load(handle)

mismatches = 0
for case in fixture["cases"]:
    now, due, pause, rounds = 0, 0, 15000, []
    while True:
        if case["change"] and now >= case["atMs"]:
            ended = "superseded" if case["change"] in ("uninstall", "generation") else "settled"
            break
        if now >= 30 * 60000:
            ended = "lifetime"
            break
        if now >= due:
            rounds.append(now)
            due, pause = now + pause, min(pause * 2, 5 * 60000)
        now += min(5000, due - now)
    got = {"rounds": rounds, "ended": ended, "endedAtMs": now}
    want = {key: case[key] for key in got}
    if got != want:
        mismatches += 1
        print("MISMATCH", case["name"], got, want)
print("%d cases, %d mismatches" % (len(fixture["cases"]), mismatches))
raise SystemExit(1 if mismatches else 0)
'''.replace('"#"#"', '"' * 3)
FILES[ATTEND + "🦀️.rs"] = r'''//! 🤝️ The confirmer's ends on a test clock and a journal in a temporary folder; no test starts a process.

use super::*;
use std::cell::{Cell, RefCell};

const START: u64 = 10_000_000_000;

struct Space(PathBuf);

impl Drop for Space {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn space(name: &str) -> Space {
    let folder = std::env::temp_dir().join(format!("semio-claim-confirmer-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    Space(folder)
}

fn claim(at: u64) -> claims::deferred::Claim {
    claims::deferred::Claim { agent: "a".into(), path: "src/a.ts".into(), since: at, at, ticket: None, note: None, refused: None }
}

#[test]
fn the_confirmer_ends_by_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let lifetime = sessions::number(&claims::policy()["timeToLiveMilliseconds"]);
    for (number, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let space = space(&number.to_string());
        let journal = space.0.join("unconfirmed");
        let installation = space.0.join("installation");
        let program = installation.join("g/one/repo");
        fs::create_dir_all(program.parent().unwrap()).unwrap();
        fs::write(&program, "program").unwrap();
        let change = case["change"].as_str().unwrap_or_default();
        let at = case["atMs"].as_u64().unwrap_or(u64::MAX - START);
        let created = if change == "expire" { START + at - lifetime } else { START };
        claims::deferred::record(&journal, "deferred", &claim(created), created).unwrap();
        let generation = RefCell::new("one".to_owned());
        let active = || Some((generation.borrow().clone(), installation.join("g").join(&*generation.borrow()).join("repo")));
        let running = Program::of(&program, Some(&installation), active());
        let (clock, changed, rounds) = (Cell::new(START), Cell::new(false), RefCell::new(Vec::new()));
        let ended = attend(&World {
            now: &|| clock.get(),
            pause: &|milliseconds| {
                clock.set(clock.get() + milliseconds);
                if clock.get() < START.saturating_add(at) || changed.replace(true) { return; }
                match change {
                    "withdraw" => claims::deferred::record(&journal, "withdrawn", &claim(created), clock.get()).unwrap(),
                    "uninstall" => fs::remove_file(&program).unwrap(),
                    "generation" => *generation.borrow_mut() = "two".into(),
                    _ => {}
                }
            },
            round: &|now| rounds.borrow_mut().push(now - START),
            waiting: &|now| waits(&journal, now) > 0,
            current: &|| running.current(active()),
            next: &|_, _| {},
        });
        assert_eq!(format!("{ended:?}").to_lowercase(), case["ended"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(json!(rounds.into_inner()), case["rounds"], "{}", case["name"]);
        assert_eq!(clock.get() - START, case["endedAtMs"].as_u64().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn a_claim_command_starts_it_again_and_fleet_status_shows_it_while_it_runs() {
    let space = space("running");
    let env = |_: &str| None;
    let journal = claims::deferred::journal(&space.0, &env);
    let now = sessions::now();
    let starts = Cell::new(0);
    resume(&journal, now, || starts.set(starts.get() + 1));
    assert_eq!(starts.get(), 0);
    claims::deferred::record(&journal, "deferred", &claim(now), now).unwrap();
    resume(&journal, now, || starts.set(starts.get() + 1));
    assert_eq!(starts.get(), 1);
    assert_eq!(confirming(&space.0, &env, "en"), None);
    let held = version::detached::hold(&lock_file(&journal)).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let status = &fixture["status"];
    fs::write(state_file(&journal), json!({"nextAtMs":status["nextAtMs"],"endsAtMs":status["endsAtMs"]}).to_string()).unwrap();
    assert_eq!(confirming_facts(&space.0, &env), Some(["unconfirmed", "nextAtMs", "endsAtMs"].map(|key| sessions::number(&status[key]))));
    resume(&journal, now, || starts.set(starts.get() + 1));
    assert_eq!(starts.get(), 1);
    for (language, word) in [("en", "1 unconfirmed"), ("de", "1 unbestätigt")] {
        assert!(confirming(&space.0, &env, language).unwrap().contains(word));
    }
    drop(held);
    assert_eq!(confirming_facts(&space.0, &env), None);
    resume(&journal, now, || starts.set(starts.get() + 1));
    assert_eq!(starts.get(), 2);
}
'''

def fleet_opening(name):
    with open(os.path.join(ROOT, MODULES, "📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json"), encoding="utf-8") as handle:
        text = handle.read()
    at = text.index('  "%s": {\n' % name)
    return text[at:text.index('"properties": {\n', at) + len('"properties": {\n')]

FLEET = MODULES + "📚️library/🏗️build/🚢️fleet-status/⌨️command/"
hunk(FLEET + "🦀️.rs", '''    let code = readers::status::run(&selection, root, language, std::sync::Arc::default());
''', '''    let confirmer = semio_framework_repo_claim_command::confirming_facts(root, &env).map(|[count, next, ends]| Json::obj().with("unconfirmed", count.into()).with("nextAtMs", next.into()).with("endsAtMs", ends.into()));
    let code = readers::status::run(&selection, root, language, std::sync::Arc::default(), confirmer.as_ref());
''')
hunk(FLEET + "🦀️.rs", "pub fn try_run(argv: &[String]) -> Option<i32> {\n", "pub fn try_run(argv: &[String]) -> Option<i32> {\n    use semio_framework_io_ordered_json::Json;\n")
STATUS = FLEET + "📊️status/🦀️.rs"
hunk(STATUS, "pub fn run(selection: &Selection, root: &Path, language: &str, cancelled: Arc<AtomicBool>) -> i32 {", "pub fn run(selection: &Selection, root: &Path, language: &str, cancelled: Arc<AtomicBool>, confirmer: Option<&Json>) -> i32 {")
hunk(STATUS, "let summary = summarize_report(&report, selection.limit);", "let summary = stated(summarize_report(&report, selection.limit), confirmer);")
hunk(STATUS, "line(&report.pretty()); }", "line(&stated(report.clone(), confirmer).pretty()); }")
hunk(STATUS, "line(&select_sections(&view, &chosen, selection.origin.as_deref()).pretty());", "line(&stated(select_sections(&view, &chosen, selection.origin.as_deref()), confirmer).pretty());")
hunk(STATUS, "/// 🧵️ The lines the text summary appends", '''/// 🤝️ Adds the running claim confirmer to a JSON document of the status.
fn stated(mut document: Json, confirmer: Option<&Json>) -> Json {
    if let Some(confirmer) = confirmer { document.set("claimsConfirmer", confirmer.clone()); }
    document
}

/// 🧵️ The lines the text summary appends''')
FLEET_SCHEMA = MODULES + "📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json"
hunk(FLEET_SCHEMA, '  "SourceFact": {\n', '''  "ClaimsConfirmer": {
   "description": "Present while the confirmer of the unconfirmed claims of this checkout runs: how many claims wait, when it asks the claim store next and when it gives up.",
   "type": "object",
   "additionalProperties": false,
   "required": ["unconfirmed", "nextAtMs", "endsAtMs"],
   "properties": {"unconfirmed": {"type": "integer", "minimum": 0}, "nextAtMs": {"type": "integer", "minimum": 0}, "endsAtMs": {"type": "integer", "minimum": 0}}
  },
  "SourceFact": {
''')
for name in ("Report", "Summary"):
    start_text = fleet_opening(name)
    hunk(FLEET_SCHEMA, start_text, start_text + '    "claimsConfirmer": {"$ref": "#/definitions/ClaimsConfirmer"},\n')
FILES[ATTEND + "🟦️.ts"] = '''/** 🤝️ Contract: the running claim confirmer is a closed optional field of the fleet status, detail and summary. */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import schema from"../../../🚢️fleet-status/🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};

test("the fleet status accepts the confirmer of the shared case and nothing else in its place",()=>{
 const ajv=new Ajv({strict:false,allowUnionTypes:true});
 for(const name of["Report","Summary"]as const){
  const definition=schema.definitions[name];
  expect(definition.required).not.toContain("claimsConfirmer");
  const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,...definition.properties.claimsConfirmer});
  expect(check(fixture.status),JSON.stringify(check.errors)).toBe(true);
  expect(check({...fixture.status,holder:"x"})).toBe(false);
  expect(check({unconfirmed:1})).toBe(false);
 }
});
'''
hunk(FLEET + "📦️packages/🦀️rust/Cargo.toml", "semio-framework-repo-capacity-command = {", 'semio-framework-repo-claim-command = { path = "../../../../🏷️claims/⌨️command/📦️packages/🦀️rust" }\nsemio-framework-repo-capacity-command = {')
hunk("Cargo.lock", ''' "semio-framework-repo-capacity-command",
 "semio-framework-repo-cli-launcher-context",
 "semio-framework-repo-dashboard-fleet",
''', ''' "semio-framework-repo-capacity-command",
 "semio-framework-repo-claim-command",
 "semio-framework-repo-cli-launcher-context",
 "semio-framework-repo-dashboard-fleet",
''')

SEMIO_SCRIPT = MODULES + "📚️library/🏗️build/📜️script.ts"
hunk(SEMIO_SCRIPT, 'const{runClaimCommandV1}=await import("./🏷️claims/⌨️command/🟦️.ts");process.exitCode=await runClaimCommandV1(root,diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1});',
     'const{runClaimCommandV1,startClaimConfirmerV1}=await import("./🏷️claims/⌨️command/🟦️.ts");process.exitCode=await runClaimCommandV1(root,diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1,confirm:startClaimConfirmerV1});')
hunk(FEATURE + "🧪️tests/🟦️.ts", "directories:claimDirectoriesV1({root,environment:{}})});return{exit,lines};", 'directories:claimDirectoriesV1({root,environment:{}}),journal:join(root,".cache","f","unconfirmed")});return{exit,lines};')
for agent, directories in (("on-m1", "one"), ("on-m2", "two")):
    hunk(FEATURE + "🧪️tests/🟦️.ts", 'agent:"%s",directories:%s})' % (agent, directories), 'agent:"%s",directories:%s,journal:join(root,".cache","f","unconfirmed")})' % (agent, directories))

LAND_ROOT = MODULES + "📚️library/🏗️build/🚉️land/"
hunk(LAND_ROOT + "🧭️flow/🟦️.ts", 'refusal?:"caused"|"infrastructure"|"unproven";', 'warnings?:readonly string[];refusal?:"caused"|"infrastructure"|"unproven";')
hunk(LAND_ROOT + "🧭️flow/🟦️.ts", "const deferred:string[]=[];\n", "const deferred:string[]=[];\n let warnings:readonly string[]=[];\n")
hunk(LAND_ROOT + "🧭️flow/🟦️.ts", "...deferred.length?{deferred:[...deferred]}:{},...extra});", "...deferred.length?{deferred:[...deferred]}:{},...warnings.length?{warnings:[...warnings]}:{},...extra});")
hunk(LAND_ROOT + "🧭️flow/🟦️.ts", "for(const line of await landClaimLinesV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),language,now(),ports.claims))notice(line);",
     "warnings=await landClaimLinesV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),language,now(),ports.claims);\n  for(const line of warnings)notice(line);")
hunk(LAND_ROOT + "⌨️command/🟦️.ts", ' return lines.join("\\n");\n}\n\n/** ▶️ Runs `repo land', ' lines.push(...result.warnings??[]);\n return lines.join("\\n");\n}\n\n/** ▶️ Runs `repo land')
hunk(LAND_ROOT + "⌨️command/🟦️.ts", 'rollback:result.rollback||"-"})),', 'rollback:result.rollback||"-"})),...new Set(together.flatMap(result=>result.warnings??[])),')
hunk(LAND_ROOT + "🧬️schema/🔣️.json", '"deferred": {"type": "array", "items": {"type": "string"}},\n        "refusal":',
     '"deferred": {"type": "array", "items": {"type": "string"}},\n        "warnings": {"description": "The claims of other agents on staged paths, each naming holder, path and note, as printed before the landing began.", "type": "array", "items": {"type": "string"}},\n        "refusal":')
HELD_TEST = LAND_ROOT + "🛎️claims/🧪️tests/🟦️.ts"
hunk(HELD_TEST, 'claim(directories.write,"H2","lib/","00000001");\n for(const[language,prefix]',
     'expect(appendClaimEventV1(directories.write,{version:1,id:"00000001",kind:"claimed",agent:"H2",path:"lib/",note:"renames it",atMs:NOW-60000})).toBeDefined();\n for(const[language,prefix]')
hunk(HELD_TEST, 'expect(warnings[0]).toContain("H2");expect(warnings[0]).toContain("lib/a.ts");',
     'expect(warnings[0]).toContain("H2");expect(warnings[0]).toContain("lib/a.ts");expect(warnings[0]).toContain("renames it");\n  expect(result.warnings).toEqual(warnings);\n  expect(renderLandResultV1(result,language).split("\\n").at(-1)).toBe(warnings[0]!);')
hunk(HELD_TEST, 'import{landClaimLinesV1}from"../🟦️.ts";', 'import{landClaimLinesV1}from"../🟦️.ts";\nimport{renderLandResultV1}from"../../⌨️command/🟦️.ts";')

def main():
    check = "--check" in sys.argv[1:]
    texts, problems = {}, []

    def load(path):
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = handle.read()
        return texts[path]

    for path, old, new, count in HUNKS:
        try:
            text = load(path)
        except FileNotFoundError:
            problems.append(f"{path}: missing (apply apply-local.py first)")
            continue
        if new in text:
            continue
        if text.count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:80]!r}, found {text.count(old)}")
            continue
        texts[path] = text.replace(old, new)
    for path, content in FILES.items():
        full = os.path.join(ROOT, path)
        if os.path.exists(full):
            with open(full, encoding="utf-8", newline="") as handle:
                if handle.read() != content:
                    problems.append(f"{path}: exists with other content")
        if len(path) > 256:
            problems.append(f"{path}: path too long")
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, content in list(texts.items()) + list(FILES.items()):
        full = os.path.join(ROOT, path)
        if os.path.exists(full):
            with open(full, encoding="utf-8", newline="") as handle:
                if handle.read() == content:
                    continue
        print(("would change " if check else "changed ") + path)
        if not check:
            os.makedirs(os.path.dirname(full), exist_ok=True)
            with open(full, "w", encoding="utf-8", newline="") as handle:
                handle.write(content)


main()
