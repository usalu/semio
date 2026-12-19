//! 🧷️ The sidecars of the replica daemon: the children a machine runs next to the daemon as the topology declares them. This file holds the rules (restart back-off, the wanted set, the record and lease files of the adoption protocol, the peer count); `🚀️slots` supervises the processes; `🕸️mesh` and `🚑️healer` are the twins of the pure rules of the fleet mesh and healer sidecar. Byte-compatible with the TypeScript daemon, so a Rust and a TS daemon adopt each other's children.
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io, path::{Path, PathBuf}, sync::{mpsc, LazyLock}, thread, time::Duration};

#[path = "🚀️slots/🦀️.rs"]
pub mod slots;

#[path = "🕸️mesh/🦀️.rs"]
pub mod mesh;

#[path = "🚑️healer/🦀️.rs"]
pub mod healer;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("sidecars schema"));

/// 📐️ The protocol times in milliseconds (`Protocol` of the schema): lease renewal, record write, record liveness, lease life, log bounds.
pub fn protocol(key: &str) -> u64 { ROOT["definitions"]["Protocol"]["const"][key].as_u64().expect("sidecars protocol key") }

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut root = ROOT.clone();
    root["$ref"] = json!(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&root.to_string()).expect("sidecars definition")
}

/// 🧷️ One child as the topology declares it; `root` says where `script` resolves (`worktree` or `code`, the tree of the code the daemon runs: for the native daemon that is the worktree it was built from); `on_retired` says whether it starts while the origin is retired (`stop` or `run`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Child { pub name: String, pub script: String, pub arguments: Vec<String>, pub roles: Vec<String>, pub requires: String, pub enabled: bool, pub root: String, pub on_retired: String, pub outlives: bool }

/// 🚦️ The retirement of the origin as the supervisor sees it: `None`, `Record` (retired.json in force while the checkout follows the fleet) or `Held` (sync switched off or the retirement not read yet, so the checkout may be stale).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retirement { None, Record, Held }

impl Retirement {
    /// 🔤️ The word the `Retirement` table of the schema uses for it.
    pub fn word(self) -> &'static str { match self { Self::None => "none", Self::Record => "record", Self::Held => "held" } }
}

/// 🚀️ Whether a child of `onRetired` mode `mode` starts under `retirement`: always without retirement, otherwise when the `Retirement` table of the schema lists the retirement for the mode.
pub fn starts_while(mode: &str, retirement: Retirement) -> bool {
    retirement == Retirement::None || ROOT["definitions"]["Retirement"]["const"]["starts"][mode].as_array().is_some_and(|rows| rows.iter().any(|row| row.as_str() == Some(retirement.word())))
}

/// ⏱️ The restart back-off: first delay, ceiling and the run time after which the failure count starts again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Restart { pub initial: u64, pub maximum: u64, pub stable: u64 }

/// 🎚️ The `sidecars` setting of the topology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings { pub enabled: bool, pub start_after_seconds: u64, pub restart: Restart, pub grace_seconds: u64, pub children: Vec<Child> }

impl Settings {
    /// 📖️ Reads the setting from its topology JSON.
    pub fn from_json(value: &Value) -> Result<Self, String> {
        let number = |item: &Value, key: &str| item[key].as_u64().ok_or_else(|| format!("sidecars: {key} is not a count"));
        let text = |item: &Value, key: &str| item[key].as_str().map(str::to_owned).ok_or_else(|| format!("sidecars: {key} is not text"));
        let list = |item: &Value, key: &str| item[key].as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect::<Vec<_>>()).ok_or_else(|| format!("sidecars: {key} is not a list"));
        let children = value["children"].as_array().ok_or("sidecars: children is not a list")?.iter().map(|item| Ok(Child { name: text(item, "name")?, script: text(item, "script")?, arguments: list(item, "arguments")?, roles: list(item, "roles")?, requires: text(item, "requires")?, enabled: item["enabled"].as_bool().ok_or("sidecars: enabled is not a flag")?, root: text(item, "root")?, on_retired: text(item, "onRetired")?, outlives: item["outlives"].as_bool().ok_or("sidecars: outlives is not a flag")? })).collect::<Result<Vec<_>, String>>()?;
        let restart = &value["restart"];
        Ok(Self { enabled: value["enabled"].as_bool().ok_or("sidecars: enabled is not a flag")?, start_after_seconds: number(value, "startAfterSeconds")?, restart: Restart { initial: number(restart, "initialMilliseconds")?, maximum: number(restart, "maximumMilliseconds")?, stable: number(restart, "stableMilliseconds")? }, grace_seconds: number(value, "graceSeconds")?, children })
    }
}

