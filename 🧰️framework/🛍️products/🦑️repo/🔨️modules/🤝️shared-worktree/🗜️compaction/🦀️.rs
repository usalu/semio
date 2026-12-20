//! 🗜️ The compaction of a whole replica store, so that joining, catching up and rebuilding cost the live paths and not the history: snapshot refs, the retirement of journal segments, the reclaim of blobs through a trash, the store-wide lock, the record and the litter sweep. Twin of `../🗜️compaction/🟦️.ts` and `fleetCompactV1` of `../🔁️replica/🧮️operations/🟦️.ts`.
//! @see ./🟦️.ts
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_journal::{
    event::{is_path, is_sha, Cursor, Entry, Operation},
    hlc::{is_hlc, is_origin},
    read::{read_event_spans, read_head},
    reclaim::reclaim_staging,
    snapshot::stream_members,
    store::{ensure_directory, segment_name, stage, store_paths},
    Cancelled, Error,
};
use semio_framework_replica_operations::{fold_store, list_origins, snapshot_of};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    fs, io,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[path = "🧲️lag-snapshot/🦀️.rs"]
pub mod lag_snapshot;

const HOUR_MS: f64 = 3_600_000.0;
const LOCK_STALE_MS: f64 = 2.0 * HOUR_MS;
const STALE_STAGING_MS: u64 = 6 * 3_600_000;
const TAIL_BYTES: u64 = 1 << 18;
const BATCH: usize = 2048;

/// 🪓️ The topology setting `replica.compaction`: everything automatic is off unless `automatic` is true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings { pub automatic: bool, pub snapshot_events: u64, pub safety_hours: u64, pub stale_hours: u64, pub catch_up_events: u64 }

impl Settings {
    /// 🧽️ Reads `Settings` of the schema from the topology JSON value; `None` when a field is missing.
    pub fn from_value(value: &Value) -> Option<Settings> {
        Some(Settings { automatic: value["automatic"].as_bool()?, snapshot_events: value["snapshotEvents"].as_u64()?, safety_hours: value["safetyHours"].as_u64()?, stale_hours: value["staleHours"].as_u64()?, catch_up_events: value["catchUpEvents"].as_u64()? })
    }
    fn safety_ms(&self) -> f64 { self.safety_hours as f64 * HOUR_MS }
    fn stale_ms(&self) -> f64 { self.stale_hours as f64 * HOUR_MS }
}

/// 🧺️ A snapshot file of the store with the cursors it covers, read from its tail.
#[derive(Clone, Debug)]
pub struct SnapshotRef { pub origin: String, pub hlc: String, pub file: PathBuf, pub bytes: u64, pub mtime_ms: f64, pub cursors: BTreeMap<String, Cursor> }

/// 🪄️ Why an origin does not hold the retirement back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker { Stale, Off, Retired, Unattested, Behind }

