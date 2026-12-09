//! 🌱️ The seeded lane of `repo cargo`: before Cargo starts, the unit closure of the request is prefetched from the fleet cache in parallel so no compiler wrapper discovers a fleet unit one round trip at a time; after a successful run the closure record of the request grows (locally always, in the fleet when this machine may write) and one line says what the run did with its units.
//! The fleet client, the unit manifest store and the local object store are ports the Cargo session supplies; seed trouble never fails the run.
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🌱️seed/🟦️.ts
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🌱️seed/🛫️lane/🟦️.ts
//! @see ../🧬️schema/seed.json

use semio_framework_repo_cargo_lanes::{bilingual, resolve, utf16_cmp};
use semio_framework_hash::sha256_hex;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/seed.json")).expect("seed schema"));

fn definition(name: &str) -> &'static Value { &SCHEMA["definitions"][name]["const"] }
fn seed() -> &'static Value { definition("Seed") }
fn limit(name: &str) -> u64 { seed()[name].as_u64().unwrap_or_else(|| panic!("seed policy {name}")) }
fn text(name: &str) -> &'static str { seed()[name].as_str().unwrap_or_else(|| panic!("seed policy {name}")) }
fn wire(message: &str, field: &str) -> u64 { definition("Wire")[message][field].as_u64().unwrap_or_else(|| panic!("wire {message}.{field}")) }

fn hex64(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 🌱️ The part of one unit of Cargo's compilation graph that names it independently of any checkout, machine or edit.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub provenance: Provenance,
    pub manifest: String,
    pub package_name: String,
    pub package_version: String,
    pub name: String,
    pub kind: String,
    pub operation: String,
    #[serde(default)]
    pub platform: Option<String>,
    pub features: Vec<String>,
    pub profile_digest: String,
    #[serde(default)]
    pub compiler: Option<Compiler>,
}

/// 🌱️ Where a unit comes from: a workspace member (named by its manifest below the workspace root) or any other source (named by its identity).
#[derive(Clone, Debug, Deserialize)]
pub struct Provenance { pub kind: String, pub identity: String }

/// 🌱️ The compiler of a unit.
#[derive(Clone, Debug, Deserialize)]
pub struct Compiler { pub digest: String }

/// 🌱️ The graph a Cargo request plans: its units and the workspace root.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Graph { pub workspace_root: String, pub units: Vec<Unit> }

fn relative(from: &str, to: &str) -> String {
    let parts = |path: &str| -> Vec<String> { resolve(Path::new(path)).components().filter_map(|part| match part { Component::Normal(name) => Some(name.to_string_lossy().into_owned()), _ => None }).collect() };
    let (left, right) = (parts(from), parts(to));
    let common = left.iter().zip(&right).take_while(|(one, two)| one == two).count();
    left[common..].iter().map(|_| "..".to_owned()).chain(right[common..].iter().cloned()).collect::<Vec<_>>().join("/")
}

fn json_text(value: &Value) -> String { serde_json::to_string(value).expect("json") }

/// 🌱️ The fingerprint of a Cargo request: the sorted rows of its units, never a source byte, a path of this machine or a key, so every machine and every edit of one request gets the same fingerprint.
pub fn fingerprint(graph: &Graph) -> String {
    let mut rows: Vec<String> = graph.units.iter().map(|unit| {
        let mut features = unit.features.clone();
        features.sort_by(|left, right| utf16_cmp(left, right));
        json_text(&json!([unit.provenance.kind, if unit.provenance.kind == "workspace" { relative(&graph.workspace_root, &unit.manifest) } else { unit.provenance.identity.clone() }, unit.package_name, unit.package_version, unit.name, unit.kind, unit.operation, unit.platform.clone().unwrap_or_default(), features, unit.profile_digest, unit.compiler.as_ref().map_or("", |compiler| compiler.digest.as_str())]))
    }).collect();
    rows.sort_by(|left, right| utf16_cmp(left, right));
    sha256_hex(json_text(&json!(["semio-seed-fingerprint-v1", rows])).as_bytes())
}

/// 🆔️ The address of the closure record of a request: the fleet slot under which its versions are listed.
pub fn closure_id(fingerprint: &str) -> String { sha256_hex(format!("{}\0{fingerprint}", text("namespace")).as_bytes()) }

/// 🆔️ The address of the manifest of a unit slot, the same on every machine.
pub fn manifest_id(slot: &str) -> String { sha256_hex(format!("{}\0{slot}", definition("Manifest")["namespace"].as_str().unwrap_or("")).as_bytes()) }

/// 📂️ Where a lane keeps what the seed prefetched and what its compiler wrappers observed.
pub fn seed_directory(lane_root: &Path) -> PathBuf { lane_root.join(text("directory")) }