/// ⏱️ The restart delay after `failures` consecutive failed runs: the first delay doubled per failure up to the ceiling.
pub fn backoff(restart: &Restart, failures: u32) -> u64 { restart.maximum.min(restart.initial.saturating_mul(1u64 << failures.saturating_sub(1).min(30))) }

/// 🎯️ The children a machine wants: enabled ones whose role matches, that the `SEMIO_FLEET_SIDECARS` override names (`off` switches all off, a comma list keeps those names) and, for `platform-peer`, only when `peers` other machines of the platform exist.
pub fn wanted<'a>(settings: &'a Settings, server: bool, peers: usize, over: Option<&str>) -> Vec<&'a Child> {
    if !settings.enabled || over == Some("off") { return Vec::new(); }
    let names: Option<Vec<&str>> = over.filter(|text| !text.is_empty()).map(|text| text.split(',').map(str::trim).collect());
    let role = if server { "server" } else { "member" };
    settings.children.iter().filter(|child| child.enabled && child.roles.iter().any(|item| item == role) && (child.requires == "none" || peers > 0) && names.as_ref().is_none_or(|list| list.contains(&child.name.as_str()))).collect()
}

/// 📍️ The record and lease files of the adoption protocol of one sidecar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files { pub record: PathBuf, pub lease: PathBuf }

/// 📍️ The files of one sidecar below the worktree (`.cache/f/sidecars/<name>.json` and `.lease`).
pub fn files(worktree: &Path, name: &str) -> Files {
    let directory = worktree.join(".cache").join("f").join("sidecars");
    Files { record: directory.join(format!("{name}.json")), lease: directory.join(format!("{name}.lease")) }
}

/// #️⃣ The sha256 of an entry script, the identity of the code a launcher started from.
pub fn entry_hash(file: &Path) -> Option<String> { fs::read(file).ok().map(|bytes| sha256_hex(&bytes)) }

/// 🪪️ What the launcher of a sidecar keeps fresh: who runs, since when, when it last wrote, and the hash of its entry script.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record { pub name: String, pub pid: u64, pub start_ms: u64, pub started_ms: u64, pub wall_ms: u64, pub entry_sha256: String }

fn atomic(file: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
    let temporary = file.with_extension(format!("{}.{}.tmp", file.extension().and_then(|item| item.to_str()).unwrap_or(""), std::process::id()));
    let outcome = fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, file));
    if outcome.is_err() { let _ = fs::remove_file(&temporary); }
    outcome
}

/// ✍️ Replaces the record of a sidecar (tmp + rename), validated against the schema.
pub fn write_record(file: &Path, record: &Record) -> Result<(), String> {
    let value = json!({"version": 1, "name": record.name, "pid": record.pid, "startMs": record.start_ms, "startedMs": record.started_ms, "wallMs": record.wall_ms, "entrySha256": record.entry_sha256});
    validator("Record").validate_json(&value.to_string()).map_err(|error| format!("Closed sidecar record required: {error:?}"))?;
    atomic(file, &value.to_string()).map_err(|error| error.to_string())
}