impl Blocker { pub fn word(self) -> &'static str { match self { Blocker::Stale => "stale", Blocker::Off => "off", Blocker::Retired => "retired", Blocker::Unattested => "unattested", Blocker::Behind => "behind" } } }

/// 🪬️ The segments of one origin that may go: `limit` is the first segment that stays, `holder` the origin whose attested cursor set it.
#[derive(Clone, Debug, PartialEq)]
pub struct OriginPlan { pub segments: Vec<u64>, pub bytes: u64, pub limit: u64, pub holder: Option<String> }

/// 🛖️ What a retirement would remove, per origin, and which origins were left out of the decision and why.
#[derive(Clone, Debug)]
pub struct RetirementPlan { pub snapshot: PathBuf, pub hlc: String, pub origins: BTreeMap<String, OriginPlan>, pub ignored: BTreeMap<String, Blocker>, pub segments: u64, pub bytes: u64 }

/// 🫧️ What a blob reclaim removed (or would remove), what it left because it is too young, how many it set aside and put back, and whether it had to stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reclaim { pub scanned: u64, pub blobs: u64, pub bytes: u64, pub pending: u64, pub pending_bytes: u64, pub restored: u64, pub aborted: bool }

fn gone(error: &Error) -> bool { matches!(error, Error::Io(io) if matches!(io.kind(), io::ErrorKind::NotFound)) }
fn check(cancelled: Cancelled<'_>) -> Result<(), Error> { if cancelled() { Err(Error::Cancelled) } else { Ok(()) } }
fn mtime_of(info: &fs::Metadata) -> f64 { info.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs_f64() * 1000.0) }
fn is_segment(name: &str) -> Option<u64> { name.strip_suffix(".jsonl").filter(|digits| digits.len() == 12 && digits.bytes().all(|byte| byte.is_ascii_digit())).and_then(|digits| digits.parse().ok()) }
fn names(directory: &Path) -> Vec<String> { fs::read_dir(directory).into_iter().flatten().flatten().map(|item| item.file_name().to_string_lossy().into_owned()).collect() }
fn ahead(left: &Cursor, right: Option<&Cursor>) -> bool { right.is_none_or(|right| left.segment > right.segment || (left.segment == right.segment && left.bytes > right.bytes)) }

fn cursors_of(value: &Value) -> Option<BTreeMap<String, Cursor>> {
    value.as_object()?.iter().map(|(origin, cursor)| Some((origin.clone(), Cursor { segment: cursor["segment"].as_u64()?, bytes: cursor["bytes"].as_u64()? })).filter(|_| is_origin(origin))).collect()
}

/// 🫐️ Reads the cursors a snapshot covers: the writer puts them last, so the tail of the file is parsed; any other layout of valid JSON is streamed instead.
pub fn read_snapshot_cursors(file: &Path) -> Option<BTreeMap<String, Cursor>> {
    let mut input = fs::File::open(file).ok()?;
    let size = input.metadata().ok()?.len();
    let length = size.min(TAIL_BYTES);
    input.seek(SeekFrom::Start(size - length)).ok()?;
    let mut tail = vec![0u8; length as usize];
    input.read_exact(&mut tail).ok()?;
    let text = String::from_utf8_lossy(&tail);
    let text = text.trim_end();
    if let (Some(at), true) = (text.rfind("\"cursors\":"), text.ends_with('}')) {
        if let Some(found) = serde_json::from_str::<Value>(&text[at + 10..text.len() - 1]).ok().as_ref().and_then(cursors_of) { return Some(found); }
    }
    let mut streamed: Option<Value> = None;
    stream_members(file, &HashSet::from(["manifest"]), &mut |outer, inner, text| { if outer == "cursors" && inner.is_none() { streamed = serde_json::from_str(text).ok(); } }, &mut |_| {}, 1 << 20, &|| false).ok()?;
    cursors_of(&streamed?)
}

/// 🍃️ Lists the snapshots of the store, newest hlc first (ties by origin), with their cursors; files without readable cursors are left out.
pub fn list_snapshots(store: &Path) -> Vec<SnapshotRef> {
    let directory = store_paths(store).snapshots;
    let mut found = Vec::new();
    for origin in names(&directory).into_iter().filter(|name| is_origin(name)) {
        for name in names(&directory.join(&origin)) {
            let Some(hlc) = name.strip_suffix(".json").filter(|stem| is_hlc(stem)) else { continue };
            let file = directory.join(&origin).join(&name);
            let (Ok(info), Some(cursors)) = (fs::metadata(&file), read_snapshot_cursors(&file)) else { continue };
            found.push(SnapshotRef { origin: origin.clone(), hlc: hlc.to_owned(), file, bytes: info.len(), mtime_ms: mtime_of(&info), cursors });
        }
    }
    found.sort_by(|left, right| right.hlc.cmp(&left.hlc).then_with(|| left.origin.cmp(&right.origin)));
    found
}

/// 🌾️ Reads a whole snapshot once without keeping it: every path and entry must be valid and the `hlc` inside must be the one in the name; returns the number of entries and reports the content hash of every `put`.
pub fn scan_snapshot(file: &Path, hlc: &str, cancelled: Cancelled<'_>, on_put: &mut dyn FnMut(&str)) -> Result<usize, Error> {
    let (mut entries, mut named, mut failed) = (0usize, None::<Value>, false);
    stream_members(file, &HashSet::from(["manifest"]), &mut |outer, inner, text| {
        if failed { return; }
        let (Some(path), "manifest") = (inner, outer) else { if outer == "hlc" { named = serde_json::from_str(text).ok(); } return; };
        match serde_json::from_str::<Value>(text).ok().and_then(|value| Entry::from_value(&value).ok()) {
            Some(entry) if is_path(path) => { entries += 1; if let Operation::Put { sha256, .. } = &entry.operation { on_put(sha256); } }
            _ => failed = true,
        }
    }, &mut |_| {}, 1 << 20, cancelled)?;
    if failed { return Err(Error::Refused("snapshot", file.display().to_string())); }
    if named.as_ref().and_then(Value::as_str) != Some(hlc) { return Err(Error::Refused("snapshot hlc", file.display().to_string())); }
    Ok(entries)
}

/// 🚿️ Estimates how many journal events lie behind `cursors`, given the heads; the origin `skip` and origins without head are not counted.
pub fn estimate_events_behind(cursors: &BTreeMap<String, Cursor>, heads: &BTreeMap<String, Option<semio_framework_replica_journal::event::Head>>, skip: Option<&str>) -> u64 {
    let capacity = semio_framework_replica_journal::segment_capacity();
    let mut total: i64 = 0;
    for (origin, head) in heads {
        let Some(head) = head else { continue };
        if skip == Some(origin.as_str()) { continue; }
        let Some(cursor) = cursors.get(origin) else { total += (head.segment * capacity + head.events) as i64; continue };
        if cursor.segment > head.segment || (cursor.segment == head.segment && cursor.bytes >= head.bytes) { continue; }
        if cursor.segment == head.segment { total += head.events as i64 - (head.events as f64 * cursor.bytes as f64 / head.bytes.max(1) as f64).floor() as i64; }
        else { total += ((head.segment - cursor.segment) * capacity + head.events) as i64; }
    }
    total.max(0) as u64
}

/// 🦘️ The jump of a replica that lags far behind the heads of the store (twin of `jumpIfFar` of the TypeScript replica, the rule is `joiner_jump` over the `JumpCase` vectors): `(probed, jump)`, where `probed` says the store heads were read and `jump` says that the newest snapshot saves at least `catch_up_events` events. The caller budgets the next probe from the completion of this one.
pub fn joiner_jump_of(store: &Path, origin: &str, cursors: &BTreeMap<String, Cursor>, tried_ms: Option<u64>, now_ms: u64, settings: &Settings) -> (bool, bool) {
    if lag_snapshot::joiner_jump(settings.automatic, now_ms, tried_ms, u64::MAX, None, settings.catch_up_events) == "skip" { return (false, false); }
    let mut heads = BTreeMap::new();
    for name in list_origins(store) { heads.insert(name.clone(), read_head(store, &name).ok().flatten()); }
    let behind = estimate_events_behind(cursors, &heads, Some(origin));
    if lag_snapshot::joiner_jump(settings.automatic, now_ms, tried_ms, behind, None, settings.catch_up_events) == "skip" { return (true, false); }
    let saves = list_snapshots(store).first().map(|newest| behind as i64 - estimate_events_behind(&newest.cursors, &heads, Some(origin)) as i64);
    (true, lag_snapshot::joiner_jump(settings.automatic, now_ms, tried_ms, behind, saves, settings.catch_up_events) == "jump")
}

/// 🧂️ Tells whether a replica with cursors `own` should jump to a snapshot with cursors `snapshot` instead of reading the journal.
pub fn snapshot_saves(own: &BTreeMap<String, Cursor>, snapshot: &BTreeMap<String, Cursor>, heads: &BTreeMap<String, Option<semio_framework_replica_journal::event::Head>>, own_origin: &str, minimum: u64) -> bool {
    estimate_events_behind(own, heads, Some(own_origin)) as i128 - estimate_events_behind(snapshot, heads, Some(own_origin)) as i128 >= minimum as i128
}

fn read_text(file: &Path) -> Result<Option<String>, Error> { match fs::read_to_string(file) { Ok(text) => Ok(Some(text)), Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None), Err(error) => Err(error.into()) } }