static RECORDED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// 📝️ A compiler wrapper notes the slot of a unit it looked up, once per process. A lane without a root, or a slot that is no digest, records nothing. Never fails.
pub fn record_slot(lane_root: Option<&Path>, slot: &str) {
    let Some(lane_root) = lane_root.filter(|_| hex64(slot)) else { return };
    if !RECORDED.lock().map_or(false, |mut recorded| recorded.insert(format!("{}\0{slot}", lane_root.display()))) { return; }
    let directory = seed_directory(lane_root);
    let _ = std::fs::create_dir_all(&directory).and_then(|()| std::fs::OpenOptions::new().append(true).create(true).open(directory.join(text("slotsFile"))).and_then(|mut file| file.write_all(format!("{slot}\n").as_bytes())));
}

/// 📖️ The distinct slots the wrappers of a lane noted, in the order they first appeared.
pub fn observed_slots(lane_root: &Path) -> Vec<String> {
    let Ok(body) = std::fs::read_to_string(seed_directory(lane_root).join(text("slotsFile"))) else { return Vec::new() };
    distinct(body.split('\n').filter(|slot| hex64(slot)).map(str::to_owned))
}

fn distinct(slots: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    slots.into_iter().filter(|slot| seen.insert(slot.clone())).collect()
}

fn varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 128 { out.push((value % 128) as u8 | 128); value /= 128; }
    out.push(value as u8);
}

fn delimited(field: u64, payload: &[u8], out: &mut Vec<u8>) { varint(field * 8 + 2, out); varint(payload.len() as u64, out); out.extend_from_slice(payload); }

fn digest_message(hash: &str, size: u64) -> Vec<u8> {
    let mut out = Vec::new();
    delimited(wire("Digest", "hash"), hash.as_bytes(), &mut out);
    if size != 0 { varint(wire("Digest", "size_bytes") * 8, &mut out); varint(size, &mut out); }
    out
}

/// 🔧️ The retention declaration of a closure record: kind `input-manifest`, the compiler identity (a digest, else the SHA-256 of its text), no sources and no externs. The key order is the one of the TypeScript declaration, so the record's digest equals.
pub fn declaration(toolchain: &str) -> String {
    let toolchain = if toolchain.len() == 64 && toolchain.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { toolchain.to_owned() } else { sha256_hex(toolchain.as_bytes()) };
    format!("{{\"version\":2,\"kind\":\"input-manifest\",\"toolchain\":{},\"sources\":[],\"externs\":[]}}", json_text(&json!(toolchain)))
}

/// 📦️ The closure record as the fleet cache stores it.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordWire { pub blob: Vec<u8>, pub hash: String, pub result: Vec<u8>, pub key: String }

/// 📦️ The closure record: a blob (`{version, retention, files, env, slots}`, the input-manifest shape the server already retains, with no source so it never goes stale) and the action result that names it as `inputs.json` and `stage.json` and carries it inline, so a lookup is one request. The key is the digest of the closure id and the blob, so every version has its own key.
pub fn record_wire(closure_id: &str, slots: &[String], declaration: &str) -> RecordWire {
    let blob = format!("{{\"version\":1,\"retention\":{declaration},\"files\":[],\"env\":[],\"slots\":{}}}", json_text(&json!(slots))).into_bytes();
    let hash = sha256_hex(&blob);
    let digest = digest_message(&hash, blob.len() as u64);
    let mut result = Vec::new();
    for name in [definition("Wire")["inputsName"].as_str().unwrap_or(""), definition("Wire")["stageName"].as_str().unwrap_or("")] {
        let mut file = Vec::new();
        delimited(wire("OutputFile", "path"), name.as_bytes(), &mut file);
        delimited(wire("OutputFile", "digest"), &digest, &mut file);
        delimited(wire("ActionResult", "output_files"), &file, &mut result);
    }
    delimited(wire("ActionResult", "stdout_raw"), &blob, &mut result);
    RecordWire { key: sha256_hex(format!("{closure_id}\0{hash}").as_bytes()), blob, hash, result }
}

struct Field<'a> { number: u64, wire: u64, value: u64, data: &'a [u8] }

fn fields(bytes: &[u8]) -> Result<Vec<Field<'_>>, String> {
    let mut at = 0;
    let read = |at: &mut usize| -> Result<u64, String> {
        let mut result = 0u64;
        for index in 0..10 {
            let byte = *bytes.get(*at + index).ok_or("truncated varint")?;
            result |= u64::from(byte & 0x7f).checked_shl(7 * index as u32).unwrap_or(0);
            if byte & 0x80 == 0 { *at += index + 1; return Ok(result); }
        }
        Err("varint too long".to_owned())
    };
    let mut out = Vec::new();
    while at < bytes.len() {
        let header = read(&mut at)?;
        let (number, kind) = (header / 8, header % 8);
        match kind {
            0 => { let value = read(&mut at)?; out.push(Field { number, wire: 0, value, data: &[] }); }
            2 => { let length = read(&mut at)? as usize; if length > bytes.len() - at { return Err("field exceeds the message".into()); } out.push(Field { number, wire: 2, value: length as u64, data: &bytes[at..at + length] }); at += length; }
            1 | 5 => { let length = if kind == 1 { 8 } else { 4 }; if at + length > bytes.len() { return Err("truncated fixed field".into()); } at += length; }
            _ => return Err("unsupported wire type".into()),
        }
    }
    Ok(out)
}