/// 📖️ Reads a record; `None` when there is none or it is not closed.
pub fn read_record(file: &Path) -> Option<Record> {
    let text = fs::read_to_string(file).ok()?;
    validator("Record").validate_json(&text).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    Some(Record { name: value["name"].as_str()?.to_owned(), pid: value["pid"].as_u64()?, start_ms: value["startMs"].as_u64()?, started_ms: value["startedMs"].as_u64()?, wall_ms: value["wallMs"].as_u64()?, entry_sha256: value["entrySha256"].as_str()?.to_owned() })
}

/// 🎫️ The lease file of one launcher: the base path with the launcher's own pid (`<name>.<pid>.lease`).
pub fn lease_of(base: &Path, pid: u64) -> PathBuf {
    let text = base.to_string_lossy();
    PathBuf::from(text.strip_suffix(".lease").map_or_else(|| format!("{text}.{pid}"), |head| format!("{head}.{pid}.lease")))
}

/// ✍️ Renews the lease of a sidecar for the process `pid`.
pub fn write_lease(file: &Path, pid: u64, now: u64) -> Result<(), String> {
    let value = json!({"version": 1, "pid": pid, "wallMs": now});
    validator("Lease").validate_json(&value.to_string()).map_err(|error| format!("Closed sidecar lease required: {error:?}"))?;
    atomic(file, &value.to_string()).map_err(|error| error.to_string())
}

/// ⌛️ Whether the lease ran out: the file is missing or unreadable and `since_ms` is more than `expire` ago, or its last renewal is; a clock that moved back expires nothing.
pub fn lease_expired(file: &Path, now: u64, expire: u64, since_ms: u64) -> bool {
    let wall = fs::read_to_string(file).ok().filter(|text| validator("Lease").validate_json(text).is_ok()).and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["wallMs"].as_u64());
    now.saturating_sub(wall.unwrap_or(since_ms)) > expire
}

/// 🫀️ Whether the launcher named by a record still lives (a reused pid is another process).
pub fn record_lives(record: &Record) -> bool { semio_framework_replica_lock::read::holder_alive(record.pid, record.start_ms) }

/// 💓️ The beat file of a child: process, wall clock of the last write and age of its main loop then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beat { pub file: String, pub pid: u64, pub at_ms: u64, pub loop_age_ms: u64 }

/// 💓️ Reads the beat file the schema declares (`Beats`) for a child below the machine path of the worktree; `None` when none is declared, readable or a beat.
pub fn read_beat(worktree: &Path, name: &str) -> Option<Beat> {
    let declared = &ROOT["definitions"]["Beats"]["const"][name];
    let file = declared["file"].as_str()?;
    let parts: Vec<&str> = declared["directory"].as_array()?.iter().filter_map(Value::as_str).chain(std::iter::once(file)).collect();
    let path = semio_framework_process_machine_state::path(worktree, parts, &|key| std::env::var(key).ok());
    let value: Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    (value["version"] == 1).then_some(())?;
    Some(Beat { file: file.to_owned(), pid: value["pid"].as_u64()?, at_ms: value["atMs"].as_u64()?, loop_age_ms: value["loopAgeMs"].as_u64()? })
}

/// 💓️ The freshest heartbeat a child wrote, from the records `Heartbeats` of the schema declares for it below `<store>/v1/origins/<origin>/`: its file and age; `None` when none is declared or readable.
pub fn heartbeat_age(store: &Path, origin: &str, name: &str, now: u64) -> Option<(String, u64)> {
    let mut best: Option<(String, u64)> = None;
    for row in ROOT["definitions"]["Heartbeats"]["const"][name].as_array().into_iter().flatten() {
        let (Some(file), Some(field)) = (row["file"].as_str(), row["field"].as_str()) else { continue };
        let Some(at) = fs::read_to_string(store.join("v1").join("origins").join(origin).join(file)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value[field].as_u64()) else { continue };
        let age = now.saturating_sub(at);
        if best.as_ref().is_none_or(|(_, known)| age < *known) { best = Some((file.to_owned(), age)); }
    }
    best
}

