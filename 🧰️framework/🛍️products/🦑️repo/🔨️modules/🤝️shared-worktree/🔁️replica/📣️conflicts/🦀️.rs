//! 📣️ The conflict ledger of a replica, twin of `🟦️.ts`: when an edit loses against another version its bytes are stored by hash in the shared store, the loss is appended durably to the local ledger `<worktree>/.cache/f/conflicts.json` and the ledger is published as `origins/<origin>/conflicts.json`, byte for byte as the TypeScript replica writes it, so `repo replica conflicts` lists the records of both engines.
//! @see ./🧬️schema/🔣️.json
//! @see ./🧪️tests/🐍️.py
//! The blob reclaim (`semio-framework-compaction`) keeps the blob of every retrievable record of a published ledger, so the bytes of an unacknowledged record outlive every head and event. An acknowledged record keeps its blob until the record itself leaves the ledger: past the soft limit acknowledged records go first (oldest first) and with the record its blob becomes unreferenced; an unacknowledged record never leaves.

use semio_framework_hash::sha256_hex;
use semio_framework_replica_journal::{blob::{barrier, blob_path, copy_verified, store_blob, CopyOptions, StoreOptions}, store::{list_origins, replace_origin_file, store_paths}, Error as JournalError, Language};
use serde_json::Value;
use std::{collections::HashSet, fs, io::{self, Write}, path::{Path, PathBuf}, rc::Rc, sync::{atomic::{AtomicU64, Ordering}, LazyLock, Mutex}};

/// 🔢️ Records a ledger keeps before acknowledged ones leave (`Limits` of the schema).
pub const SOFT_LIMIT: usize = 1000;

/// 🛑️ Unacknowledged records at which `record_conflict` refuses, so the caller replaces nothing (`Limits` of the schema).
pub const HARD_LIMIT: usize = 5000;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("conflict schema"));
static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("📖️texts/🔣️.json")).expect("conflict texts"));
static TURN: Mutex<()> = Mutex::new(());
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// 🧭️ Why the edit lost (`Reason` of the schema).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { Clash, StaleFile, ReplayedHistory }

impl Reason {
    pub fn text(self) -> &'static str { match self { Reason::Clash => "clash", Reason::StaleFile => "stale-file", Reason::ReplayedHistory => "replayed-history" } }
    fn parse(text: &str) -> Option<Self> { [Reason::Clash, Reason::StaleFile, Reason::ReplayedHistory].into_iter().find(|reason| reason.text() == text) }
}

/// 🏆️ What the winner did to the path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinnerOperation { Put, Delete, Link, Structure }

impl WinnerOperation {
    pub fn text(self) -> &'static str { match self { WinnerOperation::Put => "put", WinnerOperation::Delete => "delete", WinnerOperation::Link => "link", WinnerOperation::Structure => "structure" } }
}

/// 🧳️ The bytes that lost: in memory or in a file; they are verified against `loser_sha256` before anything is recorded.
pub enum Losing<'a> { Bytes(&'a [u8]), File(&'a Path) }

/// 🏠️ Where and for whom a replica keeps its ledger: the local state directory (`<worktree>/.cache/f`), the shared store, the origin and the clock.
#[derive(Clone)]
pub struct Home { pub directory: PathBuf, pub store: PathBuf, pub origin: String, pub now: Rc<dyn Fn() -> u64> }

/// 📝️ One lost edit to record.
pub struct Input<'a> {
    pub path: &'a str,
    pub loser_origin: &'a str,
    pub loser_sha256: &'a str,
    pub loser_bytes: u64,
    pub winner_origin: &'a str,
    pub winner_hlc: &'a str,
    pub winner_operation: WinnerOperation,
    pub winner_sha256: Option<&'a str>,
    pub base_sha256: Option<&'a str>,
    pub reason: Reason,
    pub losing: Losing<'a>,
}