fn slots_of(value: &Value) -> Option<Vec<String>> {
    let object = value.as_object()?;
    if object.get("version") != Some(&json!(1)) { return None; }
    let slots = object.get("slots")?.as_array()?;
    if slots.len() as u64 > limit("maximumSlots") || !slots.iter().all(|slot| slot.as_str().is_some_and(hex64)) { return None; }
    Some(distinct(slots.iter().filter_map(|slot| slot.as_str().map(str::to_owned))))
}

/// 📦️ The slots an action result carries; `None` for anything that is not of the closed shape.
pub fn parse_record(bytes: &[u8]) -> Option<Vec<String>> {
    let parts = fields(bytes).ok()?;
    let stdout = parts.iter().rev().find(|part| part.number == wire("ActionResult", "stdout_raw") && part.wire == 2)?;
    slots_of(&serde_json::from_str::<Value>(&String::from_utf8_lossy(stdout.data)).ok()?)
}

/// 🔢️ A blob address of Bazel's remote execution API.
#[derive(Clone, Debug, PartialEq)]
pub struct Digest { pub hash: String, pub size: u64 }

/// 📬️ One file of an action result.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultFile { pub path: String, pub digest: Digest, pub executable: bool }

/// 📬️ What a unit's action result says: its files and the two streams.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionResult { pub files: Vec<ResultFile>, pub stdout: Option<Digest>, pub stderr: Option<Digest> }

fn utf8(bytes: &[u8]) -> Result<String, String> { String::from_utf8(bytes.to_vec()).map_err(|error| error.to_string()) }

fn digest_of(bytes: &[u8]) -> Result<Digest, String> {
    let (mut hash, mut size) = (String::new(), 0);
    for part in fields(bytes)? {
        if part.number == wire("Digest", "hash") && part.wire == 2 { hash = utf8(part.data)?; } else if part.number == wire("Digest", "size_bytes") && part.wire == 0 { size = part.value; }
    }
    if !hex64(&hash) || (size == 0) != (hash == sha256_hex(b"")) { return Err("digest invalid".into()); }
    Ok(Digest { hash, size })
}

/// 🔎️ Reads an `ActionResult` far enough to serve a unit; any malformed part is an error, so the caller treats the entry as absent.
pub fn decode_action_result(bytes: &[u8]) -> Result<ActionResult, String> {
    let mut result = ActionResult { files: Vec::new(), stdout: None, stderr: None };
    for field in fields(bytes)? {
        if field.wire != 2 { continue; }
        if field.number == wire("ActionResult", "output_files") {
            let (mut path, mut digest, mut executable) = (String::new(), None, false);
            for part in fields(field.data)? {
                if part.number == wire("OutputFile", "path") && part.wire == 2 { path = utf8(part.data)?; } else if part.number == wire("OutputFile", "digest") && part.wire == 2 { digest = Some(digest_of(part.data)?); } else if part.number == wire("OutputFile", "is_executable") && part.wire == 0 { executable = part.value != 0; }
            }
            match digest { Some(digest) if !path.is_empty() => result.files.push(ResultFile { path, digest, executable }), _ => return Err("output file invalid".into()) }
        } else if field.number == wire("ActionResult", "stdout_digest") { result.stdout = Some(digest_of(field.data)?); } else if field.number == wire("ActionResult", "stderr_digest") { result.stderr = Some(digest_of(field.data)?); }
    }
    Ok(result)
}

/// 🗄️ One version of a slot in the fleet: its key and when it was stored.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotKey { pub key: String, pub stored_at_ms: u64 }

/// 🔎️ What the fleet answers to an action result lookup.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer { Hit(Vec<u8>), Miss, Fault(String) }

/// 🔌️ The fleet cache client the seed talks to: a port the Cargo session implements over the remote cache; every method may be called from several threads.
pub trait Fleet: Sync {
    /// 🔎️ Whether the fleet can be asked.
    fn usable(&self) -> bool;
    /// ✍️ Whether this machine may write to the fleet.
    fn upload(&self) -> bool;
    /// 🧾️ The state of the fleet (`ok`, `down`, `denied`) for a message.
    fn state(&self) -> String;
    /// 🗄️ The versions of a slot, `None` when the fleet cannot list them.
    fn slot_keys(&self, slot: &str) -> Option<Vec<SlotKey>>;
    /// 📬️ The action result stored under a key.
    fn get_result(&self, key: &str) -> Answer;
    /// 📦️ A blob by digest, `None` when the fleet does not hold it.
    fn get_blob(&self, hash: &str, size: u64) -> Option<Vec<u8>>;
    /// 📮️ Stores a blob; `true` when stored.
    fn store_blob(&self, hash: &str, bytes: &[u8]) -> bool;
    /// 📮️ Stores an action result under a key and a slot; `true` when stored.
    fn store_result(&self, key: &str, bytes: &[u8], slot: &str) -> bool;
    /// 📋️ Takes the input manifest of a unit slot into the local manifest store; `true` when it came from the fleet.
    fn obtain_manifest(&self, id: &str) -> bool;
}