fn retired(store: &Path, origin: &str) -> bool {
    read_text(&store_paths(store).origins.join(origin).join("retired.json")).ok().flatten().and_then(|text| serde_json::from_str::<Value>(&text).ok()).is_some_and(|value| value["originId"] == origin && value["retired"] == true)
}

/// 🗳️ Reads who holds the retirement back: an origin whose attestation is fresh and has synchronisation on blocks with the cursors it attested; origins silent for longer than `stale_ms`, with synchronisation off, retired or never attested are left out.
pub fn read_holders(store: &Path, now: f64, stale_ms: f64, cancelled: Cancelled<'_>) -> Result<(BTreeMap<String, BTreeMap<String, Cursor>>, BTreeMap<String, Blocker>), Error> {
    let (mut holders, mut ignored) = (BTreeMap::new(), BTreeMap::new());
    for origin in list_origins(store) {
        check(cancelled)?;
        let file = store_paths(store).origins.join(&origin).join("attest.json");
        let Some(text) = read_text(&file)? else { ignored.insert(origin.clone(), if retired(store, &origin) { Blocker::Retired } else { Blocker::Unattested }); continue };
        let modified = fs::metadata(&file).map(|info| mtime_of(&info)).unwrap_or(0.0);
        let (mut wall, mut sync, mut cursors) = (modified, true, BTreeMap::new());
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            if let (Some(at), Some(on), Some(found)) = (value["wallMs"].as_u64(), value["sync"].as_bool(), cursors_of(&value["cursors"])) { wall = at as f64; sync = on; cursors = found; }
        }
        if now - wall > stale_ms { ignored.insert(origin, Blocker::Stale); }
        else if !sync { ignored.insert(origin, Blocker::Off); }
        else { holders.insert(origin, cursors); }
    }
    Ok((holders, ignored))
}

/// 🧗️ Tells whether the attestation of `origin` declares the capability `journal-gap-jump` (a replica of that code jumps over a journal gap to the newest snapshot, so the retirement need not wait for it; plain `snapshot-resume` does not suffice); a missing, unreadable or malformed attestation does not.
fn resumes(store: &Path, origin: &str) -> bool {
    read_text(&store_paths(store).origins.join(origin).join("attest.json")).ok().flatten().and_then(|text| serde_json::from_str::<Value>(&text).ok()).is_some_and(|value| value["capabilities"].as_array().is_some_and(|list| list.iter().any(|item| item == "journal-gap-jump")))
}

/// 🧱️ The origins whose journal the retirement left standing and the holder that kept it: `{origin: {holder, segment}}`, the floor being the first segment kept.
fn held_of(plan: &RetirementPlan) -> Value {
    Value::Object(plan.origins.iter().filter_map(|(origin, item)| item.holder.as_ref().map(|holder| (origin.clone(), json!({"holder": holder, "segment": item.limit})))).collect())
}

/// 🍯️ Decides which journal segments may be removed: a segment goes when it lies wholly below the snapshot's cursor, below the head segment, below every holder's attested cursor and is at least `safety_ms` old; the removable segments are always a prefix of the origin's journal. Reads only.
pub fn plan_retirement(store: &Path, snapshot: &SnapshotRef, now: f64, safety_ms: f64, stale_ms: f64, behind: Option<u64>, cancelled: Cancelled<'_>) -> Result<RetirementPlan, Error> {
    let (read, mut ignored) = read_holders(store, now, stale_ms, cancelled)?;
    let mut heads = BTreeMap::new();
    if behind.is_some() { for origin in list_origins(store) { let head = read_head(store, &origin)?; heads.insert(origin, head); } }
    let mut holders = BTreeMap::new();
    for (holder, cursors) in read { if behind.is_some_and(|limit| resumes(store, &holder) && estimate_events_behind(&cursors, &heads, Some(holder.as_str())) >= limit) { ignored.insert(holder, Blocker::Behind); } else { holders.insert(holder, cursors); } }
    let (mut origins, mut segments, mut bytes) = (BTreeMap::new(), 0u64, 0u64);
    for origin in list_origins(store) {
        check(cancelled)?;
        let Some(head) = read_head(store, &origin)? else { continue };
        let (mut limit, mut holder) = (snapshot.cursors.get(&origin).map_or(0, |cursor| cursor.segment).min(head.segment), None);
        for (other, cursors) in &holders { let floor = cursors.get(&origin).map_or(0, |cursor| cursor.segment); if floor < limit { limit = floor; holder = Some(other.clone()); } }
        let directory = store_paths(store).origins.join(&origin).join("segments");
        let mut numbers: Vec<u64> = names(&directory).iter().filter_map(|name| is_segment(name)).filter(|number| *number < limit).collect();
        numbers.sort_unstable();
        let (mut chosen, mut size) = (Vec::new(), 0u64);
        for number in numbers {
            let Ok(info) = fs::metadata(directory.join(segment_name(number))) else { break };
            if now - mtime_of(&info) < safety_ms { break; }
            chosen.push(number);
            size += info.len();
        }
        segments += chosen.len() as u64;
        bytes += size;
        origins.insert(origin, OriginPlan { segments: chosen, bytes: size, limit, holder });
    }
    Ok(RetirementPlan { snapshot: snapshot.file.clone(), hlc: snapshot.hlc.clone(), origins, ignored, segments, bytes })
}