/// ✅️ What `record_conflict` did: the record was there before (`duplicate`), how many records wait for an acknowledgement, whether that is past the soft limit and whether the local ledger had to be rebuilt from the store copy.
#[derive(Debug, PartialEq, Eq)]
pub struct Recorded { pub duplicate: bool, pub unacknowledged: usize, pub over_soft_limit: bool, pub recovered: bool }

/// 🚫️ Why nothing was recorded: the caller replaces nothing, and the same call again completes a record that is already in the local ledger.
#[derive(Debug)]
pub enum Error {
    Full { origin: String, unacknowledged: usize, limit: usize },
    Mismatch { path: String, sha256: String },
    Store(String),
    Local(String),
    Cancelled,
}

impl Error {
    /// 🗣️ The message in the requested language.
    pub fn message(&self, language: Language) -> String {
        match self {
            Error::Full { origin, unacknowledged, limit } => text("conflicts.full", language, &[("origin", origin), ("count", &unacknowledged.to_string()), ("limit", &limit.to_string())]),
            Error::Mismatch { path, sha256 } => text("conflicts.mismatch", language, &[("path", path), ("sha", &sha256[..12.min(sha256.len())])]),
            Error::Store(reason) => text("conflicts.store", language, &[("reason", reason)]),
            Error::Local(reason) => text("conflicts.local", language, &[("reason", reason)]),
            Error::Cancelled => text("conflicts.cancelled", language, &[]),
        }
    }
}

impl std::fmt::Display for Error { fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str(&self.message(Language::En)) } }

impl From<JournalError> for Error { fn from(error: JournalError) -> Self { match error { JournalError::Cancelled => Error::Cancelled, other => Error::Store(other.message(Language::En)) } } }

impl From<io::Error> for Error { fn from(error: io::Error) -> Self { Error::Local(error.to_string()) } }

/// 🗣️ A message of the texts file with its `{name}` placeholders filled.
pub fn text(key: &str, language: Language, variables: &[(&str, &str)]) -> String {
    let mut message = TEXTS["messages"][key][if language == Language::En { "en" } else { "de" }].as_str().unwrap_or(key).to_owned();
    for (name, value) in variables { message = message.replace(&format!("{{{name}}}"), value); }
    message
}

fn is_origin(value: &str) -> bool { (1..=40).contains(&value.len()) && value.bytes().enumerate().all(|(at, byte)| byte.is_ascii_lowercase() || byte.is_ascii_digit() || (at > 0 && byte == b'-')) }

fn is_sha(value: &str) -> bool { value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn is_hlc(value: &str) -> bool {
    let mut parts = value.splitn(3, '-');
    let (Some(ms), Some(counter), Some(origin)) = (parts.next(), parts.next(), parts.next()) else { return false };
    ms.len() == 13 && counter.len() == 6 && ms.bytes().chain(counter.bytes()).all(|byte| byte.is_ascii_digit()) && is_origin(origin)
}

/// 📒️ One record of a ledger as the schema closes it; `kept` exists in the local ledger only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub path: String,
    pub loser_origin: String,
    pub loser_sha256: String,
    pub loser_bytes: u64,
    pub retrievable: bool,
    pub winner_origin: String,
    pub winner_hlc: String,
    pub winner_operation: String,
    pub winner_sha256: Option<String>,
    pub base_sha256: Option<Option<String>>,
    pub at_ms: u64,
    pub reason: Option<String>,
    pub kept: Option<String>,
}

fn quoted(value: &str) -> String { Value::String(value.to_owned()).to_string() }

fn optional(value: &Option<String>) -> String { value.as_deref().map_or_else(|| "null".to_owned(), quoted) }

impl Record {
    /// 🔑️ What makes two records the same loss: the path, the winning event and the lost content.
    pub fn key(&self) -> (&str, &str, &str) { (&self.path, &self.winner_hlc, &self.loser_sha256) }

    /// 🔔️ Whether the record was made after the acknowledgement at `acked_ms` (`-1`: none).
    pub fn unacknowledged(&self, acked_ms: i64) -> bool { self.at_ms as i64 > acked_ms }