/// 🗃️ The content-addressed object store of this machine.
pub trait Cas: Sync {
    /// 🔎️ Whether the store holds the object.
    fn has(&self, hash: &str) -> bool;
    /// 📖️ The bytes of an object.
    fn read(&self, hash: &str) -> Option<Vec<u8>>;
}

/// 🔎️ The newest closure record of a request.
#[derive(Clone, Debug, PartialEq)]
pub enum Obtained { Found(Vec<String>), Absent, Unknown }

fn newest(rows: &[SlotKey]) -> Option<&SlotKey> { rows.iter().fold(None, |best: Option<&SlotKey>, row| if best.is_none_or(|current| row.stored_at_ms > current.stored_at_ms) { Some(row) } else { best }) }

/// 🔎️ The newest closure record of a request: `Found`; `Absent` when the fleet has none; `Unknown` when it could not say.
pub fn obtain_record(fleet: &dyn Fleet, closure_id: &str) -> Obtained {
    if !fleet.usable() { return Obtained::Unknown; }
    let Some(rows) = fleet.slot_keys(closure_id) else { return Obtained::Unknown };
    let Some(row) = newest(&rows) else { return Obtained::Absent };
    match fleet.get_result(&row.key) { Answer::Miss => Obtained::Absent, Answer::Fault(_) => Obtained::Unknown, Answer::Hit(bytes) => parse_record(&bytes).map_or(Obtained::Unknown, Obtained::Found) }
}

/// 📮️ Publishes a closure record (blob, then result under the slot of the request). `true` when stored.
pub fn publish_record(fleet: &dyn Fleet, closure_id: &str, slots: &[String], declaration: &str) -> bool {
    if !fleet.upload() || !fleet.usable() || slots.is_empty() || slots.len() as u64 > limit("maximumSlots") { return false; }
    let made = record_wire(closure_id, slots, declaration);
    made.blob.len() as u64 <= limit("maximumRecordBytes") && fleet.store_blob(&made.hash, &made.blob) && fleet.store_result(&made.key, &made.result, closure_id)
}

/// 🗄️ Where the local closure record of a request lives: one small file per closure id under the cache root, outside every lane.
pub fn local_record_path(cache_root: &Path, closure_id: &str) -> PathBuf { cache_root.join(text("localDirectory")).join(format!("{closure_id}.json")) }

/// 📖️ The slots of the local closure record of a request; empty when there is none or it is not of the closed shape.
pub fn read_local_record(cache_root: &Path, closure_id: &str) -> Vec<String> {
    if !hex64(closure_id) { return Vec::new(); }
    std::fs::read_to_string(local_record_path(cache_root, closure_id)).ok().and_then(|body| serde_json::from_str::<Value>(&body).ok()).and_then(|value| slots_of(&value)).unwrap_or_default()
}

fn atomic(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = file.parent() { std::fs::create_dir_all(parent)?; }
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(format!(".{}", &semio_framework_repo_cargo_lanes::nonce()[..6]));
    let temporary = PathBuf::from(temporary);
    let outcome = std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, file));
    if outcome.is_err() { let _ = std::fs::remove_file(&temporary); }
    outcome
}

/// 💾️ Writes the local closure record of a request atomically; `false` when nothing could be written.
pub fn write_local_record(cache_root: &Path, closure_id: &str, slots: &[String]) -> bool {
    hex64(closure_id) && !slots.is_empty() && slots.len() as u64 <= limit("maximumSlots") && atomic(&local_record_path(cache_root, closure_id), format!("{{\"version\":1,\"slots\":{}}}", json_text(&json!(slots))).as_bytes()).is_ok()
}

