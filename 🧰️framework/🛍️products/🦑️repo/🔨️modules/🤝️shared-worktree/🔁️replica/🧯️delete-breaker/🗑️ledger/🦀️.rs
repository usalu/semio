//! 🗑️ The delete ledger of the store in Rust, the twin of `./🟦️.ts`: the audit record of every published delete batch with one row per path (so the blob of a deleted file stays reachable for the 24 h trash and a restore finds it) and the declared intents.
//! @see ../🧬️schema/🔣️.json `Batch`, `Row`, `Intent`

use super::Intent;
use semio_framework_replica_journal::store::{ensure_directory, store_paths};
use serde_json::{json, Value};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, sync::LazyLock};

const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

static RETENTION: LazyLock<u64> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("breaker schema")["definitions"]["Trash"]["const"]["retentionMilliseconds"].as_u64().expect("retentionMilliseconds"));

/// 🗑️ How long a deleted file stays restorable.
pub fn trash_retention_ms() -> u64 { *RETENTION }

/// 🧾️ The audit record of one published delete batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch { pub id: String, pub origin: String, pub wall_ms: u64, pub count: u64, pub sample: Vec<String>, pub process: Option<String>, pub intent: Option<String> }

/// 🗑️ The kind of a deleted entry: what a restore must recreate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowKind { File { executable: bool }, Link { target: String }, None }

/// 🗑️ One deleted path of a batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row { pub path: String, pub base: Option<String>, pub kind: RowKind }

impl Batch {
    /// 📤️ The JSON object of the batch.
    pub fn to_value(&self) -> Value {
        let mut value = json!({"version": 1, "id": self.id, "origin": self.origin, "wallMs": self.wall_ms, "count": self.count, "sample": self.sample});
        if let Some(process) = &self.process { value["process"] = json!(process); }
        if let Some(intent) = &self.intent { value["intent"] = json!(intent); }
        value
    }

    /// 📥️ The batch of its JSON object, `None` when it is not closed.
    pub fn from_value(value: &Value) -> Option<Batch> {
        let text = |key: &str| value[key].as_str().map(str::to_owned);
        Some(Batch { id: text("id")?, origin: text("origin")?, wall_ms: value["wallMs"].as_u64()?, count: value["count"].as_u64()?, sample: value["sample"].as_array()?.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect(), process: text("process"), intent: text("intent") })
    }
}

impl Row {
    /// 📤️ The JSON object of the row.
    pub fn to_value(&self) -> Value {
        match &self.kind {
            RowKind::File { executable } => json!({"path": self.path, "base": self.base, "kind": "file", "executable": executable}),
            RowKind::Link { target } => json!({"path": self.path, "base": self.base, "kind": "link", "target": target}),
            RowKind::None => json!({"path": self.path, "base": self.base, "kind": "none"}),
        }
    }

    /// 📥️ The row of its JSON object, `None` when it is not closed.
    pub fn from_value(value: &Value) -> Option<Row> {
        let allowed: &[&str] = match value["kind"].as_str()? { "file" => &["path", "base", "kind", "executable"], "link" => &["path", "base", "kind", "target"], _ => &["path", "base", "kind"] };
        if value.as_object()?.keys().any(|key| !allowed.contains(&key.as_str())) { return None; }
        let base = match &value["base"] { Value::Null => None, Value::String(hash) if hash.len() == 64 && hash.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) => Some(hash.clone()), _ => return None };
        if base.is_some() && value["kind"] != "file" { return None; }
        let kind = match value["kind"].as_str()? { "file" => RowKind::File { executable: value["executable"].as_bool()? }, "link" => RowKind::Link { target: value["target"].as_str()?.to_owned() }, "none" => RowKind::None, _ => return None };
        let path = value["path"].as_str()?;
        if path.split('/').any(|part| part.is_empty() || part == "." || part == "..") { return None; }
        Some(Row { path: path.to_owned(), base, kind })
    }
}

/// 📂️ Where the batches of an origin live in the store.
pub fn batch_directory(store: &Path, origin: &str) -> PathBuf { store_paths(store).root.join("deletes").join(origin) }

/// 📂️ Where the declared intents of an origin live in the store.
pub fn intent_directory(store: &Path, origin: &str) -> PathBuf { store_paths(store).root.join("intents").join(origin) }

/// 🧾️ The identifier of a batch: thirteen digits of the wall clock, then a suffix, so the names sort by time.
pub fn new_batch_id(wall_ms: u64) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |span| span.subsec_nanos());
    format!("{wall_ms:013}-{:06x}", (nanos ^ std::process::id()) & 0xff_ffff)
}

fn write_atomic(directory: &Path, name: &str, text: &str) -> io::Result<()> {
    let temporary = directory.join(format!("{name}.{}.tmp", std::process::id()));
    let result = (|| { let mut handle = fs::File::create(&temporary)?; handle.write_all(text.as_bytes())?; handle.sync_all()?; fs::rename(&temporary, directory.join(name)) })();
    if result.is_err() { let _ = fs::remove_file(&temporary); }
    result
}