/// 🥡️ Removes the planned segments, oldest first within each origin, after checking that the snapshot that justifies the plan still exists; returns the segments and bytes removed.
pub fn retire_segments(store: &Path, plan: &RetirementPlan, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(u64, u64)) -> Result<(u64, u64), Error> {
    fs::metadata(&plan.snapshot)?;
    let (mut segments, mut bytes, mut done) = (0u64, 0u64, 0u64);
    for (origin, item) in &plan.origins {
        let directory = store_paths(store).origins.join(origin).join("segments");
        for number in &item.segments {
            check(cancelled)?;
            let file = directory.join(segment_name(*number));
            if let Ok(info) = fs::metadata(&file) {
                match fs::remove_file(&file) { Ok(()) => { segments += 1; bytes += info.len(); } Err(error) if error.kind() == io::ErrorKind::NotFound => {} Err(error) => return Err(error.into()) }
            }
            done += 1;
            progress(done, plan.segments);
        }
    }
    Ok((segments, bytes))
}

/// 🗑️ Removes snapshots beyond the newest `keep` of the whole store that are older than the safety age; returns the files and bytes removed.
pub fn prune_snapshots(store: &Path, keep: usize, now: f64, safety_ms: f64, cancelled: Cancelled<'_>) -> Result<(u64, u64), Error> {
    let (mut files, mut bytes) = (0u64, 0u64);
    for item in list_snapshots(store).into_iter().skip(keep) {
        check(cancelled)?;
        if now - item.mtime_ms < safety_ms { continue; }
        match fs::remove_file(&item.file) { Ok(()) => { files += 1; bytes += item.bytes; } Err(error) if error.kind() == io::ErrorKind::NotFound => {} Err(error) => return Err(error.into()) }
    }
    Ok((files, bytes))
}

fn trash_of(store: &Path) -> PathBuf { store_paths(store).root.join("trash") }

fn restore_trash(store: &Path, only: Option<&[String]>) -> Result<u64, Error> {
    let trash = trash_of(store);
    let listed = match only { Some(list) => list.to_vec(), None => names(&trash) };
    let mut restored = 0u64;
    for name in listed {
        let Some(sha) = name.get(name.len().saturating_sub(64)..).filter(|sha| is_sha(sha)) else { continue };
        let target = store_paths(store).blobs.join(&sha[..2]).join(sha);
        if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
        match fs::rename(trash.join(&name), &target) {
            Ok(()) => restored += 1,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) if matches!(error.kind(), io::ErrorKind::AlreadyExists | io::ErrorKind::PermissionDenied | io::ErrorKind::DirectoryNotEmpty) => { let _ = fs::remove_file(trash.join(&name)); }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(restored)
}

/// 🪆️ Puts back every blob a reclaim that died had set aside in `v1/trash`; the compaction lock must be held.
pub fn recover_trash(store: &Path) -> Result<u64, Error> { restore_trash(store, None) }

fn conflict_hashes(store: &Path, cancelled: Cancelled<'_>) -> Result<HashSet<String>, Error> {
    let mut found = HashSet::new();
    for entry in fs::read_dir(store_paths(store).origins)? {
        check(cancelled)?;
        let entry = entry?;
        let origin = entry.file_name().to_string_lossy().into_owned();
        if !is_origin(&origin) || !entry.file_type()?.is_dir() { continue; }
        let Some(text) = read_text(&entry.path().join("conflicts.json"))? else { continue };
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "valid conflict ledger required for reclaim");
        let value: Value = serde_json::from_str(&text).map_err(|_| invalid())?;
        if value["version"].as_f64() != Some(1.0) || value["originId"] != origin.as_str() { return Err(invalid().into()); }
        for item in value["conflicts"].as_array().ok_or_else(invalid)? {
            check(cancelled)?;
            let sha = item["loserSha256"].as_str().filter(|sha| is_sha(sha)).ok_or_else(invalid)?;
            let retrievable = item["retrievable"].as_bool().ok_or_else(invalid)?;
            if retrievable { found.insert(sha.to_owned()); }
        }
    }
    Ok(found)
}

fn refresh(store: &Path, seen: &mut BTreeMap<String, Cursor>, referenced: &mut HashSet<String>, cancelled: Cancelled<'_>) -> Result<bool, Error> {
    for origin in list_origins(store) {
        loop {
            check(cancelled)?;
            let before = seen.get(&origin).copied().unwrap_or_default();
            let read = match read_event_spans(store, &origin, Some(before), Some(1), None, None, cancelled) { Ok(read) => read, Err(error) if gone(&error) => return Ok(false), Err(error) => return Err(error) };
            for event in &read.events { match &event.operation { Operation::Put { sha256, .. } => { referenced.insert(sha256.clone()); } Operation::Delete => { if let Some(base) = &event.base { referenced.insert(base.clone()); } } _ => {} } }
            seen.insert(origin.clone(), read.cursor);
            if read.cursor == before { break; }
        }
    }
    Ok(true)
}

/// 🧺️ The blobs the attestations of the origins still name (`queue.blobs`: puts that worker queued and has not applied yet), so a reclaim never strands a head a worker has yet to apply; every attestation counts, or only those not older than `stale_ms` when it is given. Missing, unreadable and malformed attestations name nothing.
pub fn attested_blobs(store: &Path, now: f64, stale_ms: Option<f64>) -> HashSet<String> {
    let mut found = HashSet::new();
    for origin in list_origins(store) {
        let Some(value) = read_text(&store_paths(store).origins.join(&origin).join("attest.json")).ok().flatten().and_then(|text| serde_json::from_str::<Value>(&text).ok()) else { continue };
        if value["originId"] != origin.as_str() { continue; }
        if let (Some(limit), Some(at)) = (stale_ms, value["wallMs"].as_u64()) { if now - at as f64 > limit { continue; } }
        for sha in value["queue"]["blobs"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|sha| is_sha(sha)) { found.insert(sha.to_owned()); }
    }
    found
}