/// 🩺️ What the verdict on a running child looks at.
pub struct StaleInput<'a> { pub pid: u64, pub started_ms: u64, pub now_ms: u64, pub stale_ms: u64, pub record_silent_ms: Option<u64>, pub beat: Option<&'a Beat>, pub heartbeat: Option<(&'a str, u64)> }

/// 🩺️ The verdict on a running child, shared with the TypeScript twin through the language-agnostic fixture: `heartbeat-stale <file> <n> s old, bound <n> s` when the child runs longer than the bound and its own launcher record has been silent (`record`), its own process beat has stood still (loop age grown by the time since the write) or the freshest of its declared records is as old as the bound, in this order; `None` otherwise.
pub fn stale_note(input: &StaleInput<'_>) -> Option<String> {
    if input.now_ms.saturating_sub(input.started_ms) < input.stale_ms { return None; }
    let own = input.beat.filter(|beat| beat.at_ms >= input.started_ms).map(|beat| (beat.file.as_str(), beat.loop_age_ms + input.now_ms.saturating_sub(beat.at_ms)));
    if own.is_some_and(|(_, age)| age < input.stale_ms) { return None; }
    let found = input.record_silent_ms.filter(|silent| *silent >= input.stale_ms).map(|silent| ("record", silent))
        .or(own)
        .or(input.heartbeat.filter(|(_, age)| *age >= input.stale_ms))?;
    Some(format!("heartbeat-stale {} {} s old, bound {} s", found.0, (found.1 + 500) / 1000, (input.stale_ms + 500) / 1000))
}

/// ⌛️ The verdict on a child whose required record expired (the twin of `sidecarRecordExpiredNoteV1`): `record-expired <file> <n> s old, bound <n> s` when the child runs for the bound and the record is as old as the bound, however alive its own process looks.
pub fn expired_note(started_ms: u64, now_ms: u64, expire_ms: u64, record: Option<(&str, u64)>) -> Option<String> {
    let (file, age) = record?;
    if now_ms.saturating_sub(started_ms) < expire_ms || age < expire_ms { return None; }
    Some(format!("record-expired {} {} s old, bound {} s", file, (age + 500) / 1000, (expire_ms + 500) / 1000))
}

/// 🪪️ What a daemon does with the record of a living sidecar process (the twin of `sidecarClaimVerdictV1`): `free`, `adopted`, `retire-stale` or `retire`.
pub fn claim_verdict(silent_ms: u64, entry_matches: bool, alive_ms: u64, stale_ms: u64) -> &'static str {
    if silent_ms > alive_ms && silent_ms < stale_ms { "free" }
    else if silent_ms <= alive_ms && entry_matches { "adopted" }
    else if silent_ms >= stale_ms { "retire-stale" }
    else { "retire" }
}

/// 🚪️ Whether the supervisor loop may tick (the twin of `sidecarGateOpenV1`): once the attester finished booting, or after the boot grace since the daemon started.
pub fn gate_open(attester_ready: bool, started_ms: u64, now_ms: u64, grace_ms: u64) -> bool { attester_ready || now_ms.saturating_sub(started_ms) >= grace_ms }

/// 🛑️ A child that never beat (the twin of `sidecarStartStalledNoteV1`): `start-stalled no beat <n> s after start, bound <n> s` when it runs for the start deadline and no beat of its own was written since it started (`beat_ms` is the wall clock of the freshest one).
pub fn stalled_note(started_ms: u64, now_ms: u64, deadline_ms: u64, beat_ms: Option<u64>) -> Option<String> {
    let ran = now_ms.saturating_sub(started_ms);
    if ran < deadline_ms || beat_ms.is_some_and(|beat| beat >= started_ms) { return None; }
    Some(format!("start-stalled no beat {} s after start, bound {} s", (ran + 500) / 1000, (deadline_ms + 500) / 1000))
}