/// ✍️ Publishes the audit record of a delete batch with one row per path, before its delete events are appended.
pub fn write_batch(store: &Path, batch: &Batch, rows: &[Row]) -> io::Result<()> {
    let directory = batch_directory(store, &batch.origin);
    ensure_directory(store, &directory)?;
    let mut text = format!("{}\n", batch.to_value());
    for row in rows { text.push_str(&format!("{}\n", row.to_value())); }
    write_atomic(&directory, &format!("{}.jsonl", batch.id), &text)
}

fn names(directory: &Path) -> Vec<String> { fs::read_dir(directory).into_iter().flatten().flatten().map(|item| item.file_name().to_string_lossy().into_owned()).collect() }

fn stamp(name: &str) -> Option<u64> { if name.ends_with(".jsonl") && name.len() > 13 { name[..13].parse().ok() } else { None } }

/// 📖️ The header of every batch of the retention window, newest first.
pub fn list_batches(store: &Path, since_ms: u64, origin: Option<&str>) -> Vec<Batch> {
    let root = store_paths(store).root.join("deletes");
    let mut found = vec![];
    for name in origin.map_or_else(|| names(&root), |origin| vec![origin.to_owned()]) {
        for file in names(&root.join(&name)) {
            if stamp(&file).is_none_or(|at| at < since_ms) { continue; }
            let Ok(text) = fs::read_to_string(root.join(&name).join(&file)) else { continue };
            if let Some(batch) = text.lines().next().and_then(|line| serde_json::from_str::<Value>(line).ok()).as_ref().and_then(Batch::from_value) { found.push(batch); }
        }
    }
    found.sort_by(|left, right| right.id.cmp(&left.id));
    found
}

/// 📖️ The batch and its rows; a damaged row ends the batch.
pub fn read_batch(store: &Path, origin: &str, id: &str) -> Option<(Batch, Vec<Row>)> {
    let text = fs::read_to_string(batch_directory(store, origin).join(format!("{id}.jsonl"))).ok()?;
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let batch = Batch::from_value(&serde_json::from_str(lines.next()?).ok()?)?;
    let rows = lines.map_while(|line| Row::from_value(&serde_json::from_str(line).ok()?)).collect();
    Some((batch, rows))
}

/// 🛟️ Hands every content hash that a batch of the retention window names to `add`: the reclaim of blobs keeps these blobs. Returns the number of batches read.
pub fn trash_hashes(store: &Path, now_ms: u64, retention_ms: u64, add: &mut dyn FnMut(&str)) -> u64 {
    let mut batches = 0;
    for batch in list_batches(store, now_ms.saturating_sub(retention_ms), None) {
        let Some((_, rows)) = read_batch(store, &batch.origin, &batch.id) else { continue };
        batches += 1;
        for row in rows { if let Some(base) = &row.base { add(base); } }
    }
    batches
}

/// 🧹️ Removes the batch records older than the retention.
pub fn prune_batches(store: &Path, now_ms: u64, retention_ms: u64) -> u64 {
    let root = store_paths(store).root.join("deletes");
    let mut removed = 0;
    for origin in names(&root) {
        for file in names(&root.join(&origin)) {
            if stamp(&file).is_some_and(|at| at < now_ms.saturating_sub(retention_ms)) && fs::remove_file(root.join(&origin).join(&file)).is_ok() { removed += 1; }
        }
    }
    removed
}

/// ✍️ Declares an intent in the store.
pub fn write_intent(store: &Path, intent: &Intent) -> io::Result<()> {
    if intent.prefix.split('/').any(|part| part.is_empty() || part == "." || part == "..") { return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("Declared intent prefix required: {}", intent.prefix))); }
    let directory = intent_directory(store, &intent.origin);
    ensure_directory(store, &directory)?;
    let mut value = json!({"version": 1, "id": intent.id, "origin": intent.origin, "prefix": intent.prefix, "maximum": intent.maximum, "wallMs": intent.wall_ms, "untilMs": intent.until_ms, "reason": intent.reason});
    if let Some(agent) = &intent.agent { value["agent"] = json!(agent); }
    write_atomic(&directory, &format!("{}.json", intent.id), &value.to_string())
}

/// 📖️ The intents of an origin that are not expired at `now_ms`; a damaged file is skipped.
pub fn read_intents(store: &Path, origin: &str, now_ms: u64) -> Vec<Intent> {
    let directory = intent_directory(store, origin);
    names(&directory).into_iter().filter(|name| name.ends_with(".json")).filter_map(|name| {
        let value: Value = serde_json::from_str(&fs::read_to_string(directory.join(name)).ok()?).ok()?;
        let intent = Intent { id: value["id"].as_str()?.to_owned(), origin: value["origin"].as_str()?.to_owned(), prefix: value["prefix"].as_str()?.to_owned(), maximum: value["maximum"].as_u64()?, wall_ms: value["wallMs"].as_u64()?, until_ms: value["untilMs"].as_u64()?, reason: value["reason"].as_str()?.to_owned(), agent: value["agent"].as_str().map(str::to_owned) };
        (intent.until_ms > now_ms).then_some(intent)
    }).collect()
}