/// 🎛️ The inputs of a blob reclaim: `apply` removes (else it only measures), `batch` is the number of blobs set aside at once, `referenced` the hashes the caller already collected from the snapshot; `scanned` and `between` are hooks for tests (after a candidate was measured, after a batch was set aside with its hashes).
pub struct ReclaimOptions<'a> {
    pub now: f64,
    pub safety_ms: f64,
    pub apply: bool,
    pub batch: usize,
    pub referenced: Option<HashSet<String>>,
    pub stale_ms: Option<f64>,
    pub cancelled: Cancelled<'a>,
    pub progress: Option<&'a mut dyn FnMut(usize, usize, u64, u64)>,
    pub scanned: Option<&'a mut dyn FnMut(&str)>,
    pub between: Option<&'a mut dyn FnMut(&[String])>,
}

impl<'a> ReclaimOptions<'a> { pub fn new(now: f64, safety_ms: f64, apply: bool, cancelled: Cancelled<'a>) -> Self { Self { now, safety_ms, apply, batch: BATCH, referenced: None, stale_ms: None, cancelled, progress: None, scanned: None, between: None } } }

struct Held { name: String, sha: String, mtime: SystemTime, size: u64 }

struct Reclaimer<'a, 'b> { store: &'b Path, options: ReclaimOptions<'a>, referenced: HashSet<String>, seen: BTreeMap<String, Cursor>, token: String, limit: f64, result: Reclaim }

impl Reclaimer<'_, '_> {
    fn settle(&mut self, batch: &mut Vec<(String, SystemTime)>) -> Result<(), Error> {
        let (directory, trash) = (store_paths(self.store).blobs, trash_of(self.store));
        let mut held: Vec<Held> = Vec::new();
        let outcome = (|| -> Result<(), Error> {
            for (sha, mtime) in batch.drain(..) {
                let file = directory.join(&sha[..2]).join(&sha);
                let name = format!("{}-{sha}", self.token);
                let Ok(info) = fs::metadata(&file) else { continue };
                match fs::rename(&file, trash.join(&name)) { Ok(()) => held.push(Held { name, sha, mtime, size: info.len() }), Err(error) if error.kind() == io::ErrorKind::NotFound => {} Err(error) => return Err(error.into()) }
            }
            if let Some(hook) = self.options.between.as_mut() { hook(&held.iter().map(|item| item.sha.clone()).collect::<Vec<_>>()); }
            self.referenced.extend(conflict_hashes(self.store, self.options.cancelled)?);
            let complete = refresh(self.store, &mut self.seen, &mut self.referenced, self.options.cancelled)?;
            while !held.is_empty() {
                check(self.options.cancelled)?;
                let item = held.remove(0);
                let Ok(info) = fs::metadata(trash.join(&item.name)) else { continue };
                if !complete || self.referenced.contains(&item.sha) || info.modified().ok() != Some(item.mtime) || mtime_of(&info) > self.limit { self.result.restored += restore_trash(self.store, Some(&[item.name]))?; continue; }
                match fs::remove_file(trash.join(&item.name)) { Ok(()) => { self.result.blobs += 1; self.result.bytes += item.size; } Err(error) if error.kind() == io::ErrorKind::NotFound => {} Err(error) => return Err(error.into()) }
            }
            if !complete { self.result.aborted = true; }
            Ok(())
        })();
        if !held.is_empty() { let _ = restore_trash(self.store, Some(&held.iter().map(|item| item.name.clone()).collect::<Vec<_>>())); }
        outcome
    }
}

/// 🛷️ Reclaims blobs that nothing refers to: a blob goes when no entry of the snapshot, no retrievable record of a conflict ledger and no event after the snapshot's cursors names it and it is at least `safety_ms` old. A blob is first renamed into `v1/trash`; then the events appended meanwhile are read again, and the blob is put back if it is named now or if its modification time changed since the scan (the publisher of a blob that already exists touches it before it appends its event), and deleted only otherwise. A segment the reading needs having vanished puts everything back and stops. Without `apply` it only measures. The compaction lock must be held.
pub fn reclaim_blobs(store: &Path, snapshot: &SnapshotRef, mut options: ReclaimOptions<'_>) -> Result<Reclaim, Error> {
    let token = format!("{:x}{:x}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |span| span.as_nanos()));
    let (directory, trash) = (store_paths(store).blobs, trash_of(store));
    let mut result = Reclaim::default();
    let cancelled = options.cancelled;
    if options.apply { ensure_directory(store, &trash)?; result.restored += restore_trash(store, None)?; }
    let mut set = match options.referenced.take() { Some(given) => given, None => { let mut found = HashSet::new(); scan_snapshot(&snapshot.file, &snapshot.hlc, cancelled, &mut |sha| { found.insert(sha.to_owned()); })?; found } };
    set.extend(conflict_hashes(store, cancelled)?);
    set.extend(attested_blobs(store, options.now, options.stale_ms));
    semio_framework_replica_delete_breaker::ledger::trash_hashes(store, options.now as u64, semio_framework_replica_delete_breaker::ledger::trash_retention_ms(), &mut |sha| { set.insert(sha.to_owned()); })?;
    let limit = options.now - options.safety_ms;
    let mut work = Reclaimer { store, referenced: set, seen: snapshot.cursors.clone(), token, limit, result, options };
    if !refresh(store, &mut work.seen, &mut work.referenced, cancelled)? { work.result.aborted = true; return Ok(work.result); }
    let prefixes: Vec<String> = names(&directory).into_iter().filter(|name| name.len() == 2 && name.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).collect();
    for (index, prefix) in prefixes.iter().enumerate() {
        let mut batch: Vec<(String, SystemTime)> = Vec::new();
        for item in fs::read_dir(directory.join(prefix)).into_iter().flatten().flatten() {
            check(cancelled)?;
            let name = item.file_name().to_string_lossy().into_owned();
            if !is_sha(&name) || work.referenced.contains(&name) { continue; }
            work.result.scanned += 1;
            let Ok(info) = fs::metadata(item.path()) else { continue };
            if mtime_of(&info) > work.limit { work.result.pending += 1; work.result.pending_bytes += info.len(); continue; }
            if let Some(hook) = work.options.scanned.as_mut() { hook(&name); }
            if !work.options.apply { work.result.blobs += 1; work.result.bytes += info.len(); continue; }
            batch.push((name, info.modified().unwrap_or(UNIX_EPOCH)));
            if batch.len() >= work.options.batch { work.settle(&mut batch)?; if work.result.aborted { return Ok(work.result); } }
        }
        if !batch.is_empty() { work.settle(&mut batch)?; if work.result.aborted { return Ok(work.result); } }
        let (blobs, bytes) = (work.result.blobs, work.result.bytes);
        if let Some(progress) = work.options.progress.as_mut() { progress(index + 1, prefixes.len(), blobs, bytes); }
    }
    if work.options.apply { semio_framework_replica_delete_breaker::ledger::prune_batches(store, work.options.now as u64, semio_framework_replica_delete_breaker::ledger::trash_retention_ms()); }
    Ok(work.result)
}

fn lock_of(store: &Path) -> PathBuf { store_paths(store).root.join("compaction.lock") }

/// 🪁️ Runs `work` while this machine holds the store-wide compaction lock (`v1/compaction.lock`, taken with an atomic `mkdir`, kept fresh while `work` runs by touching its directory, taken over when it was not refreshed for two hours); returns `None` without running when another machine holds it.
pub fn with_lock<T>(store: &Path, origin: &str, now: &dyn Fn() -> u64, work: impl FnOnce() -> T) -> Result<Option<T>, Error> {
    let lock = lock_of(store);
    ensure_directory(store, &store_paths(store).root)?;
    let mut attempt = 0;
    loop {
        match fs::create_dir(&lock) {
            Ok(()) => break,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if fs::metadata(&lock).is_ok_and(|info| now() as f64 - mtime_of(&info) <= LOCK_STALE_MS) { return Ok(None); }
                if attempt >= 2 { return Ok(None); }
                attempt += 1;
                let _ = fs::remove_dir_all(&lock);
            }
            Err(error) => return Err(error.into()),
        }
    }
    let _ = fs::write(lock.join("owner"), json!({"originId": origin, "wallMs": now()}).to_string());
    let (stop, beat) = mpsc::channel::<()>();
    let beater = { let lock = lock.clone(); thread::spawn(move || while let Err(mpsc::RecvTimeoutError::Timeout) = beat.recv_timeout(Duration::from_secs(60)) { let probe = lock.join(".beat"); let _ = fs::write(&probe, b""); let _ = fs::remove_file(&probe); }) };
    let value = work();
    drop(stop);
    let _ = beater.join();
    let _ = fs::remove_dir_all(&lock);
    Ok(Some(value))
}

fn record_of(store: &Path) -> PathBuf { store_paths(store).root.join("compaction.json") }

/// 🎐️ Writes the record of an applied compaction (temporary file in `v1/tmp`, fsync, rename).
pub fn write_record(store: &Path, record: &Value) -> Result<(), Error> {
    if !closed_record(record) { return Err(Error::Refused("compaction record", record.to_string())); }
    let paths = store_paths(store);
    ensure_directory(store, &paths.root)?;
    ensure_directory(store, &paths.tmp)?;
    let temporary = stage(&paths.tmp, record["originId"].as_str().unwrap_or("x"));
    let run = || -> io::Result<()> { let mut file = fs::File::create(&temporary)?; file.write_all(record.to_string().as_bytes())?; file.sync_all()?; fs::rename(&temporary, record_of(store)) };
    run().inspect_err(|_| { let _ = fs::remove_file(&temporary); })?;
    Ok(())
}

fn closed_record(record: &Value) -> bool {
    let count = |value: &Value| value.as_u64().is_some();
    record["version"] == 1 && count(&record["wallMs"]) && record["originId"].as_str().is_some_and(is_origin) && record["snapshot"]["hlc"].as_str().is_some_and(is_hlc) && record["snapshot"]["origin"].as_str().is_some_and(is_origin) && count(&record["snapshot"]["entries"])
        && count(&record["segments"]["removed"]) && count(&record["segments"]["bytes"]) && ["removed", "bytes", "pending", "pendingBytes"].iter().all(|key| count(&record["blobs"][key])) && count(&record["snapshots"]) && record.get("held").is_none_or(|held| held.as_object().is_some_and(|map| map.iter().all(|(origin, item)| is_origin(origin) && item["holder"].as_str().is_some_and(is_origin) && count(&item["segment"]))))
}

/// 🪘️ Reads the record of the last applied compaction; `None` when there is none or it is not valid.
pub fn read_record(store: &Path) -> Option<Value> { read_text(&record_of(store)).ok().flatten().and_then(|text| serde_json::from_str::<Value>(&text).ok()).filter(closed_record) }

/// 🎻️ Sizes the store for `status`: journal segments and bytes, the newest snapshot and its age, what the retirement rule would remove right now, and what the last applied compaction removed and left. With `deep` it also measures the reclaimable blobs.
pub fn store_report(store: &Path, settings: &Settings, now: f64, deep: bool, cancelled: Cancelled<'_>) -> Result<Value, Error> {
    let (mut origins, mut segments, mut bytes) = (0u64, 0u64, 0u64);
    for origin in list_origins(store) {
        check(cancelled)?;
        let directory = store_paths(store).origins.join(&origin).join("segments");
        let listed: Vec<String> = names(&directory).into_iter().filter(|name| is_segment(name).is_some()).collect();
        if listed.is_empty() { continue; }
        origins += 1;
        for name in listed { if let Ok(info) = fs::metadata(directory.join(name)) { segments += 1; bytes += info.len(); } }
    }
    let newest = list_snapshots(store).into_iter().next();
    let plan = match &newest { Some(item) => Some(plan_retirement(store, item, now, settings.safety_ms(), settings.stale_ms(), Some(settings.catch_up_events), cancelled)?), None => None };
    let mut blobs = Value::Null;
    if let (true, Some(item)) = (deep, &newest) {
        match reclaim_blobs(store, item, { let mut options = ReclaimOptions::new(now, settings.safety_ms(), false, cancelled); options.stale_ms = Some(settings.stale_ms()); options }) {
            Ok(measured) if !measured.aborted => blobs = json!({"count": measured.blobs, "bytes": measured.bytes, "pending": measured.pending, "pendingBytes": measured.pending_bytes}),
            Ok(_) => {}
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(_) => {}
        }
    }
    let last = read_record(store).map_or(Value::Null, |record| json!({"wallMs": record["wallMs"], "blobs": record["blobs"]["removed"], "blobBytes": record["blobs"]["bytes"], "pending": record["blobs"]["pending"], "pendingBytes": record["blobs"]["pendingBytes"]}));
    Ok(json!({
        "journal": {"origins": origins, "segments": segments, "bytes": bytes},
        "snapshot": newest.map_or(Value::Null, |item| json!({"origin": item.origin, "hlc": item.hlc, "ageSeconds": ((now - item.mtime_ms) / 1000.0).floor().max(0.0) as u64, "bytes": item.bytes})),
        "reclaimable": {"segments": plan.as_ref().map_or(0, |plan| plan.segments), "bytes": plan.as_ref().map_or(0, |plan| plan.bytes), "blobs": blobs},
        "last": last,
    }))
}

/// ⏫️ Tells whether `left` lies beyond `right` in one journal (a missing `right` is the start).
pub fn cursor_ahead(left: &Cursor, right: Option<&Cursor>) -> bool { ahead(left, right) }

/// 🧺 Removes the sidecar files that macOS clients leave in the store (`._*` AppleDouble files and `.DS_Store`) once they are older than `older_than_ms`; below `fleet` and `bootstrap` only a `._<name>` whose `<name>` exists next to it counts (the code snapshots hold repository files). Returns the entries and bytes removed.
pub fn reclaim_litter(store: &Path, older_than_ms: f64, now: f64, cancelled: Cancelled<'_>) -> Result<(u64, u64), Error> {
    let paths = store_paths(store);
    let mut directories: Vec<PathBuf> = vec![paths.heads.clone(), paths.snapshots.clone(), paths.origins.clone(), paths.tmp.clone()];
    for name in names(&paths.blobs).into_iter().filter(|name| !name.starts_with('.')) { directories.push(paths.blobs.join(name)); }
    for name in names(&paths.snapshots).into_iter().filter(|name| !name.starts_with('.')) { directories.push(paths.snapshots.join(name)); }
    for name in names(&paths.origins).into_iter().filter(|name| !name.starts_with('.')) { directories.push(paths.origins.join(&name)); directories.push(paths.origins.join(&name).join("segments")); }
    let (mut files, mut bytes) = (0u64, 0u64);
    let mut remove = |directory: &Path, name: &str| {
        let file = directory.join(name);
        let Ok(info) = fs::symlink_metadata(&file) else { return };
        if now - litter_time(&info) < older_than_ms { return; }
        let done = if info.is_dir() { fs::remove_dir_all(&file).is_ok() } else { fs::remove_file(&file).is_ok() };
        if done { files += 1; if !info.is_dir() { bytes += info.len(); } }
    };
    for directory in &directories { check(cancelled)?; for name in names(directory) { if name.starts_with("._") || name == ".DS_Store" { remove(directory, &name); } } }
    for name in names(&paths.root) {
        if name.starts_with("._") && fs::metadata(paths.root.join(&name)).is_ok_and(|info| info.is_file()) && ["heads", "origins", "blobs", "snapshots", "tmp", "fleet", "bootstrap"].contains(&&name[2..]) { remove(&paths.root, &name); }
    }
    fn walk(directory: &Path, depth: u32, cancelled: Cancelled<'_>, remove: &mut dyn FnMut(&Path, &str)) -> Result<(), Error> {
        check(cancelled)?;
        let Ok(listing) = fs::read_dir(directory) else { return Ok(()) };
        let entries: Vec<(String, fs::FileType)> = listing.flatten().filter_map(|item| Some((item.file_name().to_string_lossy().into_owned(), item.file_type().ok()?))).collect();
        let present: HashSet<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        for (name, kind) in &entries {
            if name.starts_with("._") && kind.is_file() && present.contains(&name[2..]) { remove(directory, name); }
            else if kind.is_dir() && !name.starts_with('.') && depth < 12 { walk(&directory.join(name), depth + 1, cancelled, remove)?; }
        }
        Ok(())
    }
    for name in ["fleet", "bootstrap"] { walk(&paths.root.join(name), 0, cancelled, &mut remove)?; }
    Ok((files, bytes))
}

fn litter_time(info: &fs::Metadata) -> f64 {
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; mtime_of(info).max(info.ctime() as f64 * 1000.0 + info.ctime_nsec() as f64 / 1e6) }
    #[cfg(not(unix))]
    { mtime_of(info) }
}

/// 🎚️ Whether a fleet compaction only plans or applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Plan, Apply }

/// 🚫️ Why a fleet compaction did nothing (or stopped).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skipped { Locked, Refused, Empty, NoSnapshot, Aborted }

impl Skipped { pub fn word(self) -> &'static str { match self { Skipped::Locked => "locked", Skipped::Refused => "refused", Skipped::Empty => "empty", Skipped::NoSnapshot => "nosnapshot", Skipped::Aborted => "aborted" } } }

/// 🥁️ What a fleet compaction did, or in plan mode would do.
#[derive(Clone, Debug)]
pub struct Compaction { pub mode: Mode, pub snapshot: Option<PathBuf>, pub entries: u64, pub segments: u64, pub segment_bytes: u64, pub blobs: u64, pub blob_bytes: u64, pub pending: u64, pub pending_bytes: u64, pub snapshots: u64, pub ignored: BTreeMap<String, Blocker>, pub skipped: Option<Skipped> }

impl Compaction {
    fn blank(mode: Mode) -> Self { Self { mode, snapshot: None, entries: 0, segments: 0, segment_bytes: 0, blobs: 0, blob_bytes: 0, pending: 0, pending_bytes: 0, snapshots: 0, ignored: BTreeMap::new(), skipped: None } }
    fn skip(mode: Mode, why: Skipped) -> Self { Self { skipped: Some(why), ..Self::blank(mode) } }