/// 📊️ What a seed did.
#[derive(Clone, Debug, PartialEq)]
pub struct Stats { pub state: &'static str, pub slots: usize, pub done: usize, pub fetched: usize, pub absent: usize, pub blobs: usize, pub bytes: u64, pub manifests: usize, pub stopped: bool, pub milliseconds: u64 }

impl Stats {
    fn new() -> Stats { Stats { state: "off", slots: 0, done: 0, fetched: 0, absent: 0, blobs: 0, bytes: 0, manifests: 0, stopped: false, milliseconds: 0 } }
    /// 🧾️ The stats as the JSON the TypeScript stats have.
    pub fn to_json(&self) -> Value { json!({"state": self.state, "slots": self.slots, "done": self.done, "fetched": self.fetched, "absent": self.absent, "blobs": self.blobs, "bytes": self.bytes, "manifests": self.manifests, "stopped": self.stopped, "milliseconds": self.milliseconds}) }
}

/// 🌱️ What a seed needs.
pub struct SeedInput<'a> {
    pub fleet: Option<&'a dyn Fleet>,
    pub cache_root: &'a Path,
    pub lane_root: &'a Path,
    pub closure_id: &'a str,
    pub cancelled: &'a (dyn Fn() -> bool + Sync),
    pub prefetch: bool,
    pub progress: Option<&'a (dyn Fn(&Stats) + Sync)>,
    pub cas: &'a dyn Cas,
    pub now: &'a (dyn Fn() -> u64 + Sync),
}

/// 🌱️ What a seed answers: its stats and the closure record it read.
#[derive(Clone, Debug, PartialEq)]
pub struct Seeded { pub stats: Stats, pub record: Vec<String> }

/// 🌱️ Seeds a lane before Cargo starts: reads the closure record of the request (the fleet's, else the local one, which is only counted), then, `concurrency` slots at a time, takes the unit manifest of each slot into the local store and, for the newest entry of the slot, its action result and the blobs this machine does not hold into the lane's seed directory, bounded by the maximum bytes and the deadline. Entries that turn out to be another key than the one a unit computes are never used; correctness never depends on the seed. With `prefetch: false` only the record is read. Reports progress, ends at once when cancelled, never fails.
pub fn seed_lane(input: &SeedInput) -> Seeded {
    let began = (input.now)();
    let stats = Mutex::new(Stats::new());
    let finish = |record: Vec<String>| { let mut stats = stats.lock().expect("stats").clone(); stats.milliseconds = (input.now)().saturating_sub(began); Seeded { stats, record } };
    let found = input.fleet.map_or(Obtained::Unknown, |fleet| obtain_record(fleet, input.closure_id));
    let slots = match found {
        Obtained::Found(slots) => slots,
        _ => {
            let local = read_local_record(input.cache_root, input.closure_id);
            if !local.is_empty() { let mut stats = stats.lock().expect("stats"); stats.state = "local"; stats.slots = local.len(); drop(stats); return finish(local); }
            stats.lock().expect("stats").state = if input.fleet.is_none() { "off" } else { "no-record" };
            return finish(Vec::new());
        }
    };
    let Some(fleet) = input.fleet else { return finish(Vec::new()) };
    { let mut stats = stats.lock().expect("stats"); stats.state = "seeded"; stats.slots = slots.len(); }
    if !input.prefetch { return finish(slots); }
    let root = seed_directory(input.lane_root);
    let (ac, cas) = (root.join(text("acDirectory")), root.join(text("casDirectory")));
    if std::fs::create_dir_all(&ac).and_then(|()| std::fs::create_dir_all(&cas)).is_err() { return finish(Vec::new()); }
    let deadline = began + limit("deadlineMilliseconds");
    let over = || (input.cancelled)() || (input.now)() >= deadline;
    let reported = Mutex::new(began);
    let tick = || {
        let now = (input.now)();
        let due = { let mut last = reported.lock().expect("reported"); if now.saturating_sub(*last) >= limit("progressMilliseconds") { *last = now; true } else { false } };
        if due { if let Some(progress) = input.progress { progress(&stats.lock().expect("stats").clone()); } }
    };
    let next = AtomicUsize::new(0);
    let one = |slot: &str| -> Result<(), String> {
        if fleet.obtain_manifest(&manifest_id(slot)) { stats.lock().expect("stats").manifests += 1; }
        let rows = fleet.slot_keys(slot);
        let absent = || { stats.lock().expect("stats").absent += 1; };
        let Some(row) = rows.as_deref().and_then(newest).filter(|row| hex64(&row.key) && (input.now)() as i128 - row.stored_at_ms as i128 <= limit("maximumKeyAgeMilliseconds") as i128) else { absent(); return Ok(()) };
        if ac.join(&row.key).exists() { stats.lock().expect("stats").fetched += 1; return Ok(()); }
        let Answer::Hit(answer) = fleet.get_result(&row.key) else { absent(); return Ok(()) };
        let result = decode_action_result(&answer)?;
        let mut wanted: Vec<(String, u64)> = Vec::new();
        for digest in result.files.iter().map(|file| &file.digest).chain(result.stdout.iter()).chain(result.stderr.iter()) {
            match wanted.iter_mut().find(|(hash, _)| *hash == digest.hash) { Some(entry) => entry.1 = digest.size, None => wanted.push((digest.hash.clone(), digest.size)) }
        }
        if wanted.len() as u64 > fleet_limit("maximumBlobs") + 3 || wanted.iter().any(|(_, size)| *size > limit("maximumBlobBytes")) { absent(); return Ok(()); }
        wanted.sort_by(|left, right| right.1.cmp(&left.1));
        for (hash, size) in wanted {
            if over() { return Ok(()); }
            if cas.join(&hash).exists() || input.cas.has(&hash) { continue; }
            { let mut stats = stats.lock().expect("stats"); if stats.bytes + size > limit("maximumBytes") { stats.stopped = true; return Ok(()); } stats.bytes += size; }
            let Some(blob) = fleet.get_blob(&hash, size) else { stats.lock().expect("stats").bytes -= size; absent(); return Ok(()) };
            atomic(&cas.join(&hash), &blob).map_err(|error| error.to_string())?;
            stats.lock().expect("stats").blobs += 1;
        }
        atomic(&ac.join(&row.key), &answer).map_err(|error| error.to_string())?;
        stats.lock().expect("stats").fetched += 1;
        Ok(())
    };
    std::thread::scope(|scope| {
        for _ in 0..(limit("concurrency") as usize).min(slots.len()) {
            scope.spawn(|| loop {
                if over() { return; }
                let index = next.fetch_add(1, Ordering::SeqCst);
                let Some(slot) = slots.get(index) else { return };
                if one(slot).is_err() { stats.lock().expect("stats").absent += 1; }
                stats.lock().expect("stats").done += 1;
                tick();
            });
        }
    });
    {
        let mut stats = stats.lock().expect("stats");
        if (input.cancelled)() { stats.state = "cancelled"; } else if (input.now)() >= deadline && stats.done < slots.len() { stats.state = "timeout"; stats.stopped = true; }
    }
    finish(slots)
}

