//! 🗑️ The delete ledger of the store in Rust, the twin of `./🟦️.ts`: the audit record of every published delete batch with one row per path (so the blob of a deleted file stays reachable for the 24 h trash and a restore finds it) and the declared intents.
//! @see ../🧬️schema/🔣️.json `Batch`, `Row`, `Intent`

use super::Intent;
use semio_framework_replica_journal::store::{ensure_directory, store_paths};
use serde_json::{json, Value};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, sync::LazyLock};

const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

static AUDIT: LazyLock<(String, u64)> = LazyLock::new(|| { let value = &serde_json::from_str::<Value>(SCHEMA).expect("breaker schema")["definitions"]["AuditLog"]["const"]; (value["fileName"].as_str().expect("fileName").to_owned(), value["rotationBytes"].as_u64().expect("rotationBytes")) });

static RETENTION: LazyLock<u64> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("breaker schema")["definitions"]["Trash"]["const"]["retentionMilliseconds"].as_u64().expect("retentionMilliseconds"));

/// 🗑️ How long a deleted file stays restorable.
pub fn trash_retention_ms() -> u64 { *RETENTION }

/// 🧾️ The audit record of one published delete batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch { pub id: String, pub origin: String, pub machine: String, pub pid: u64, pub reason: String, pub wall_ms: u64, pub count: u64, pub sample: Vec<String>, pub process: Option<String>, pub intent: Option<String>, pub note: Option<String> }

/// 🗑️ The kind of a deleted entry: what a restore must recreate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowKind { File { executable: bool }, Link { target: String }, None }

/// 🗑️ One deleted path of a batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row { pub path: String, pub base: Option<String>, pub kind: RowKind }

impl Batch {
    /// 📤️ The JSON object of the batch.
    pub fn to_value(&self) -> Value {
        let mut value = json!({"version": 1, "id": self.id, "origin": self.origin, "machine": self.machine, "pid": self.pid, "reason": self.reason, "wallMs": self.wall_ms, "count": self.count, "sample": self.sample});
        if let Some(note) = &self.note { value["note"] = json!(note); }
        if let Some(process) = &self.process { value["process"] = json!(process); }
        if let Some(intent) = &self.intent { value["intent"] = json!(intent); }
        value
    }

    /// 📥️ The batch of its JSON object, `None` when it is not closed.
    pub fn from_value(value: &Value) -> Option<Batch> {
        let text = |key: &str| value[key].as_str().map(str::to_owned);
        let reason = text("reason").filter(|reason| matches!(reason.as_str(), "within-limits" | "intent" | "confirmed"))?;
        Some(Batch { id: text("id")?, origin: text("origin")?, machine: text("machine").filter(|machine| !machine.is_empty())?, pid: value["pid"].as_u64()?, reason, wall_ms: value["wallMs"].as_u64()?, count: value["count"].as_u64()?, sample: value["sample"].as_array()?.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect(), process: text("process"), intent: text("intent"), note: text("note") })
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

/// 🛟️ Hands every content hash that a batch of the retention window names to `add`: the reclaim of blobs keeps these blobs. Returns the number of batches read; a batch with a damaged row is an error, because the reclaim must not go on with a trash it cannot read.
pub fn trash_hashes(store: &Path, now_ms: u64, retention_ms: u64, add: &mut dyn FnMut(&str)) -> io::Result<u64> {
    let mut batches = 0;
    for batch in list_batches(store, now_ms.saturating_sub(retention_ms), None) {
        let Ok(text) = fs::read_to_string(batch_directory(store, &batch.origin).join(format!("{}.jsonl", batch.id))) else { continue };
        batches += 1;
        for line in text.lines().skip(1).filter(|line| !line.is_empty()) {
            let row = serde_json::from_str::<Value>(line).ok().as_ref().and_then(Row::from_value).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("Closed delete batch required: {}", batch.id)))?;
            if let Some(base) = &row.base { add(base); }
        }
    }
    Ok(batches)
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
    if intent.revert { value["kind"] = json!("revert"); }
    write_atomic(&directory, &format!("{}.json", intent.id), &value.to_string())
}

