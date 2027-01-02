"""✋️ Writes the Rust half of `waiting-decisions` into its stage and renews the stage's list of files. Never touches live."""
import json,pathlib
H=pathlib.Path.home()/'.local/share/semio/waiting-decisions-CONTRACT-stage'
M='🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/✋️waiting-decisions/'
W={}
W['🦀️.rs']='''//! ✋️ Waiting decisions: how many files of this person the file sync of this machine holds back until they decide. Read here,
//! shown here: a pure reader that never writes a record and never confirms anything.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/✋️waiting-decisions/🧬️schema/🔣️.json

#[path = "📐️model/🦀️.rs"]
mod model;
#[path = "⚖️reading/🦀️.rs"]
mod reading;
#[path = "📜️rules/🦀️.rs"]
mod rules;
#[path = "📂️store/🦀️.rs"]
mod store;
#[path = "🗣️lines/🦀️.rs"]
mod lines;

pub use lines::{lines, Language};
pub use model::*;
pub use reading::{read, reading};
pub use store::{Fault, Record, Source, Store};

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
'''
W['📐️model/🦀️.rs']='''//! 📐️ The reading and its parts, as the schema states them.

use serde::Serialize;

/// 🧾️ What waits for the person, or why nobody can say.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Reading {
    Known(Known),
    Unknown { reason: Reason },
}

/// ❔️ Why the number is unknown.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Missing,
    Damaged,
    Old,
    Full,
    Starting,
}

/// 🔢️ A number that may be shown; `minutes` is 0 while the records are current.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Known {
    pub minutes: u64,
    pub files: u64,
    pub at_least: bool,
    pub unnamed: u64,
    pub decisions: Vec<Decision>,
    pub unrecognized: Vec<String>,
    pub unsent: Unsent,
    pub keys: u64,
    pub joined: Vec<Joined>,
}

/// ✋️ One group of files that waits; `more` counts those whose names the sync does not give.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub kind: String,
    pub origin: String,
    pub since_ms: i64,
    pub files: u64,
    pub rows: Vec<Row>,
    pub more: u64,
}

/// 📄️ One waiting file; `kept` is where the other version lies.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Row {
    pub path: String,
    pub kept: Option<String>,
}

/// 📮️ Files that are not sent yet; nothing to decide.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Unsent {
    pub files: u64,
    pub paths: Vec<String>,
}

/// 🤝️ One file whose two versions the sync joined; nothing to decide.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Joined {
    pub path: String,
    pub at_ms: i64,
    pub origin: String,
    pub former: Option<String>,
}
'''
W['📜️rules/🦀️.rs']='''//! 📜️ Limits, kinds and sentences, read from the schema alone so that no second copy can drift.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Document {
    definitions: Definitions,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Definitions {
    policy: Constant<Policy>,
    kinds: Constant<Kinds>,
    texts: Constant<BTreeMap<String, Text>>,
}

#[derive(Deserialize)]
struct Constant<T> {
    r#const: T,
}

/// ⏱️ The limits of the schema.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    pub fresh_ms: i64,
    pub unknown_ms: i64,
    pub full_at: usize,
    pub joined_days: i64,
    pub maximum_bytes: u64,
}

/// 🏷️ The kinds the sync writes.
#[derive(Deserialize)]
pub struct Kinds {
    pub decision: BTreeMap<String, DecisionKind>,
    pub notice: BTreeSet<String>,
}

/// ✋️ One kind that waits for the person.
#[derive(Deserialize)]
pub struct DecisionKind {
    pub files: Counted,
}

/// 🔢️ Where a kind states its number of files.
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Counted {
    Count,
    Reason,
    One,
}

/// 🌐️ One sentence in every language.
#[derive(Deserialize)]
pub struct Text {
    pub en: String,
    pub de: String,
}

/// 📜️ The three constants of the schema.
pub struct Rules {
    pub policy: Policy,
    pub kinds: Kinds,
    pub texts: BTreeMap<String, Text>,
}

/// 📖️ The rules, parsed once.
pub fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let Document { definitions } = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("the schema states policy, kinds and texts");
        Rules { policy: definitions.policy.r#const, kinds: definitions.kinds.r#const, texts: definitions.texts.r#const }
    })
}
'''
W['📂️store/🦀️.rs']='''//! 📂️ The one place that knows where the file sync keeps its records.

use super::rules::rules;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

/// 🗃️ The records a reading is made of.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Record {
    Health,
    Waiting,
    Joined,
}

/// 🚫️ Why a record gives no bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    Missing,
    Damaged,
}

/// 🚰️ Where records come from. Another sync is another implementation of this trait.
pub trait Source: Send {
    fn record(&self, record: Record) -> Result<Vec<u8>, Fault>;
}

/// 💽️ The records the sync of this machine writes below one workspace.
pub struct Store {
    folder: PathBuf,
}

impl Store {
    pub fn new(workspace: &Path) -> Self {
        Self { folder: workspace.join(".cache").join("f") }
    }
}

impl Source for Store {
    fn record(&self, record: Record) -> Result<Vec<u8>, Fault> {
        let name = match record {
            Record::Health => "health.json",
            Record::Waiting => "waiting.json",
            Record::Joined => "joined.json",
        };
        let fault = |error: std::io::Error| if error.kind() == ErrorKind::NotFound { Fault::Missing } else { Fault::Damaged };
        let path = self.folder.join(name);
        if !std::fs::metadata(&path).map_err(fault)?.is_file() {
            return Err(Fault::Damaged);
        }
        let mut bytes = Vec::new();
        std::fs::File::open(&path).map_err(fault)?.take(rules().policy.maximum_bytes + 1).read_to_end(&mut bytes).map_err(fault)?;
        Ok(bytes)
    }
}
'''
W['⚖️reading/🦀️.rs']='''//! ⚖️ From the records of the sync to one reading. A field this version does not know is ignored; a field it needs and does not
//! find makes the number unknown, never smaller.

use super::model::{Decision, Joined, Known, Reading, Reason, Row, Unsent};
use super::rules::{rules, Counted};
use super::store::{Fault, Record, Source};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Found<T> = Result<T, Reason>;

/// 👀️ Reads the three records of one source.
pub fn read(source: &dyn Source, now_ms: i64) -> Reading {
    reading(source.record(Record::Health), source.record(Record::Waiting), source.record(Record::Joined), now_ms)
}

/// 🧮️ The reading of three records at one moment.
pub fn reading(health: Result<Vec<u8>, Fault>, waiting: Result<Vec<u8>, Fault>, joined: Result<Vec<u8>, Fault>, now_ms: i64) -> Reading {
    known(health, waiting, joined, now_ms).map_or_else(|reason| Reading::Unknown { reason }, Reading::Known)
}

fn document(bytes: Result<Vec<u8>, Fault>) -> Found<Value> {
    let bytes = bytes.map_err(|fault| match fault {
        Fault::Missing => Reason::Missing,
        Fault::Damaged => Reason::Damaged,
    })?;
    if bytes.len() as u64 > rules().policy.maximum_bytes {
        return Err(Reason::Damaged);
    }
    serde_json::from_slice::<Value>(&bytes).ok().filter(|body| body["version"].as_u64() == Some(1)).ok_or(Reason::Damaged)
}

fn whole(value: &Value) -> Found<u64> {
    value.as_u64().ok_or(Reason::Damaged)
}

fn moment(value: &Value) -> Found<i64> {
    value.as_i64().ok_or(Reason::Damaged)
}

fn text(value: &Value) -> Found<String> {
    value.as_str().map(str::to_string).ok_or(Reason::Damaged)
}

fn list(value: &Value) -> Found<&[Value]> {
    value.as_array().map(Vec::as_slice).ok_or(Reason::Damaged)
}

fn kept(value: &Value) -> Found<Option<String>> {
    if value.is_null() { Ok(None) } else { text(value).map(Some) }
}

fn origin(value: &Value) -> Found<String> {
    let name = text(value)?;
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let sound = name.len() <= 40 && name.bytes().next().is_some_and(plain) && name.bytes().all(|byte| plain(byte) || byte == b'-');
    if sound { Ok(name) } else { Err(Reason::Damaged) }
}

fn stated(reason: &str) -> Found<u64> {
    if (1..=15).contains(&reason.len()) && reason.bytes().all(|byte| byte.is_ascii_digit()) { reason.parse().map_err(|_| Reason::Damaged) } else { Err(Reason::Damaged) }
}

#[derive(Default)]
struct Groups(BTreeMap<(String, String), Decision>);

impl Groups {
    fn add(&mut self, kind: &str, origin: String, since_ms: i64, files: u64, rows: Vec<Row>) {
        let group = self.0.entry((kind.to_string(), origin.clone())).or_insert_with(|| Decision { kind: kind.to_string(), origin, since_ms, files: 0, rows: Vec::new(), more: 0 });
        group.since_ms = group.since_ms.min(since_ms);
        group.files = group.files.saturating_add(files);
        group.rows.extend(rows);
    }

    fn oldest_first(self) -> Vec<Decision> {
        let mut groups: Vec<Decision> = self.0.into_values().collect();
        groups.iter_mut().for_each(|group| group.more = group.files.saturating_sub(group.rows.len() as u64));
        groups.sort_by_key(|group| group.since_ms);
        groups
    }
}

fn joined_lately(record: Result<Vec<u8>, Fault>, now_ms: i64) -> Vec<Joined> {
    let Ok(body) = document(record) else { return Vec::new() };
    let row = |row: &Value| -> Found<Joined> { Ok(Joined { path: text(&row["path"])?, at_ms: moment(&row["atMs"])?, origin: origin(&row["theirs"]["origin"])?, former: kept(&row["former"])? }) };
    let rows = body["joined"].as_array().into_iter().flatten().filter_map(|found| row(found).ok());
    rows.filter(|row| now_ms.saturating_sub(row.at_ms) <= rules().policy.joined_days * 86_400_000).collect()
}

fn known(health: Result<Vec<u8>, Fault>, waiting: Result<Vec<u8>, Fault>, joined: Result<Vec<u8>, Fault>, now_ms: i64) -> Found<Known> {
    let (policy, kinds) = (&rules().policy, &rules().kinds);
    let health = document(health)?;
    let health_ms = moment(&health["wallMs"])?;
    let waiting = document(waiting)?;
    let waiting_ms = moment(&waiting["atMs"])?;
    let entries = if health["findings"].is_null() { &[][..] } else { list(&health["findings"])? };
    let held = list(&waiting["held"])?;
    let origins = entries.iter().map(|entry| origin(&entry["origin"])).collect::<Found<Vec<_>>>()?;
    let theirs = held.iter().map(|row| origin(&row["theirs"]["origin"])).collect::<Found<Vec<_>>>()?;
    let ages = [now_ms.saturating_sub(health_ms), now_ms.saturating_sub(waiting_ms)];
    let oldest = ages[0].max(ages[1]);
    if oldest > policy.unknown_ms || ages[0].min(ages[1]) < -policy.fresh_ms {
        return Err(Reason::Old);
    }
    let (mut groups, mut strangers) = (Groups::default(), BTreeSet::new());
    for (entry, origin) in entries.iter().zip(origins) {
        let kind = text(&entry["kind"])?;
        let Some(rule) = kinds.decision.get(&kind) else {
            if !kinds.notice.contains(&kind) { strangers.insert(kind); }
            continue;
        };
        let rows = list(&entry["sample"])?.iter().map(|path| Ok(Row { path: text(path)?, kept: None })).collect::<Found<Vec<_>>>()?;
        let files = if rule.files == Counted::Reason { stated(&text(&entry["reason"])?)? } else { whole(&entry["count"])?.max(rows.len() as u64) };
        groups.add(&kind, origin, moment(&entry["sinceMs"])?, files, rows);
    }
    for (row, origin) in held.iter().zip(theirs) {
        groups.add("held", origin, moment(&row["sinceMs"])?, 1, vec![Row { path: text(&row["path"])?, kept: kept(&row["kept"])? }]);
    }
    let decisions = groups.oldest_first();
    let paths = list(&waiting["unsent"])?.iter().map(|row| text(&row["path"])).collect::<Found<Vec<_>>>()?;
    let total = &waiting["total"];
    let unsent = Unsent { files: whole(&total["unsent"])?, paths };
    let unnamed = whole(&total["held"])?.checked_sub(held.len() as u64).ok_or(Reason::Damaged)?;
    if unsent.files < unsent.paths.len() as u64 {
        return Err(Reason::Damaged);
    }
    let files = decisions.iter().fold(unnamed, |sum, group| sum.saturating_add(group.files));
    let (full, looking) = (entries.len() >= policy.full_at, !waiting["complete"].as_bool().ok_or(Reason::Damaged)?);
    if files == 0 && (full || looking) {
        return Err(if looking { Reason::Starting } else { Reason::Full });
    }
    let minutes = if oldest > policy.fresh_ms { (oldest / 60_000).unsigned_abs() } else { 0 };
    Ok(Known { minutes, files, at_least: full || looking, unnamed, decisions, unrecognized: strangers.into_iter().collect(), unsent, keys: whole(&total["keys"])?, joined: joined_lately(joined, now_ms) })
}
'''
W['🗣️lines/🦀️.rs']='''//! 🗣️ The lines one reading shows; none when nothing waits and nothing is to be told.

use super::model::{Reading, Reason};
use super::rules::rules;

/// 🌐️ The languages of the sentences. There is no default: whoever asks names one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Language {
    English,
    German,
}

fn say(key: &str, language: Language, values: &[(&str, &str)]) -> String {
    let text = &rules().texts[key];
    let mut rest = match language {
        Language::English => text.en.as_str(),
        Language::German => text.de.as_str(),
    };
    let mut said = String::new();
    while let Some((before, after)) = rest.split_once('{') {
        let (name, tail) = after.split_once('}').unwrap_or((after, ""));
        said.push_str(before);
        said.push_str(values.iter().find(|(known, _)| *known == name).map_or("", |(_, value)| *value));
        rest = tail;
    }
    said + rest
}

/// 📢️ The lines in one language, the waiting files first.
pub fn lines(reading: &Reading, language: Language) -> Vec<String> {
    let known = match reading {
        Reading::Known(known) => known,
        Reading::Unknown { reason } => {
            let key = match reason {
                Reason::Missing => "missing",
                Reason::Damaged => "damaged",
                Reason::Old => "old",
                Reason::Full => "full",
                Reason::Starting => "starting",
            };
            return vec![say("unknown", language, &[("reason", &say(key, language, &[]))])];
        }
    };
    let counted = |key: &str, files: u64| say(key, language, &[("files", &files.to_string())]);
    let mut shown = Vec::new();
    if known.at_least {
        shown.push(counted("atLeast", known.files));
    } else if known.files > 0 {
        shown.push(counted(if known.files == 1 { "one" } else { "many" }, known.files));
    }
    for (one, many, files) in [("unsentOne", "unsentMany", known.unsent.files), ("keysOne", "keysMany", known.keys), ("joinedOne", "joinedMany", known.joined.len() as u64)] {
        if files > 0 {
            shown.push(counted(if files == 1 { one } else { many }, files));
        }
    }
    if !known.unrecognized.is_empty() {
        shown.push(say("unrecognized", language, &[("kinds", &known.unrecognized.join(", "))]));
    }
    if let Some(first) = shown.first_mut().filter(|_| known.minutes > 0) {
        *first = say(if known.minutes == 1 { "agedOne" } else { "agedMany" }, language, &[("line", first.as_str()), ("minutes", &known.minutes.to_string())]);
    }
    shown
}
'''
W['🧪️tests/🔬️unit/🦀️.rs']='''//! 🧪️ The shared cases through a source in memory and through real files, and the limits of what this module may know and say.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const CASES: &str = include_str!("../🧫️fixtures/🔣️.json");
const SCHEMA: &str = include_str!("../../🧬️schema/🔣️.json");

struct Memory(BTreeMap<Record, Vec<u8>>);

impl Source for Memory {
    fn record(&self, record: Record) -> Result<Vec<u8>, Fault> {
        self.0.get(&record).cloned().ok_or(Fault::Missing)
    }
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("waiting-decisions-{name}-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".cache/f")).unwrap();
        Self(root)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cases() -> Vec<Value> {
    let document: Value = serde_json::from_str(CASES).unwrap();
    document["cases"].as_array().unwrap().clone()
}

fn records(case: &Value) -> BTreeMap<Record, Vec<u8>> {
    let bytes = |body: &Value| match (body.get("$raw"), body.get("$bytes")) {
        (Some(raw), _) => raw.as_str().unwrap().as_bytes().to_vec(),
        (_, Some(length)) => vec![b' '; length.as_u64().unwrap() as usize],
        _ => serde_json::to_vec(body).unwrap(),
    };
    [(Record::Health, "health"), (Record::Waiting, "waiting"), (Record::Joined, "joined")].into_iter().filter(|(_, name)| !case[*name].is_null()).map(|(record, name)| (record, bytes(&case[name]))).collect()
}

fn agrees(case: &Value, found: &Reading, source: &str) {
    let (name, value) = (&case["name"], serde_json::to_value(found).unwrap());
    assert_eq!(value, case["reading"], "{name} ({source})");
    OwnedJsonSchemaValidator::compile(SCHEMA).unwrap().validate_json(&value.to_string()).unwrap();
    for (language, key) in [(Language::English, "en"), (Language::German, "de")] {
        let expected: Vec<&str> = case["lines"].as_array().unwrap().iter().map(|line| line[key].as_str().unwrap()).collect();
        assert_eq!(lines(found, language), expected, "{name} ({source}, {key})");
    }
}

#[test]
fn every_case_reads_the_same_from_memory_and_from_files() {
    let cases = cases();
    assert!(cases.len() >= 47);
    for (index, case) in cases.iter().enumerate() {
        let (now_ms, records) = (case["nowMs"].as_i64().unwrap(), records(case));
        let folder = Folder::new(&format!("case-{index}"));
        for (record, name) in [(Record::Health, "health.json"), (Record::Waiting, "waiting.json"), (Record::Joined, "joined.json")] {
            if let Some(bytes) = records.get(&record) {
                std::fs::write(folder.0.join(".cache/f").join(name), bytes).unwrap();
            }
        }
        agrees(case, &read(&Memory(records), now_ms), "memory");
        agrees(case, &read(&Store::new(&folder.0), now_ms), "files");
    }
}

#[test]
fn a_record_that_is_no_file_is_unknown_and_never_nothing() {
    let folder = Folder::new("no-file");
    assert_eq!(read(&Store::new(&folder.0), 0), Reading::Unknown { reason: Reason::Missing });
    std::fs::create_dir_all(folder.0.join(".cache/f/health.json")).unwrap();
    assert_eq!(read(&Store::new(&folder.0), 0), Reading::Unknown { reason: Reason::Damaged });
}

#[test]
fn a_needed_field_that_is_absent_makes_the_number_unknown() {
    let case = cases().into_iter().find(|case| case["name"] == "three-files").unwrap();
    let now_ms = case["nowMs"].as_i64().unwrap();
    for (record, pointer, field) in [("health", "/findings/0", "count"), ("health", "/findings/0", "sample"), ("health", "/findings/0", "sinceMs"), ("health", "/findings/0", "kind"), ("waiting", "", "held"), ("waiting", "", "total"), ("waiting", "", "unsent"), ("waiting", "", "complete")] {
        let mut damaged = case.clone();
        assert!(damaged[record].pointer_mut(pointer).unwrap().as_object_mut().unwrap().remove(field).is_some(), "{record}{pointer}/{field}");
        assert_eq!(read(&Memory(records(&damaged)), now_ms), Reading::Unknown { reason: Reason::Damaged }, "{record}{pointer}/{field}");
    }
}

#[test]
fn no_sentence_names_a_command_that_confirms_or_discards() {
    for command in ["replica confirm", "--discard", "release-set"] {
        assert!(!SCHEMA.contains(command), "{command}");
    }
}

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn only_the_store_of_this_module_names_the_records_of_waiting_and_joined_files() {
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let mut found = Vec::new();
    sources(module.parent().unwrap(), &mut found);
    let naming: Vec<PathBuf> = found.into_iter().filter(|path| !path.starts_with(module.join("🧪️tests"))).filter(|path| std::fs::read_to_string(path).is_ok_and(|text| text.contains("\\"waiting.json\\"") || text.contains("\\"joined.json\\""))).collect();
    assert_eq!(naming, [module.join("📂️store").join("🦀️.rs")]);
}
'''
W['📦️packages/🦀️rust/Cargo.toml']='''[package]
workspace = "../../../../../../../.."
name = "semio-framework-repo-dashboard-waiting-decisions"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "repo dashboard waiting decisions: the files of this person the file sync of this machine holds back until they decide"

[package.metadata.semio]
role = "tool"
id = "repo-dashboard-waiting-decisions"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 131072
maxSourceFiles = 16
maxActiveLines = 2000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }

[dev-dependencies]
semio-framework-schema-validator = { workspace = true }
'''
W['📦️packages/🦀️rust/📋️project.json']='''{
  "name": "@semio-tech/repo-dashboard-waiting-decisions-rs",
  "tags": [
    "scope:framework",
    "language:rust"
  ]
}
'''
for p,t in W.items():
    f=H/'tree'/M/p;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(t,encoding='utf8')
j=H/'stage.json';d=json.loads(j.read_text());d['bases']={p:None for p in sorted(str(f.relative_to(H/'tree')) for f in (H/'tree').rglob('*') if f.is_file())}
d['title']='NOT FOR LANDING YET: files that wait for the person\'s decision, contract, shared cases and the Rust reader; not registered in the root manifest, never compiled'
j.write_text(json.dumps(d,ensure_ascii=False,indent=1));print(len(d['bases']),'files')