fn fleet_limit(name: &str) -> u64 { definition("Limits")[name].as_u64().unwrap_or_else(|| panic!("fleet limit {name}")) }

fn used(lane_root: &Path, line: &str) {
    let _ = std::fs::OpenOptions::new().append(true).create(true).open(seed_directory(lane_root).join(text("usedFile"))).and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()));
}

/// 🪞️ The fleet client of a wrapper whose lane was seeded: an action result the seed holds is answered from its file, a blob from the seed's file (then deleted: the unit installs it into the local store) or from the local object store when this machine already holds the same bytes, each verified against its digest; everything else goes to the fleet as before.
pub struct SeededFleet<'a> { pub inner: &'a dyn Fleet, pub lane_root: &'a Path, pub cas: &'a dyn Cas }

impl Fleet for SeededFleet<'_> {
    fn usable(&self) -> bool { self.inner.usable() }
    fn upload(&self) -> bool { self.inner.upload() }
    fn state(&self) -> String { self.inner.state() }
    fn slot_keys(&self, slot: &str) -> Option<Vec<SlotKey>> { self.inner.slot_keys(slot) }
    fn get_result(&self, key: &str) -> Answer {
        if hex64(key) {
            if let Ok(bytes) = std::fs::read(seed_directory(self.lane_root).join(text("acDirectory")).join(key)) { used(self.lane_root, &format!("ac {key}")); return Answer::Hit(bytes); }
        }
        self.inner.get_result(key)
    }
    fn get_blob(&self, hash: &str, size: u64) -> Option<Vec<u8>> {
        let sound = |bytes: &[u8]| bytes.len() as u64 == size && sha256_hex(bytes) == hash;
        if hex64(hash) {
            let file = seed_directory(self.lane_root).join(text("casDirectory")).join(hash);
            if let Ok(bytes) = std::fs::read(&file) { if sound(&bytes) { used(self.lane_root, &format!("cas {hash}")); let _ = std::fs::remove_file(&file); return Some(bytes); } }
            if let Some(bytes) = self.cas.read(hash) { if sound(&bytes) { used(self.lane_root, &format!("local {hash}")); return Some(bytes); } }
        }
        self.inner.get_blob(hash, size)
    }
    fn store_blob(&self, hash: &str, bytes: &[u8]) -> bool { self.inner.store_blob(hash, bytes) }
    fn store_result(&self, key: &str, bytes: &[u8], slot: &str) -> bool { self.inner.store_result(key, bytes, slot) }
    fn obtain_manifest(&self, id: &str) -> bool { self.inner.obtain_manifest(id) }
}

/// 🏁️ What the end of a run did to the closure record.
#[derive(Clone, Debug, PartialEq)]
pub struct Finished { pub published: bool, pub slots: usize, pub added: usize, pub local: usize }

/// 🏁️ What the end of a run needs.
pub struct FinishInput<'a> { pub fleet: Option<&'a dyn Fleet>, pub cache_root: &'a Path, pub lane_root: &'a Path, pub closure_id: &'a str, pub record: &'a [String], pub toolchain: &'a str, pub succeeded: bool }