/// 📜️ The last lines of a log text (the twin of `sidecarTailLinesV1`): at most `lines`, each without control characters and cut to `characters`, empty lines dropped.
pub fn tail_lines(text: &str, lines: usize, characters: usize) -> Vec<String> {
    let kept: Vec<String> = text.split('\n').map(|line| line.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_owned()).filter(|line| !line.is_empty()).map(|line| line.chars().take(characters).collect()).collect();
    kept[kept.len().saturating_sub(lines)..].to_vec()
}

/// 📜️ The tail of a child's log file: the last `tailBytes` read, then `tail_lines`; empty when the file is not there.
pub fn read_tail(file: &Path) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut handle) = fs::File::open(file) else { return Vec::new() };
    let Ok(size) = handle.metadata().map(|info| info.len()) else { return Vec::new() };
    let length = size.min(protocol("tailBytes"));
    let mut bytes = vec![0u8; length as usize];
    if handle.seek(SeekFrom::Start(size - length)).and_then(|_| handle.read_exact(&mut bytes)).is_err() { return Vec::new(); }
    tail_lines(&String::from_utf8_lossy(&bytes), protocol("tailLines") as usize, protocol("tailLineCharacters") as usize)
}

/// 🩺️ Checks a health record (`origins/<origin>/sidecars.json`) against the closed `Health` schema.
pub fn check_health(value: &Value) -> Result<(), String> { validator("Health").validate_json(&value.to_string()).map(|_| ()).map_err(|error| format!("Closed sidecar health required: {error:?}")) }

/// 👥️ The number of other machines of the same platform that attested within ten minutes (`origins/*/attest.json` of the store).
pub fn count_peers(store: &Path, origin: &str, platform: &str, now: u64) -> usize {
    let mut count = 0;
    for entry in fs::read_dir(store.join("v1").join("origins")).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy() == origin { continue; }
        let Some(value) = fs::read_to_string(entry.path().join("attest.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()) else { continue };
        if value["platform"].as_str() == Some(platform) && value["wallMs"].as_u64().is_some_and(|wall| now.saturating_sub(wall) < 600_000) { count += 1; }
    }
    count
}

/// 👥️ The peer count with a deadline: a store that does not answer within `timeout` counts as unknown (`None`).
pub fn count_peers_bounded(store: &Path, origin: &str, platform: &str, now: u64, timeout: Duration) -> Option<usize> {
    let (sender, receiver) = mpsc::channel();
    let (store, origin, platform) = (store.to_owned(), origin.to_owned(), platform.to_owned());
    thread::spawn(move || { let _ = sender.send(count_peers(&store, &origin, &platform, now)); });
    receiver.recv_timeout(timeout).ok()
}

/// 📜️ Rotates a log that a child keeps open for appending: above `maximum` bytes its last `keep` bytes become `<file>.1` and the file is truncated in place; returns whether it rotated.
pub fn rotate_log(file: &Path, maximum: u64, keep: u64) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(info) = fs::metadata(file) else { return false };
    if !info.is_file() || info.len() <= maximum { return false; }
    let length = keep.min(info.len());
    let mut tail = vec![0u8; length as usize];
    let Ok(mut handle) = fs::File::open(file) else { return false };
    if handle.seek(SeekFrom::Start(info.len() - length)).and_then(|_| handle.read_exact(&mut tail)).is_err() { return false; }
    let mut target = file.as_os_str().to_owned();
    target.push(".1");
    let temporary = file.with_extension(format!("{}.{}.tmp", file.extension().and_then(|item| item.to_str()).unwrap_or("log"), std::process::id()));
    fs::write(&temporary, &tail).and_then(|()| fs::rename(&temporary, PathBuf::from(target))).and_then(|()| fs::OpenOptions::new().write(true).open(file)?.set_len(0)).is_ok()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