    /// 🧾️ The record as one JSON object in the key order of the TypeScript writer; the local form adds `kept`.
    pub fn json(&self, local: bool) -> String {
        let mut out = format!("{{\"path\":{},\"loserOrigin\":{},\"loserSha256\":{},\"loserBytes\":{},\"retrievable\":{},\"winnerOrigin\":{},\"winnerHlc\":{},\"winnerOperation\":{},\"winnerSha256\":{}", quoted(&self.path), quoted(&self.loser_origin), quoted(&self.loser_sha256), self.loser_bytes, self.retrievable, quoted(&self.winner_origin), quoted(&self.winner_hlc), quoted(&self.winner_operation), optional(&self.winner_sha256));
        if let Some(base) = &self.base_sha256 { out.push_str(&format!(",\"baseSha256\":{}", optional(base))); }
        out.push_str(&format!(",\"atMs\":{}", self.at_ms));
        if let Some(reason) = &self.reason { out.push_str(&format!(",\"reason\":{}", quoted(reason))); }
        if local { out.push_str(&format!(",\"kept\":{}", optional(&self.kept))); }
        out.push('}');
        out
    }

    /// 📖️ Reads a record when it is closed exactly as the schema says (unknown keys, wrong types and malformed hashes, origins or event ids make it `None`).
    pub fn parse(value: &Value, local: bool) -> Option<Self> {
        let object = value.as_object()?;
        let known = ["path", "loserOrigin", "loserSha256", "loserBytes", "retrievable", "winnerOrigin", "winnerHlc", "winnerOperation", "winnerSha256", "baseSha256", "atMs", "reason"];
        if object.keys().any(|name| !known.contains(&name.as_str()) && !(local && name == "kept")) { return None; }
        let string = |name: &str| object.get(name).and_then(Value::as_str).map(str::to_owned);
        let nullable = |name: &str| -> Option<Option<String>> { match object.get(name) { None => None, Some(Value::Null) => Some(None), Some(Value::String(text)) if is_sha(text) => Some(Some(text.clone())), _ => None } };
        let (path, loser_origin, loser_sha256, winner_origin, winner_hlc, winner_operation) = (string("path")?, string("loserOrigin")?, string("loserSha256")?, string("winnerOrigin")?, string("winnerHlc")?, string("winnerOperation")?);
        let base_sha256 = match object.get("baseSha256") { None => None, Some(_) => Some(nullable("baseSha256")?) };
        let reason = match object.get("reason") { None => None, Some(Value::String(text)) if Reason::parse(text).is_some() => Some(text.clone()), _ => return None };
        let kept = match object.get("kept") { None | Some(Value::Null) => None, Some(Value::String(text)) if local => Some(text.clone()), _ => return None };
        let record = Self { path, loser_origin, loser_sha256, loser_bytes: object.get("loserBytes")?.as_u64()?, retrievable: object.get("retrievable")?.as_bool()?, winner_origin, winner_hlc, winner_operation, winner_sha256: nullable("winnerSha256")?, base_sha256, at_ms: object.get("atMs")?.as_u64()?, reason, kept };
        (!record.path.is_empty() && is_origin(&record.loser_origin) && is_sha(&record.loser_sha256) && is_origin(&record.winner_origin) && is_hlc(&record.winner_hlc) && ["put", "delete", "link", "structure"].contains(&record.winner_operation.as_str())).then_some(record)
    }
}

/// 🧮️ What appending one record to a ledger does.
#[derive(Debug, PartialEq, Eq)]
pub enum Appended { Duplicate, Full { unacknowledged: usize }, Added(Vec<Record>) }