/// 🏁️ After the run: when the run succeeded and the lane noted a slot the record lacks, the local closure record grows (always) and the fleet's is published when this machine may write (the record only grows, newest slots first, bounded by the maximum slots). Never fails.
pub fn finish_seed(input: &FinishInput) -> Finished {
    let none = Finished { published: false, slots: input.record.len(), added: 0, local: 0 };
    if !input.succeeded { return none; }
    let known: HashSet<&String> = input.record.iter().collect();
    let fresh: Vec<String> = observed_slots(input.lane_root).into_iter().filter(|slot| !known.contains(slot)).collect();
    if fresh.is_empty() { return none; }
    let merged: Vec<String> = fresh.iter().cloned().chain(input.record.iter().cloned()).take(limit("maximumSlots") as usize).collect();
    let local = if write_local_record(input.cache_root, input.closure_id, &merged) { merged.len() } else { 0 };
    let Some(fleet) = input.fleet else { return Finished { slots: merged.len(), local, ..none } };
    let stored = publish_record(fleet, input.closure_id, &merged, &declaration(input.toolchain));
    Finished { published: stored, slots: merged.len(), added: if stored { fresh.len() } else { 0 }, local }
}

/// 🧹️ Removes what a seed left in the lane.
pub fn clear_seed(lane_root: &Path) { let _ = std::fs::remove_dir_all(seed_directory(lane_root)); }

/// 🧾️ What one run did with its units.
#[derive(Clone, Debug, PartialEq)]
pub struct RunReport { pub total: usize, pub local: usize, pub fleet: usize, pub prefetched: usize, pub compiled: usize, pub offloaded: usize, pub scripts: usize }

impl RunReport {
    /// 🧾️ The report as the JSON the TypeScript report has.
    pub fn to_json(&self) -> Value { json!({"total": self.total, "local": self.local, "fleet": self.fleet, "prefetched": self.prefetched, "compiled": self.compiled, "offloaded": self.offloaded, "scripts": self.scripts}) }
}

fn tail_rows(file: &Path, bytes: u64) -> Vec<serde_json::Map<String, Value>> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut handle) = std::fs::File::open(file) else { return Vec::new() };
    let Ok(size) = handle.metadata().map(|facts| facts.len()) else { return Vec::new() };
    let start = size.saturating_sub(bytes);
    let mut buffer = Vec::new();
    if handle.seek(SeekFrom::Start(start)).and_then(|_| handle.read_to_end(&mut buffer)).is_err() { return Vec::new(); }
    let body = String::from_utf8_lossy(&buffer).into_owned();
    let mut lines: Vec<&str> = body.split('\n').collect();
    if start > 0 && !lines.is_empty() { lines.remove(0); }
    lines.into_iter().filter(|line| !line.is_empty()).filter_map(|line| serde_json::from_str::<Value>(line).ok()).filter_map(|value| match value { Value::Object(row) => Some(row), _ => None }).collect()
}

fn js_string(value: Option<&Value>) -> String {
    match value { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(Value::String(text)) => text.clone(), Some(other) => other.to_string() }
}

fn js_number(value: Option<&Value>) -> f64 {
    match value { Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN), Some(Value::String(text)) => text.trim().parse().unwrap_or(f64::NAN), _ => f64::NAN }
}

/// 🧾️ Tallies the unit events of one lane since `since_ms` (the lane's own event file and the offload log) and the seed's `used.log`.
pub fn run_report(cache_root: &Path, lane: &str, lane_root: &Path, since_ms: u64) -> RunReport {
    let events = cache_root.join(definition("Layout")["events"].as_str().unwrap_or(""));
    let tail = limit("eventTailBytes");
    let rows: Vec<_> = tail_rows(&events.join(format!("{lane}.jsonl")), tail).into_iter().chain(tail_rows(&events.join("offload.jsonl"), tail)).filter(|row| row.get("lane") == Some(&json!(lane)) && js_number(row.get("atMs")) >= since_ms as f64).collect();
    let mut units: BTreeMap<(String, String), &str> = BTreeMap::new();
    let (mut offloaded, mut scripts, mut off) = (HashSet::new(), 0, 0);
    for row in &rows {
        let kind = js_string(row.get("kind"));
        match kind.as_str() {
            "hit" | "remote-hit" | "miss" => { let id = (js_string(row.get("crate")), js_string(row.get("key"))); units.insert(id, match kind.as_str() { "hit" => "hit", "remote-hit" => "remote-hit", _ => "miss" }); }
            "script-hit" => scripts += 1,
            "offload-run" => { offloaded.insert(js_string(row.get("key"))); if !js_string(row.get("crate")).ends_with("build script") { off += 1; } }
            _ => {}
        }
    }
    let prefetched = std::fs::read_to_string(seed_directory(lane_root).join(text("usedFile"))).map_or(0, |body| body.split('\n').filter(|line| line.starts_with("ac ")).collect::<HashSet<_>>().len());
    let count = |kind: &str| units.values().filter(|value| **value == kind).count();
    RunReport { total: units.len(), local: count("hit"), fleet: count("remote-hit"), prefetched, compiled: units.iter().filter(|((_, key), value)| **value == "miss" && !offloaded.contains(key)).count(), offloaded: off, scripts }
}