/// 📖️ The intents of an origin that are not expired at `now_ms`; a damaged file is skipped.
pub fn read_intents(store: &Path, origin: &str, now_ms: u64) -> Vec<Intent> {
    let directory = intent_directory(store, origin);
    names(&directory).into_iter().filter(|name| name.ends_with(".json")).filter_map(|name| {
        let value: Value = serde_json::from_str(&fs::read_to_string(directory.join(name)).ok()?).ok()?;
        let intent = Intent { id: value["id"].as_str()?.to_owned(), origin: value["origin"].as_str()?.to_owned(), prefix: value["prefix"].as_str()?.to_owned(), maximum: value["maximum"].as_u64()?, wall_ms: value["wallMs"].as_u64()?, until_ms: value["untilMs"].as_u64()?, reason: value["reason"].as_str()?.to_owned(), agent: value["agent"].as_str().map(str::to_owned), revert: match value["kind"].as_str() { None | Some("delete") => false, Some("revert") => true, Some(_) => return None } };
        (intent.until_ms > now_ms).then_some(intent)
    }).collect()
}

/// 🧾️ One line of the audit log of the daemon: which decision, for which origin, on which machine and daemon process, how many deletes and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision { pub wall_ms: u64, pub kind: String, pub origin: String, pub machine: String, pub pid: u64, pub count: u64, pub reason: String, pub sample: Vec<String> }

impl Decision {
    /// 📤️ The JSON object of the decision.
    pub fn to_value(&self) -> Value { json!({"version": 1, "wallMs": self.wall_ms, "kind": self.kind, "origin": self.origin, "machine": self.machine, "pid": self.pid, "count": self.count, "reason": self.reason, "sample": self.sample}) }

    /// 📥️ The decision of its JSON object, `None` when it is not closed.
    pub fn from_value(value: &Value) -> Option<Decision> {
        let text = |key: &str| value[key].as_str().map(str::to_owned);
        let kind = text("kind").filter(|kind| matches!(kind.as_str(), "paused" | "vacant" | "quarantined" | "released" | "confirmed" | "discarded"))?;
        let object = value.as_object()?;
        if object.len() != 9 || value["version"] != 1 || text("machine").is_none_or(|machine| machine.is_empty()) { return None; }
        let sample: Vec<String> = value["sample"].as_array()?.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect();
        if sample.len() > 5 { return None; }
        Some(Decision { wall_ms: value["wallMs"].as_u64()?, kind, origin: text("origin")?, machine: text("machine")?, pid: value["pid"].as_u64()?, count: value["count"].as_u64()?, reason: text("reason").filter(|reason| !reason.is_empty() && reason.len() <= 64)?, sample })
    }
}

/// 🖥️ The machine a record names: the host name of the process that writes it.
pub fn machine() -> String {
    static HOST: LazyLock<String> = LazyLock::new(|| {
        let named = |name: String| { let name = name.trim().to_owned(); (!name.is_empty()).then_some(name) };
        std::env::var("HOSTNAME").ok().and_then(named)
            .or_else(|| std::env::var("COMPUTERNAME").ok().and_then(named))
            .or_else(|| fs::read_to_string("/etc/hostname").ok().and_then(named))
            .or_else(|| std::process::Command::new("hostname").output().ok().and_then(|output| String::from_utf8(output.stdout).ok()).and_then(named))
            .unwrap_or_else(|| "unknown".to_owned())
    });
    HOST.clone()
}

/// 📂️ Where the audit log of the decisions of the daemon lives, below its state directory.
pub fn audit_path(directory: &Path) -> PathBuf { directory.join(&AUDIT.0) }

/// ✍️ Appends one decision to the audit log of the daemon; the log rotates to `.1` at its size limit.
pub fn append_decision(directory: &Path, decision: &Decision) -> io::Result<()> {
    if Decision::from_value(&decision.to_value()).is_none() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Closed delete decision required")); }
    fs::create_dir_all(directory)?;
    let file = audit_path(directory);
    if fs::metadata(&file).is_ok_and(|info| info.len() >= AUDIT.1) { fs::rename(&file, format!("{}.1", file.display()))?; }
    let mut handle = fs::OpenOptions::new().append(true).create(true).open(&file)?;
    writeln!(handle, "{}", decision.to_value())
}

/// 📖️ The newest `limit` decisions of the audit log, oldest first; a damaged line is skipped.
pub fn read_decisions(directory: &Path, limit: usize) -> Vec<Decision> {
    let file = audit_path(directory);
    let mut found: Vec<Decision> = [PathBuf::from(format!("{}.1", file.display())), file].iter().flat_map(|path| fs::read_to_string(path).unwrap_or_default().lines().filter_map(|line| Decision::from_value(&serde_json::from_str(line).ok()?)).collect::<Vec<_>>()).collect();
    let skip = found.len().saturating_sub(limit);
    found.drain(..skip);
    found
}