/// ➕️ Appends one record: a loss that is in the ledger already is a `Duplicate`; at `hard` unacknowledged records the ledger is `Full` and stays as it is; otherwise the record is added and, while the ledger holds more than `soft` records, the oldest acknowledged record (`atMs <= acked_ms`) leaves; unacknowledged records never leave, the ledger grows past `soft` instead (the vectors `🧪️tests/🧫️fixtures/🔣️.json`).
pub fn append(records: &[Record], record: Record, acked_ms: i64, soft: usize, hard: usize) -> Appended {
    if records.iter().any(|held| held.key() == record.key()) { return Appended::Duplicate; }
    let unacknowledged = records.iter().filter(|held| held.unacknowledged(acked_ms)).count();
    if unacknowledged >= hard { return Appended::Full { unacknowledged }; }
    let mut next = records.to_vec();
    next.push(record);
    while next.len() > soft {
        let Some(position) = next.iter().position(|held| !held.unacknowledged(acked_ms)) else { break };
        next.remove(position);
    }
    Appended::Added(next)
}

fn local_file(home: &Home) -> PathBuf { home.directory.join("conflicts.json") }

fn ack_file(home: &Home) -> PathBuf { home.directory.join("conflicts-ack.json") }

fn write_durable(file: &Path, content: &str) -> io::Result<()> {
    let parent = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let temporary = file.with_extension(format!("json.{}.{}.tmp", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    let written = (|| { let mut handle = fs::File::create(&temporary)?; handle.write_all(content.as_bytes())?; handle.sync_all()?; drop(handle); fs::rename(&temporary, file)?; barrier(parent) })();
    if written.is_err() { let _ = fs::remove_file(&temporary); }
    written
}

fn read_ledger(content: &str, origin: &str, local: bool) -> Option<Vec<Record>> {
    let value: Value = serde_json::from_str(content).ok()?;
    let object = value.as_object()?;
    if object.keys().any(|name| !["version", "originId", "conflicts", "ackedMs", "pressure"].contains(&name.as_str())) || object.get("version")? != 1 || object.get("originId")?.as_str()? != origin { return None; }
    object.get("conflicts")?.as_array()?.iter().map(|item| Record::parse(item, local)).collect()
}

/// 🔔️ The acknowledgement time of the local ledger (`-1`: nothing acknowledged yet).
pub fn read_ack(home: &Home) -> Result<i64, Error> {
    match fs::read_to_string(ack_file(home)) {
        Ok(content) => Ok(serde_json::from_str::<Value>(&content).ok().and_then(|value| value["ackMs"].as_i64()).unwrap_or(-1)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(-1),
        Err(error) => Err(error.into()),
    }
}

/// 📚️ The records of the ledger of one origin as the store holds it (an absent, damaged or foreign ledger is empty).
pub fn read_store(store: &Path, origin: &str) -> Vec<Record> {
    fs::read_to_string(store_paths(store).origins.join(origin).join("conflicts.json")).ok().and_then(|content| read_ledger(&content, origin, false)).unwrap_or_default()
}

/// 🔭️ The records of every origin of the store (or of one), oldest first.
pub fn list_store(store: &Path, loser: Option<&str>) -> Vec<Record> {
    let origins = match loser { Some(origin) => vec![origin.to_owned()], None => list_origins(store).unwrap_or_default() };
    let mut all: Vec<Record> = origins.iter().flat_map(|origin| read_store(store, origin)).collect();
    all.sort_by(|left, right| left.at_ms.cmp(&right.at_ms).then_with(|| left.path.cmp(&right.path)));
    all
}

/// 🧷️ Every content hash a published ledger keeps retrievable; the blob reclaim treats them as referenced.
pub fn conflict_hashes(store: &Path) -> HashSet<String> {
    list_origins(store).unwrap_or_default().iter().flat_map(|origin| read_store(store, origin)).filter(|record| record.retrievable).map(|record| record.loser_sha256).collect()
}

struct Loaded { records: Vec<Record>, recovered: bool }

fn load(home: &Home) -> Result<Loaded, Error> {
    let file = local_file(home);
    match fs::read_to_string(&file) {
        Ok(content) => match read_ledger(&content, &home.origin, true) {
            Some(records) => Ok(Loaded { records, recovered: false }),
            None => {
                let aside = file.with_extension(format!("json.torn-{}", (home.now)()));
                fs::rename(&file, &aside)?;
                Ok(Loaded { records: read_store(&home.store, &home.origin), recovered: true })
            }
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => { let records = read_store(&home.store, &home.origin); Ok(Loaded { recovered: !records.is_empty(), records }) }
        Err(error) => Err(error.into()),
    }
}

/// 🧾️ The text of a ledger file in the key order of the TypeScript writer: the local form carries `kept` and nothing else, the published form carries `ackedMs` (from `acked_ms` on) and, with `pressure` (the unacknowledged count past the soft limit), the `pressure` object.
pub fn ledger_json(origin: &str, records: &[Record], local: bool, acked_ms: i64, pressure: Option<usize>) -> String {
    let mut out = format!("{{\"version\":1,\"originId\":{},\"conflicts\":[{}]", quoted(origin), records.iter().map(|record| record.json(local)).collect::<Vec<_>>().join(","));
    if !local && acked_ms >= 0 { out.push_str(&format!(",\"ackedMs\":{acked_ms}")); }
    if let Some(unacknowledged) = pressure.filter(|_| !local) { out.push_str(&format!(",\"pressure\":{{\"unacknowledged\":{unacknowledged},\"soft\":{SOFT_LIMIT},\"hard\":{HARD_LIMIT},\"full\":{}}}", unacknowledged >= HARD_LIMIT)); }
    out.push('}');
    out
}

fn publish(home: &Home, records: &[Record], acked_ms: i64) -> Result<(), Error> {
    let unacknowledged = records.iter().filter(|record| record.unacknowledged(acked_ms)).count();
    replace_origin_file(&home.store, &home.origin, "conflicts.json", &ledger_json(&home.origin, records, false, acked_ms, (unacknowledged > SOFT_LIMIT).then_some(unacknowledged)))?;
    Ok(())
}

fn store_losing(home: &Home, input: &Input<'_>) -> Result<(), Error> {
    let mismatch = || Error::Mismatch { path: input.path.to_owned(), sha256: input.loser_sha256.to_owned() };
    let (source, temporary) = match &input.losing {
        Losing::Bytes(bytes) => {
            if bytes.len() as u64 != input.loser_bytes || sha256_hex(bytes) != input.loser_sha256 { return Err(mismatch()); }
            fs::create_dir_all(&home.directory)?;
            let file = home.directory.join(format!("conflicts.{}.{}.lost", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
            fs::write(&file, bytes)?;
            (file.clone(), Some(file))
        }
        Losing::File(file) => ((*file).to_owned(), None),
    };
    let stored = store_blob(&home.store, &home.origin, &source, StoreOptions { known: Some((input.loser_sha256.to_owned(), input.loser_bytes)), ..StoreOptions::plain(&|| false) });
    if let Some(file) = temporary { let _ = fs::remove_file(file); }
    let stored = stored?;
    if stored.sha256 != input.loser_sha256 || !stored.stable { return Err(mismatch()); }
    Ok(())
}

fn validate(input: &Input<'_>, home: &Home) -> Result<(), Error> {
    let closed = !input.path.is_empty() && is_origin(input.loser_origin) && is_origin(input.winner_origin) && is_origin(&home.origin) && is_sha(input.loser_sha256) && is_hlc(input.winner_hlc) && input.winner_sha256.is_none_or(is_sha) && input.base_sha256.is_none_or(is_sha);
    if closed { Ok(()) } else { Err(Error::Mismatch { path: input.path.to_owned(), sha256: input.loser_sha256.to_owned() }) }
}

/// ✍️ Records one lost edit and returns only when all of it is done: the losing bytes are a verified blob in the shared store, the record (retrievable) is in the local ledger (temporary file, fsync, rename, directory sync) and the ledger is published atomically. The same loss again is a `duplicate` that stores the blob and the ledger once more if either is missing. An `Err` means the caller must replace nothing: the record may already be in the local ledger, and the same call again completes it. `Error::Full` (the hard limit of unacknowledged records) also publishes the ledger with its `pressure` so the refusal is visible in the fleet (`repo replica conflicts`). A torn or foreign local ledger is moved aside (`conflicts.json.torn-<ms>`, never deleted) and rebuilt from the published copy.
pub fn record_conflict(home: &Home, input: &Input<'_>) -> Result<Recorded, Error> {
    validate(input, home)?;
    let _turn = TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Loaded { records, recovered } = load(home)?;
    let acked = read_ack(home)?;
    let candidate = Record { path: input.path.to_owned(), loser_origin: input.loser_origin.to_owned(), loser_sha256: input.loser_sha256.to_owned(), loser_bytes: input.loser_bytes, retrievable: true, winner_origin: input.winner_origin.to_owned(), winner_hlc: input.winner_hlc.to_owned(), winner_operation: input.winner_operation.text().to_owned(), winner_sha256: input.winner_sha256.map(str::to_owned), base_sha256: input.base_sha256.map(|base| Some(base.to_owned())), at_ms: (home.now)(), reason: Some(input.reason.text().to_owned()), kept: None };
    let (next, duplicate) = match append(&records, candidate, acked, SOFT_LIMIT, HARD_LIMIT) {
        Appended::Full { unacknowledged } => { let _ = publish(home, &records, acked); return Err(Error::Full { origin: home.origin.clone(), unacknowledged, limit: HARD_LIMIT }); }
        Appended::Duplicate => (records, true),
        Appended::Added(next) => (next, false),
    };
    store_losing(home, input)?;
    if !duplicate || recovered { write_durable(&local_file(home), &ledger_json(&home.origin, &next, true, -1, None))?; }
    publish(home, &next, acked)?;
    let unacknowledged = next.iter().filter(|record| record.unacknowledged(acked)).count();
    Ok(Recorded { duplicate, unacknowledged, over_soft_limit: unacknowledged > SOFT_LIMIT, recovered })
}

/// 📖️ The local ledger (empty when there is none); a torn one is an error here, `record_conflict` is the function that moves it aside.
pub fn read_local(home: &Home) -> Result<Vec<Record>, Error> {
    match fs::read_to_string(local_file(home)) {
        Ok(content) => read_ledger(&content, &home.origin, true).ok_or_else(|| Error::Local("the local conflict ledger is torn".to_owned())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.into()),
    }
}

/// ✅️ Acknowledges every record so far: the acknowledgement time is written locally (`conflicts-ack.json`) and published as `ackedMs` of the ledger, so the notice stops here and the fleet sees which records may leave first. A store that cannot be reached leaves the acknowledgement local and returns the error; the next publish carries it. The blobs stay where they are until a record leaves the ledger.
pub fn acknowledge(home: &Home) -> Result<usize, Error> {
    let _turn = TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Loaded { records, .. } = load(home)?;
    let now = (home.now)();
    write_durable(&ack_file(home), &format!("{{\"version\":1,\"ackMs\":{now}}}"))?;
    publish(home, &records, now as i64)?;
    Ok(records.len())
}

/// 📥️ What `retrieve` found.
#[derive(Debug, PartialEq, Eq)]
pub enum Retrieved { Ok, Missing, Corrupt }

/// 📥️ Writes the lost bytes of a hash to a file, verified against the hash (nothing is written for a `Corrupt` blob).
pub fn retrieve(store: &Path, sha256: &str, target: &Path) -> Result<Retrieved, Error> {
    let source = blob_path(store, sha256)?;
    if !source.exists() { return Ok(Retrieved::Missing); }
    if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
    Ok(if copy_verified(&source, target, sha256, &mut CopyOptions::plain(&|| false))? { Retrieved::Ok } else { Retrieved::Corrupt })
}

/// 📐️ The limits as the schema declares them (the constants above must equal them).
pub fn schema_limits() -> (usize, usize) { let limits = &SCHEMA["definitions"]["Limits"]["const"]; (limits["soft"].as_u64().unwrap_or(0) as usize, limits["hard"].as_u64().unwrap_or(0) as usize) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