/// 🗣️ One line of a seeded lane in one language (`en` or `de`).
pub fn message(kind: &str, values: &[(&str, String)], language: &str) -> String {
    let (english, german) = bilingual(definition("Messages"), kind, values);
    if language == "de" { german } else { english }
}

/// 🌱️ What a lane needs to be seeded: the cache root and the lane, the planned graph of the request, the fleet (when the tier is on), the language of the operator, where lines go and whether the lane is cold (new, or reused for other crates): only a cold lane is prefetched, a warm one only reads the record.
pub struct LaneInput<'a> {
    pub cache_root: &'a Path,
    pub lane_root: &'a Path,
    pub lane: &'a str,
    pub graph: &'a Graph,
    pub fleet: Option<&'a dyn Fleet>,
    pub cas: &'a dyn Cas,
    pub language: &'a str,
    pub report: &'a (dyn Fn(&str) + Sync),
    pub cancelled: &'a (dyn Fn() -> bool + Sync),
    pub cold: bool,
    pub now: &'a (dyn Fn() -> u64 + Sync),
}

fn round(value: f64) -> u64 { (value + 0.5).floor().max(0.0) as u64 }
fn mebibytes(bytes: u64) -> String { round(bytes as f64 / 1048576.0).to_string() }

/// 🌱️ Runs the compile of a lane seeded from the fleet cache: before `body` (which starts Cargo) the unit closure of the request is prefetched in parallel; after it, when it succeeded (`succeeded` judges its result), the closure record of the request is published or grown, one line says what the run did with its units and the seed is removed. A request nobody ran yet has no record: it runs as before and leaves one. Seed trouble never fails the run.
pub fn with_seeded_lane<T>(input: &LaneInput, body: impl FnOnce() -> T, succeeded: impl FnOnce(&T) -> bool) -> T {
    let since = (input.now)();
    let say = |kind: &str, values: &[(&str, String)]| (input.report)(&message(kind, values, input.language));
    let closure = closure_id(&fingerprint(input.graph));
    let toolchain = input.graph.units.iter().find_map(|unit| unit.compiler.as_ref()).map_or("", |compiler| compiler.digest.as_str());
    clear_seed(input.lane_root);
    let progress = |stats: &Stats| say("seedProgress", &[("done", stats.done.to_string()), ("total", stats.slots.to_string()), ("mebibytes", mebibytes(stats.bytes)), ("seconds", round((input.now)().saturating_sub(since) as f64 / 1000.0).to_string())]);
    let seeded = seed_lane(&SeedInput { fleet: input.fleet, cache_root: input.cache_root, lane_root: input.lane_root, closure_id: &closure, cancelled: input.cancelled, prefetch: input.cold, progress: Some(&progress), cas: input.cas, now: input.now });
    let stats = &seeded.stats;
    let reason = || input.fleet.map_or("off".to_owned(), |fleet| if fleet.usable() { "none".to_owned() } else { fleet.state() });
    if stats.state == "local" { say("seedLocal", &[("slots", stats.slots.to_string()), ("reason", reason())]); }
    else if stats.state == "no-record" && input.fleet.is_some() { say("seedNone", &[("reason", reason())]); }
    else if input.cold && stats.slots > 0 { say("seedDone", &[("fetched", stats.fetched.to_string()), ("total", stats.slots.to_string()), ("blobs", stats.blobs.to_string()), ("mebibytes", mebibytes(stats.bytes)), ("seconds", round(stats.milliseconds as f64 / 1000.0).to_string()), ("absent", stats.absent.to_string()), ("stopped", if stats.stopped { format!(" ({})", stats.state) } else { String::new() })]); }
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    let ok = outcome.as_ref().is_ok_and(|value| succeeded(value));
    let published = finish_seed(&FinishInput { fleet: input.fleet, cache_root: input.cache_root, lane_root: input.lane_root, closure_id: &closure, record: &seeded.record, toolchain, succeeded: ok });
    if published.published { say("seedPublished", &[("slots", published.slots.to_string()), ("added", published.added.to_string())]); }
    else if published.local > 0 { say("seedLocalSaved", &[("slots", published.local.to_string()), ("added", published.local.saturating_sub(seeded.record.len()).to_string())]); }
    let report = run_report(input.cache_root, input.lane, input.lane_root, since);
    if report.total > 0 { say("runReport", &[("total", report.total.to_string()), ("local", report.local.to_string()), ("fleet", report.fleet.to_string()), ("prefetched", report.prefetched.to_string()), ("compiled", report.compiled.to_string()), ("offloaded", report.offloaded.to_string()), ("scripts", report.scripts.to_string())]); }
    clear_seed(input.lane_root);
    match outcome { Ok(value) => value, Err(panic) => std::panic::resume_unwind(panic) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