    /// 🧾️ The result as the JSON the verb prints with `--json`.
    pub fn to_json(&self) -> Value {
        json!({"mode": if self.mode == Mode::Apply { "apply" } else { "plan" }, "snapshot": self.snapshot.as_ref().map(|file| file.to_string_lossy().into_owned()), "entries": self.entries, "segments": self.segments, "segmentBytes": self.segment_bytes, "blobs": self.blobs, "blobBytes": self.blob_bytes, "pending": self.pending, "pendingBytes": self.pending_bytes, "snapshots": self.snapshots,
            "ignored": self.ignored.iter().map(|(origin, why)| (origin.clone(), Value::from(why.word()))).collect::<serde_json::Map<_, _>>(), "skipped": self.skipped.map(Skipped::word)})
    }
}

/// 📣️ A step of a running compaction for the caller's progress notices.
#[derive(Clone, Copy, Debug)]
pub enum Event { Fold(usize, usize), Retire(u64, u64), Reclaim { done: usize, total: usize, blobs: u64, bytes: u64 }, Litter { files: u64, bytes: u64 }, Compacted { count: u64, bytes: u64 } }

/// 🎴️ Compacts the whole store: writes a snapshot of the fold (apply), checks it by reading it whole, removes the journal segments every attesting origin has passed and that are old enough, reclaims unreferenced blobs, prunes old snapshots, sweeps staging and litter and writes the record. Plan mode measures on the newest snapshot and changes nothing. One machine at a time holds the store-wide lock.
pub fn fleet_compact(store: &Path, origin: &str, settings: &Settings, mode: Mode, blobs: bool, now: &dyn Fn() -> u64, cancelled: Cancelled<'_>, sink: &mut dyn FnMut(Event)) -> Result<Compaction, Error> {
    semio_framework_replica_journal::hlc::require_origin(origin)?;
    let work = |sink: &mut dyn FnMut(Event)| -> Result<Compaction, Error> {
        let reference = if mode == Mode::Apply {
            let folded = fold_store(store, now, cancelled, &mut |done, total| sink(Event::Fold(done, total)))?;
            if folded.incomplete { return Ok(Compaction::skip(mode, Skipped::Refused)); }
            let Some(made) = snapshot_of(store, origin, &folded, cancelled)? else { return Ok(Compaction::skip(mode, Skipped::Empty)) };
            list_snapshots(store).into_iter().find(|item| item.file == made.file)
        } else { list_snapshots(store).into_iter().next() };
        let Some(reference) = reference else { return Ok(Compaction::skip(mode, Skipped::NoSnapshot)) };
        let mut referenced = HashSet::new();
        let entries = scan_snapshot(&reference.file, &reference.hlc, cancelled, &mut |sha| { if blobs { referenced.insert(sha.to_owned()); } })? as u64;
        let (clock, safety) = (now() as f64, settings.safety_ms());
        let plan = plan_retirement(store, &reference, clock, safety, settings.stale_ms(), Some(settings.catch_up_events), cancelled)?;
        let (mut segments, mut segment_bytes, mut reclaimed, mut pruned) = (plan.segments, plan.bytes, Reclaim::default(), 0u64);
        if mode == Mode::Apply { let (count, size) = retire_segments(store, &plan, cancelled, &mut |done, total| sink(Event::Retire(done, total)))?; segments = count; segment_bytes = size; }
        if blobs {
            let mut progress = |done: usize, total: usize, count: u64, bytes: u64| sink(Event::Reclaim { done, total, blobs: count, bytes });
            let mut options = ReclaimOptions::new(clock, safety, mode == Mode::Apply, cancelled);
            options.referenced = Some(referenced);
            options.stale_ms = Some(settings.stale_ms());
            options.progress = Some(&mut progress);
            reclaimed = reclaim_blobs(store, &reference, options)?;
        }
        if mode == Mode::Apply {
            pruned = prune_snapshots(store, 2, now() as f64, safety, cancelled)?.0;
            reclaim_staging(store, None, Some(STALE_STAGING_MS), now());
            let (files, bytes) = reclaim_litter(store, safety, now() as f64, cancelled)?;
            if files > 0 { sink(Event::Litter { files, bytes }); }
            write_record(store, &json!({"version": 1, "wallMs": now(), "originId": origin, "snapshot": {"hlc": reference.hlc, "origin": reference.origin, "entries": entries}, "segments": {"removed": segments, "bytes": segment_bytes}, "blobs": {"removed": reclaimed.blobs, "bytes": reclaimed.bytes, "pending": reclaimed.pending, "pendingBytes": reclaimed.pending_bytes}, "snapshots": pruned, "held": held_of(&plan)}))?;
            sink(Event::Compacted { count: segments + reclaimed.blobs + pruned, bytes: segment_bytes + reclaimed.bytes });
        }
        Ok(Compaction { mode, snapshot: Some(reference.file), entries, segments, segment_bytes, blobs: reclaimed.blobs, blob_bytes: reclaimed.bytes, pending: reclaimed.pending, pending_bytes: reclaimed.pending_bytes, snapshots: pruned, ignored: plan.ignored, skipped: reclaimed.aborted.then_some(Skipped::Aborted) })
    };
    if mode == Mode::Plan { return work(sink); }
    match with_lock(store, origin, now, || work(sink))? { Some(done) => done, None => Ok(Compaction::skip(mode, Skipped::Locked)) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;