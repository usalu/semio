//! 🛤️ The pool of Cargo lanes: one private target and build directory per running Cargo process, shared warm state per crate set, bounded by count and bytes.
//! The pool model, the claim files and the lane records are those of the unit cache (`../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane`), so native and TypeScript commands share one pool.
//! @see ../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static NATIVE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("native schema"));

fn policy() -> &'static Value { &NATIVE["definitions"]["UnitCache"]["const"] }
fn layout(name: &str) -> &'static str { policy()["layout"][name].as_str().expect("layout name") }
fn rule(name: &str) -> u64 { policy()["pool"][name].as_u64().expect("pool rule") }
fn holder_rule(name: &str) -> u64 { policy()["pool"]["holder"][name].as_u64().expect("holder rule") }
fn lock_rule(name: &str) -> u64 { policy()["lock"][name].as_u64().expect("lock rule") }
/// 💬️ One localized pool message in both languages with its placeholders filled.
pub fn say(name: &str, values: &[(&str, String)]) -> String { joined(&bilingual(&NATIVE["definitions"]["Messages"]["const"], name, values)) }

/// 🧾️ A constant of the native lane protocol.
pub fn protocol(name: &str) -> &'static Value { &NATIVE["definitions"]["Protocol"]["const"]["lanes"][name] }

/// 🕰️ Milliseconds since the Unix epoch.
pub fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🎲️ A fresh hexadecimal nonce: process, counter and time hashed.
pub fn nonce() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let text = format!("{}:{}:{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos()));
    semio_framework_hash::sha256_hex(text.as_bytes())
}

fn valid_id(id: &str) -> bool { (1..=12).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()) }

/// 🪪️ Names a target namespace by its complete authored physical layout.
pub fn target_namespace(version: u64, build: &str, target: &str) -> String {
    let text = format!("{{\"version\":{version},\"build\":{},\"target\":{}}}", serde_json::to_string(build).expect("build"), serde_json::to_string(target).expect("target"));
    format!("{target}-{}", &semio_framework_hash::sha256_hex(text.as_bytes())[..8])
}

/// 🔑️ The affinity key of a crate set: the sorted, de-duplicated names hashed, an empty set (a whole-workspace command) gives `*`.
pub fn crate_key(crates: &[String]) -> String {
    let names: BTreeSet<&String> = crates.iter().collect();
    if names.is_empty() { return "*".to_owned(); }
    let text = serde_json::to_string(&names.into_iter().collect::<Vec<_>>()).expect("crate names");
    semio_framework_hash::sha256_hex(text.as_bytes())[..12].to_owned()
}

#[path = "🌳️source-root/🦀️.rs"]
pub mod source_root;

/// 🌳️ The folder name a tree outside the repository gets inside a lane, `None` for the repository's own sources.
pub fn source_folder(repository: &Path, cargo: &[String]) -> Option<String> {
    let current = std::env::current_dir().ok()?;
    let checkout = |at: &Path| at.join("package.json").is_file() && at.join("📋️project.json").is_file();
    source_root::foreign_source(repository, &current, cargo, &checkout).map(|source| format!("r-{}", workspace_key(&source)))
}

/// 🗺️ The key of a Cargo workspace: the same directory always gives the same key, whatever its spelling.
pub fn workspace_key(workspace: &Path) -> String {
    let absolute = std::path::absolute(workspace).unwrap_or_else(|_| workspace.to_owned());
    let normal: PathBuf = absolute.components().collect();
    semio_framework_hash::sha256_hex(normal.to_string_lossy().as_bytes())[..12].to_owned()
}

/// 🧲️ The affinity of a lane: workspace key and crate key joined; without a crate key a lane has none.
pub fn affinity(workspace: Option<&str>, crate_key: Option<&str>) -> Option<String> {
    let key = crate_key?;
    Some(match workspace { Some(place) if !place.is_empty() => format!("{place}/{key}"), _ => key.to_owned() })
}

/// 🏷️ The build flavour a shared build directory stands for: its own directory name when it names a flavour.
pub fn flavour_of(shared_build: &Path) -> Option<String> {
    let name = shared_build.file_name()?.to_str()?;
    (!name.is_empty() && name.len() <= 16 && name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')).then(|| name.to_owned())
}

/// 🗺️ The directories of one lane inside a cache root.
#[derive(Debug, Clone)]
pub struct LanePaths {
    pub id: String,
    pub base: PathBuf,
    pub target: PathBuf,
    pub build: PathBuf,
    pub temporaries: PathBuf,
    pub live: PathBuf,
    pub stamps: PathBuf,
    pub metadata: PathBuf,
    pub size: PathBuf,
    pub builds: PathBuf,
}

/// 🗺️ Resolves the paths of lane `id`; `None` for an identifier outside the lane grammar.
pub fn lane_paths(root: &Path, id: &str) -> Option<LanePaths> {
    if !valid_id(id) { return None; }
    let base = root.join(layout("lanes")).join(id);
    let target = base.join(target_namespace(layout_number("targetIdentityVersion"), ".", layout("target")));
    Some(LanePaths { id: id.to_owned(), build: base.clone(), target, temporaries: base.join(layout("compilerTemporaries")), live: base.join(layout("live")), stamps: base.join(layout("stamps")), metadata: base.join(layout("metadata")), size: base.join(layout("size")), builds: base.join(layout("builds")), base })
}

fn layout_number(name: &str) -> u64 { policy()["layout"][name].as_u64().expect("layout number") }

/// 📖️ A lane's metadata file.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LaneRecord {
    pub version: u8,
    pub id: String,
    pub created_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavour: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crate_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crates: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_until_ms: Option<u64>,
}

/// 📚️ Reads a lane's metadata file; absent or unreadable metadata is `None`.
pub fn read_lane(root: &Path, id: &str) -> Option<LaneRecord> {
    serde_json::from_slice(&std::fs::read(lane_paths(root, id)?.metadata).ok()?).ok()
}

/// 💾️ Writes a file atomically: a sibling temporary created exclusively, then renamed over the target.
pub fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}", &nonce()[..6]));
    let temporary = PathBuf::from(temporary);
    let outcome = (|| {
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary)?;
        file.write_all(text.as_bytes())?;
        drop(file);
        std::fs::rename(&temporary, path)
    })();
    if outcome.is_err() { let _ = std::fs::remove_file(&temporary); }
    outcome
}

fn touch(path: &Path) {
    let _ = std::fs::OpenOptions::new().write(true).open(path).and_then(|file| file.set_modified(SystemTime::now()));
}

fn holder_alive(pid: u64, start_ms: u64) -> bool {
    const TOLERANCE: u64 = 3000;
    match semio_framework_process_identity::process_start(pid) {
        Some(started) => started.abs_diff(start_ms) <= TOLERANCE,
        None => !semio_framework_process_identity::process_is_absent(pid),
    }
}

fn own_identity() -> (u64, u64) {
    let pid = u64::from(std::process::id());
    (pid, semio_framework_process_identity::process_start(pid).unwrap_or_else(now_ms))
}

#[derive(Deserialize)]
struct Holder {
    pid: u64,
    #[serde(rename = "startMs")]
    start_ms: u64,
    token: Option<String>,
    #[serde(rename = "atMs")]
    at_ms: Option<u64>,
    command: Option<String>,
    note: Option<String>,
}

fn holder_of(path: &Path) -> Option<Holder> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok().filter(|holder: &Holder| holder.pid > 0 && holder.start_ms > 0)
}

fn age_ms(path: &Path) -> Option<u64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(SystemTime::now().duration_since(modified).map_or(0, |elapsed| elapsed.as_millis() as u64))
}

fn stale(path: &Path, stale_ms: u64) -> bool {
    let Some(age) = age_ms(path) else { return false };
    match holder_of(path) {
        None => age > stale_ms,
        Some(holder) => age > 1000 && (!holder_alive(holder.pid, holder.start_ms) || age > 2 * lock_rule("heartbeatMilliseconds") && semio_framework_process_identity::process_start(holder.pid).is_none()),
    }
}

/// 🪪️ One held claim: a file created exclusively and kept fresh by its holder, released by removal.
pub struct Claim { path: PathBuf, token: String, stop: Arc<AtomicBool> }

impl Claim {
    /// 🔓️ Gives the claim back.
    pub fn release(self) { drop(self); }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if holder_of(&self.path).and_then(|holder| holder.token).as_deref() == Some(self.token.as_str()) { let _ = std::fs::remove_file(&self.path); }
    }
}

fn spawn_beat(path: PathBuf, stop: Arc<AtomicBool>, period: u64) {
    std::thread::spawn(move || {
        let mut slept = 0;
        while !stop.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(50));
            slept += 50;
            if slept >= period { slept = 0; touch(&path); }
        }
    });
}

fn try_create(path: &Path, note: Option<&str>) -> Option<Claim> {
    let token = nonce()[..16].to_owned();
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).ok()?;
    let (pid, start_ms) = own_identity();
    let command: String = std::env::args().skip(1).collect::<Vec<_>>().join(" ").chars().take(240).collect();
    let row = serde_json::json!({"pid": pid, "startMs": start_ms, "token": token, "atMs": now_ms(), "command": command, "note": note.map(|text| text.chars().take(120).collect::<String>())});
    let row = if note.is_none() { let mut plain = row; plain.as_object_mut().map(|map| map.remove("note")); plain } else { row };
    file.write_all(row.to_string().as_bytes()).ok()?;
    drop(file);
    let stop = Arc::new(AtomicBool::new(false));
    spawn_beat(path.to_owned(), stop.clone(), lock_rule("heartbeatMilliseconds"));
    Some(Claim { path: path.to_owned(), token, stop })
}

/// 🧱️ Creates `directory` only below a parent that already exists, so the state of a cache root is never born inside the empty mount point of an image that is not attached (the root of an attached image exists before anything is written below it); `Ok` when it exists afterwards.
pub fn create_below_existing(directory: &Path) -> std::io::Result<()> {
    if directory.is_dir() { return Ok(()); }
    if !directory.parent().is_some_and(Path::is_dir) { return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "cache root is not present")); }
    match std::fs::create_dir(directory) { Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => Err(error), _ => Ok(()) }
}

/// 🚪️ Takes the claim `name` only if it is free right now, replacing a dead or silent holder; never waits; never creates the cache root above its claim directory.
pub fn try_claim(directory: &Path, name: &str, note: Option<&str>) -> Option<Claim> {
    create_below_existing(directory).ok()?;
    let path = directory.join(format!("{name}.lock"));
    for _ in 0..2 {
        if let Some(claim) = try_create(&path, note) { return Some(claim); }
        if !stale(&path, lock_rule("staleMilliseconds")) { return None; }
        let mut grave = path.as_os_str().to_owned();
        grave.push(format!(".dead-{}", &nonce()[..8]));
        let grave = PathBuf::from(grave);
        if std::fs::rename(&path, &grave).is_err() { continue; }
        if !stale(&grave, lock_rule("staleMilliseconds")) { let _ = std::fs::hard_link(&grave, &path); }
        let _ = std::fs::remove_file(&grave);
    }
    None
}

/// 👁️ Whether the claim `name` is held right now by a live, recently beating holder; reads only.
pub fn claim_held(directory: &Path, name: &str) -> bool {
    let path = directory.join(format!("{name}.lock"));
    age_ms(&path).is_some() && !stale(&path, lock_rule("staleMilliseconds"))
}

/// 🪪️ The live holder of a claim as data: its process, when it took the claim (ms) and the command line it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolderInfo { pub pid: u64, pub at_ms: Option<u64>, pub command: Option<String> }

/// 🪪️ Who holds the claim `name` right now, as data; `None` while it is free or its holder is silent.
pub fn claim_info(directory: &Path, name: &str) -> Option<HolderInfo> {
    if !claim_held(directory, name) { return None; }
    holder_of(&directory.join(format!("{name}.lock"))).map(|holder| HolderInfo { pid: holder.pid, at_ms: holder.at_ms, command: holder.command })
}

/// 🪪️ Who holds the claim `name` right now, for a wait message.
pub fn claim_holder(directory: &Path, name: &str) -> Option<String> {
    let path = directory.join(format!("{name}.lock"));
    if !claim_held(directory, name) { return None; }
    let holder = holder_of(&path)?;
    let minutes = holder.at_ms.map_or(0, |at| now_ms().saturating_sub(at) / 60000);
    let command: String = holder.command.unwrap_or_default().chars().take(120).collect();
    Some(format!("pid {}{}, {minutes} min", holder.pid, if command.is_empty() { String::new() } else { format!(", command {command}") }) + &holder.note.map(|note| format!(", {note}")).unwrap_or_default())
}

/// 🫀️ The lease rule of a lane holder, pure: a holder keeps its lane while the lane saw work within `idle_ms` (schema `pool.holder.idleMilliseconds`) or a descendant of the holder (its cargo or rustc child) still runs; a holder that is alive with neither pins nothing. The corpus of the unit cache (`🧪️tests/🫀️holder-idle`) proves it against the TypeScript rule and its Python oracle.
pub fn holder_leased(activity_age_ms: u64, active_descendants: u64, idle_ms: u64) -> bool { activity_age_ms < idle_ms || active_descendants > 0 }

/// 🏃️ How many descendants of `root` still run in a process table of `(pid, ppid, state)` rows: every one of the tree but the root and the zombies that only wait to be reaped.
pub fn active_descendants(rows: &[(u64, u64, String)], root: u64) -> u64 {
    let mut seen = vec![root];
    let mut index = 0;
    let mut count = 0;
    while index < seen.len() {
        let parent = seen[index];
        index += 1;
        for (pid, ppid, state) in rows {
            if *ppid == parent && !seen.contains(pid) {
                seen.push(*pid);
                if !state.starts_with('Z') { count += 1; }
            }
        }
    }
    count
}

/// 📸️ Parses the output of `ps -A -o pid=,ppid=,stat=,time=` into `(pid, ppid, state)` rows; unreadable lines are skipped.
pub fn parse_process_table(text: &str) -> Vec<(u64, u64, String)> {
    text.lines().filter_map(|line| {
        let mut part = line.split_whitespace();
        let (pid, ppid, state) = (part.next()?.parse().ok()?, part.next()?.parse().ok()?, part.next()?.to_owned());
        part.next()?;
        Some((pid, ppid, state))
    }).collect()
}

fn read_process_table() -> Vec<(u64, u64, String)> {
    if cfg!(windows) { return Vec::new(); }
    std::process::Command::new("ps").args(["-A", "-o", "pid=,ppid=,stat=,time="]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok().filter(|run| run.status.success()).map(|run| parse_process_table(&String::from_utf8_lossy(&run.stdout))).unwrap_or_default()
}

fn modified_ms(path: &Path) -> u64 {
    std::fs::metadata(path).and_then(|row| row.modified()).ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn child_directories(path: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(path).map(|entries| entries.flatten().filter(|entry| entry.path().is_dir()).map(|entry| entry.path()).collect()).unwrap_or_default()
}

/// 🕰️ When the lane last saw work, in milliseconds: the newest of its use stamp, its holders' start and the modification times of its base, target, temporaries and the `deps` directories of the profiles below the target; the heartbeat of a holder is no work.
pub fn lane_activity_ms(paths: &LanePaths, started: &[u64]) -> u64 {
    let used = std::fs::read(&paths.metadata).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|row| row["usedMs"].as_u64()).unwrap_or(0);
    let profiles: Vec<PathBuf> = child_directories(&paths.target).into_iter().flat_map(|directory| { let mut all = child_directories(&directory); all.push(directory); all }).collect();
    let mut newest = used.max(started.iter().copied().max().unwrap_or(0));
    for path in [&paths.metadata, &paths.base, &paths.target, &paths.temporaries] { newest = newest.max(modified_ms(path)); }
    for directory in &profiles { newest = newest.max(modified_ms(directory)).max(modified_ms(&directory.join("deps"))); }
    newest
}

/// 🫀️ Whether the lane is leased: a marker of the lane belongs to a live process that still holds it (see [`holder_leased`]; the process table is read only for a lane without recent work, an unreadable table counts as running work). A holder whose event loop is busy for long is still a holder however old its heartbeat; a dead one frees the lane.
pub fn lane_live(paths: &LanePaths) -> bool {
    lane_live_with(paths, now_ms(), read_process_table)
}

/// 🫀️ [`lane_live`] at a given time with a given process table.
pub fn lane_live_with(paths: &LanePaths, now: u64, table: impl FnOnce() -> Vec<(u64, u64, String)>) -> bool {
    let Ok(entries) = std::fs::read_dir(&paths.live) else { return false };
    let (mut holders, mut starts) = (Vec::new(), Vec::new());
    for entry in entries.flatten() {
        match holder_of(&entry.path()) {
            Some(holder) if holder_alive(holder.pid, holder.start_ms) => {
                holders.push(holder.pid);
                if let Some(started) = std::fs::read(entry.path()).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|row| row["startedMs"].as_u64()) { starts.push(started); }
            }
            _ => { let _ = std::fs::remove_file(entry.path()); }
        }
    }
    if holders.is_empty() { return false; }
    let age = now.saturating_sub(lane_activity_ms(paths, &starts));
    let idle = holder_rule("idleMilliseconds");
    if holder_leased(age, 0, idle) { return true; }
    let rows = table();
    rows.is_empty() || holders.iter().any(|pid| holder_leased(age, active_descendants(&rows, *pid), idle))
}

/// 🫀️ The start of every running holder of a lane, read without changing anything: a marker of a dead process is no holder, an unreadable directory or marker is a holder of unknown start (`None`), a vanished marker was released.
pub fn holder_starts(paths: &LanePaths) -> Vec<Option<u64>> {
    let entries = match std::fs::read_dir(&paths.live) {
        Ok(entries) => entries,
        Err(error) => return if error.kind() == std::io::ErrorKind::NotFound { Vec::new() } else { vec![None] },
    };
    entries.flatten().filter_map(|entry| {
        let bytes = match std::fs::read(entry.path()) {
            Ok(bytes) => bytes,
            Err(error) => return (error.kind() != std::io::ErrorKind::NotFound).then_some(None),
        };
        let Ok(row) = serde_json::from_slice::<Value>(&bytes) else { return Some(None) };
        match (row["pid"].as_u64(), row["startMs"].as_u64()) {
            (Some(pid), Some(start)) if pid > 0 && start > 0 => holder_alive(pid, start).then(|| row["startedMs"].as_u64()),
            _ => Some(None),
        }
    }).collect()
}

/// 🕰️ When a lane was last used: the later of its recorded use stamp and the modification time of its metadata, else of its directory.
pub fn lane_used_ms(root: &Path, id: &str) -> u64 {
    let Some(paths) = lane_paths(root, id) else { return 0 };
    let stamp = |path: &Path| std::fs::metadata(path).ok().and_then(|meta| meta.modified().ok()).and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis() as u64);
    let record = read_lane(root, id);
    record.as_ref().and_then(|row| row.used_ms).unwrap_or(0).max(stamp(&paths.metadata)).max(if record.is_none() { stamp(&paths.base) } else { 0 })
}

/// 🛡️ Whether a lane is a retained product lane or held for a restart.
pub fn lane_retained(id: &str, last_used_ms: u64, now: u64, hold_until_ms: Option<u64>) -> bool {
    let product = policy()["pool"]["product"]["prefix"].as_str().expect("product prefix");
    let retain = policy()["pool"]["product"]["retainMilliseconds"].as_u64().expect("retain");
    (id.starts_with(product) && now.saturating_sub(last_used_ms) < retain) || hold_until_ms.is_some_and(|until| now < until)
}

/// 🌡️ Whether a lane of a declared build flavour was used recently.
pub fn lane_recent(flavour: Option<&str>, last_used_ms: u64, now: u64) -> bool {
    flavour.is_some() && now.saturating_sub(last_used_ms) < rule("recentMilliseconds")
}

/// 📌️ Releases the unit pins of a lane that are older than its previous build, after a build of it ended successfully (pin files `<lane>.<build>.jsonl`).
/// @see ../../../../🏗️build/🗄️cas/🫂️holders/eviction.ts reads the pins
pub fn release_superseded_pins(root: &Path, id: &str) {
    let Ok(entries) = std::fs::read_dir(root.join(layout("pins"))) else { return };
    let mut pins: Vec<(u64, PathBuf)> = entries.filter_map(Result::ok).filter_map(|entry| Some((entry.file_name().to_str()?.strip_suffix(".jsonl")?.strip_prefix(id)?.strip_prefix('.')?.parse().ok()?, entry.path()))).collect();
    pins.sort_unstable_by(|left, right| right.0.cmp(&left.0));
    for (_, path) in pins.into_iter().skip(2) { let _ = std::fs::remove_file(path); }
}

/// 🧾️ The starts of the last builds of a lane, newest first, and those among them that did not end on their own (`lane.builds`, schema `LaneBuilds`).
fn builds_row(root: &Path, id: &str) -> (Vec<u64>, Vec<u64>) {
    let Some(paths) = lane_paths(root, id) else { return (Vec::new(), Vec::new()) };
    let Ok(bytes) = std::fs::read(paths.builds) else { return (Vec::new(), Vec::new()) };
    let Ok(row) = serde_json::from_slice::<Value>(&bytes) else { return (Vec::new(), Vec::new()) };
    if row["version"] != 1 { return (Vec::new(), Vec::new()); }
    let numbers = |name: &str| -> Vec<u64> { row[name].as_array().map(|list| list.iter().filter_map(Value::as_u64).collect()).unwrap_or_default() };
    let mut starts = numbers("startedMs");
    starts.sort_unstable_by(|left, right| right.cmp(left));
    starts.truncate(policy()["laneUnits"]["recordedBuilds"].as_u64().expect("recorded builds") as usize);
    let interrupted = numbers("interruptedMs").into_iter().filter(|value| starts.contains(value)).collect();
    (starts, interrupted)
}

fn write_builds(root: &Path, id: &str, starts: &[u64], interrupted: &[u64]) {
    let Some(paths) = lane_paths(root, id) else { return };
    let row = if interrupted.is_empty() { serde_json::json!({"version": 1, "startedMs": starts}) } else { serde_json::json!({"version": 1, "startedMs": starts, "interruptedMs": interrupted}) };
    let _ = write_atomic(&paths.builds, &row.to_string());
}

/// 🧮️ The builds that count as evidence of which units a build used: the recorded starts without the interrupted ones, newest first. Pure.
pub fn counted_builds(started: &[u64], interrupted: &[u64]) -> Vec<u64> {
    let mut counted: Vec<u64> = started.iter().copied().filter(|value| !interrupted.contains(value)).collect();
    counted.sort_unstable_by(|left, right| right.cmp(left));
    counted
}

/// 🧾️ When the last builds of a lane that ended on their own started, newest first.
pub fn read_builds(root: &Path, id: &str) -> Vec<u64> {
    let (starts, interrupted) = builds_row(root, id);
    counted_builds(&starts, &interrupted)
}

/// 🪦️ Records that the build of the lane that started at `started_ms` did not end on its own: the units it finished stay referenced until enough builds that did end have followed. Idempotent; an unrecorded start changes nothing.
pub fn record_lane_interruption(root: &Path, id: &str, started_ms: u64) {
    let (starts, mut interrupted) = builds_row(root, id);
    if !starts.contains(&started_ms) || interrupted.contains(&started_ms) { return; }
    interrupted.push(started_ms);
    write_builds(root, id, &starts, &interrupted);
}

/// 🚪️ A lane in use by this process: its live marker is kept fresh until [`Entered::release`].
pub struct Entered { pub paths: LanePaths, marker: PathBuf, stop: Arc<AtomicBool> }

/// 🪪️ Who a lane belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner { pub session: String, pub agent: String }

impl Owner {
    /// 🔑️ The owner key of a lane: session and agent.
    pub fn key(&self) -> String { format!("{}|{}", self.session, self.agent) }
}

/// 🚪️ Registers one running command in its lane and records who uses it for which crate set.
pub fn enter_lane(root: &Path, id: &str, owner: Option<&Owner>, crates: Option<&[String]>, flavour: Option<&str>, workspace: Option<&Path>) -> std::io::Result<Entered> {
    let paths = lane_paths(root, id).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "Invalid Cargo lane identifier"))?;
    for directory in [&paths.target, &paths.build, &paths.live, &paths.stamps] { std::fs::create_dir_all(directory)?; }
    let before = read_lane(root, id);
    let names: Option<Vec<String>> = crates.map(|list| list.iter().collect::<BTreeSet<_>>().into_iter().cloned().collect()).or_else(|| before.as_ref().and_then(|row| row.crates.clone()));
    let (session, agent) = owner.map(|who| (Some(who.session.clone()), Some(who.agent.clone()))).unwrap_or_else(|| before.as_ref().map_or((None, None), |row| (row.session.clone(), row.agent.clone())));
    let record = LaneRecord {
        version: 1,
        id: id.to_owned(),
        created_ms: before.as_ref().map_or_else(now_ms, |row| row.created_ms),
        used_ms: Some(now_ms()),
        flavour: flavour.map(str::to_owned).or_else(|| before.as_ref().and_then(|row| row.flavour.clone())),
        session,
        agent,
        workspace: workspace.map(workspace_key).or_else(|| before.as_ref().and_then(|row| row.workspace.clone())),
        crate_key: names.as_deref().map(crate_key),
        crates: names.map(|list| list.into_iter().take(rule("listedCrates") as usize).collect()),
        hold_until_ms: None,
    };
    write_atomic(&paths.metadata, &serde_json::to_string(&record).map_err(std::io::Error::other)?)?;
    let started = now_ms();
    let (mut starts, interrupted) = builds_row(root, id);
    starts.insert(0, started);
    starts.sort_unstable_by(|left, right| right.cmp(left));
    starts.truncate(policy()["laneUnits"]["recordedBuilds"].as_u64().expect("recorded builds") as usize);
    write_builds(root, id, &starts, &interrupted.into_iter().filter(|value| starts.contains(value)).collect::<Vec<_>>());
    let marker = paths.live.join(format!("{}-{}", std::process::id(), &nonce()[..6]));
    let (pid, start_ms) = own_identity();
    write_atomic(&marker, &serde_json::json!({"pid": pid, "startMs": start_ms, "startedMs": started}).to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    spawn_beat(marker.clone(), stop.clone(), policy()["slot"]["heartbeatMilliseconds"].as_u64().expect("heartbeat"));
    Ok(Entered { paths, marker, stop })
}

impl Entered {
    /// 🔓️ Leaves the lane: removes the live marker and stamps the use time.
    pub fn release(&self) {
        self.stop.store(true, Ordering::Release);
        let _ = std::fs::remove_file(&self.marker);
        if let Some(mut record) = read_lane(&self.paths.base.parent().and_then(Path::parent).unwrap_or(Path::new("")), &self.paths.id) {
            record.used_ms = Some(now_ms());
            let _ = write_atomic(&self.paths.metadata, &serde_json::to_string(&record).unwrap_or_default());
        }
    }
}

/// 🏊️ One lane as the pool sees it.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct PoolLane {
    pub id: String,
    pub claimed: bool,
    pub last_used_ms: u64,
    pub workspace: Option<String>,
    pub crate_key: String,
    pub bytes: Option<u64>,
    pub owner: Option<String>,
    pub product: bool,
    pub retained: bool,
    pub held: bool,
    pub recent: bool,
    pub flavour: Option<String>,
    pub written_bytes: Option<u64>,
}

/// 📐️ The bounds of the pool.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PoolBounds { pub maximum_lanes: usize, pub maximum_live_lanes: usize, pub quota_bytes: u64 }

/// 🪣️ The bounds of the pool for a byte quota.
pub fn pool_bounds(quota_bytes: u64) -> PoolBounds {
    PoolBounds { maximum_lanes: rule("maximumLanes") as usize, maximum_live_lanes: rule("maximumLiveLanes") as usize, quota_bytes }
}

/// 💰️ The recorded bytes the idle lanes may hold: the lane share of the smaller of the capacity and the machine store quota.
pub fn pool_quota_bytes(capacity_bytes: u64, machine_store_quota_bytes: Option<u64>) -> u64 {
    let share = policy()["gc"]["laneShare"].as_f64().expect("lane share");
    (capacity_bytes.min(machine_store_quota_bytes.unwrap_or(capacity_bytes)) as f64 * share).floor() as u64
}

/// 🎯️ What an acquisition does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice { Warm(String), Kin(String), Lru(String), New, Busy(Option<String>) }

impl Choice {
    /// 🏷️ The kind of the choice as the pool vectors spell it.
    pub fn kind(&self) -> &'static str {
        match self { Self::Warm(_) => "warm", Self::Kin(_) => "kin", Self::Lru(_) => "lru", Self::New => "new", Self::Busy(_) => "busy" }
    }
}

/// 🧾️ What one acquisition asks for.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Request { pub workspace: Option<String>, pub crate_key: String, pub owner: Option<String>, pub flavour: Option<String>, pub share: bool }

fn same_focus(lane: &PoolLane, request: &Request) -> bool {
    lane.workspace.as_deref().unwrap_or("") == request.workspace.as_deref().unwrap_or("") && lane.crate_key == request.crate_key
}

fn newest(left: &PoolLane, right: &PoolLane) -> std::cmp::Ordering { right.last_used_ms.cmp(&left.last_used_ms).then_with(|| left.id.cmp(&right.id)) }
fn oldest(left: &PoolLane, right: &PoolLane) -> std::cmp::Ordering { left.last_used_ms.cmp(&right.last_used_ms).then_with(|| left.id.cmp(&right.id)) }
fn recorded<'a>(lanes: impl IntoIterator<Item = &'a PoolLane>) -> u64 { lanes.into_iter().map(|lane| lane.bytes.unwrap_or(0)).sum() }

/// 🧭️ Chooses the lane of one acquisition. Pure and deterministic: the newest free lane of the same workspace and crate set stays warm; a lane of the same owner, crate set and flavour held by a live process is waited for for as long as it lives, never copied; otherwise, when the request keeps no incremental session (`share`: a check, test or one-off build), the newest free lane of the same workspace and flavour is taken whatever crate set it was built for (`kin`), because Cargo keeps the dependency units of that lane fresh for every workspace of the checkout; otherwise the pool grows inside its bounds, else the least recently used free lane is reused, else the pool grows up to the live maximum and only then waits.
pub fn plan_acquire(lanes: &[PoolLane], request: &Request, bounds: &PoolBounds, unavailable: &BTreeSet<String>) -> Choice {
    let free: Vec<&PoolLane> = lanes.iter().filter(|lane| !lane.claimed && !lane.product && !unavailable.contains(&lane.id)).collect();
    if let Some(warm) = free.iter().filter(|lane| same_focus(lane, request)).min_by(|a, b| newest(a, b)) { return Choice::Warm(warm.id.clone()); }
    let twin = if request.owner.is_none() || request.crate_key.is_empty() { None } else {
        lanes.iter().find(|lane| lane.claimed && !lane.product && lane.owner == request.owner && same_focus(lane, request) && lane.flavour == request.flavour)
    };
    if let Some(twin) = twin { return Choice::Busy(Some(twin.id.clone())); }
    if request.share {
        let kin = free.iter().filter(|lane| !lane.held && !lane.crate_key.is_empty() && lane.workspace.as_deref().unwrap_or("") == request.workspace.as_deref().unwrap_or("") && lane.flavour == request.flavour).min_by(|a, b| newest(a, b));
        if let Some(kin) = kin { return Choice::Kin(kin.id.clone()); }
    }
    let counted: Vec<&PoolLane> = lanes.iter().filter(|lane| !lane.held).collect();
    if counted.len() < bounds.maximum_lanes && recorded(counted.iter().copied()) <= bounds.quota_bytes { return Choice::New; }
    if let Some(cold) = free.iter().filter(|lane| !lane.held).min_by(|a, b| oldest(a, b)) { return Choice::Lru(cold.id.clone()); }
    if counted.len() < bounds.maximum_live_lanes { Choice::New } else { Choice::Busy(None) }
}

/// 👯️ Chooses the idle lanes that copy another lane of the same owner, workspace, crate set and flavour; one is kept, the others go whatever the bounds say.
pub fn plan_duplicates(lanes: &[PoolLane], requested: &[String]) -> Vec<String> {
    let mut groups: BTreeMap<String, Vec<&PoolLane>> = BTreeMap::new();
    for lane in lanes {
        if let (Some(owner), false, false, false) = (&lane.owner, lane.crate_key.is_empty(), lane.product, lane.held) {
            groups.entry([owner.as_str(), lane.workspace.as_deref().unwrap_or(""), lane.crate_key.as_str(), lane.flavour.as_deref().unwrap_or("")].join("\n")).or_default().push(lane);
        }
    }
    let asked: BTreeSet<&String> = requested.iter().collect();
    let mut victims: Vec<&PoolLane> = Vec::new();
    for group in groups.values().filter(|group| group.len() >= 2) {
        let kept = group.iter().filter(|lane| lane.claimed).min_by(|a, b| newest(a, b)).or_else(|| group.iter().filter(|lane| asked.contains(&lane.id)).min_by(|a, b| newest(a, b))).or_else(|| group.iter().min_by(|a, b| newest(a, b))).copied();
        victims.extend(group.iter().filter(|lane| Some(**lane) != kept && !lane.claimed && !asked.contains(&lane.id)).copied());
    }
    victims.sort_by(|a, b| oldest(a, b));
    victims.into_iter().map(|lane| lane.id.clone()).collect()
}

/// ✂️ Chooses the idle lanes to remove so the pool is back inside its bounds: idle copies first, then least recently used, never a claimed or requested lane, a recent lane of a declared flavour only under pressure.
pub fn plan_trim(lanes: &[PoolLane], bounds: &PoolBounds, requested: &[String], pressure: bool) -> Vec<String> {
    let asked: BTreeSet<&String> = requested.iter().collect();
    let copies = plan_duplicates(lanes, requested);
    let gone: BTreeSet<&String> = copies.iter().collect();
    let mut victims = copies.clone();
    let mut count = lanes.len() as i64 - copies.len() as i64;
    let mut bytes = recorded(lanes.iter().filter(|lane| !gone.contains(&lane.id))) as i64;
    let mut candidates: Vec<&PoolLane> = lanes.iter().filter(|lane| !gone.contains(&lane.id) && !lane.claimed && !asked.contains(&lane.id) && (pressure || !lane.recent)).collect();
    candidates.sort_by(|a, b| oldest(a, b));
    for lane in candidates {
        if count <= bounds.maximum_lanes as i64 && bytes <= bounds.quota_bytes as i64 { break; }
        victims.push(lane.id.clone());
        count -= 1;
        bytes -= lane.bytes.unwrap_or(0) as i64;
    }
    victims
}

/// 📦️ The bytes the lanes of the largest declared build flavour need.
pub fn pool_need_bytes(lanes: &[PoolLane]) -> u64 {
    let mut sums: HashMap<&str, u64> = HashMap::new();
    for lane in lanes { if let Some(flavour) = &lane.flavour { *sums.entry(flavour).or_default() += lane.bytes.unwrap_or(0); } }
    sums.into_values().max().unwrap_or(0)
}

/// 🛡️ The lanes the pool bounds apply to: a retained lane is neither counted nor ever a victim.
pub fn bounded_pool(lanes: &[PoolLane]) -> Vec<PoolLane> { lanes.iter().filter(|lane| !lane.retained).cloned().collect() }

/// 📏️ The size last measured for a lane without the part its incremental sessions hold.
pub fn lane_bytes(root: &Path, id: &str) -> Option<u64> {
    let row: Value = serde_json::from_slice(&std::fs::read(lane_paths(root, id)?.size).ok()?).ok()?;
    Some(row["bytes"].as_u64()?.saturating_sub(row["incrementalBytes"].as_u64()?))
}

/// 🧬️ The identifiers of the lanes that exist in a cache root.
pub fn lane_ids(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(layout("lanes"))) else { return Vec::new() };
    let mut ids: Vec<String> = entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| valid_id(name)).collect();
    ids.sort();
    ids
}

/// 🔒️ Whether `id` is a reserved lane that no pool, trim or collection touches.
pub fn reserved(id: &str) -> bool { policy()["pool"]["reserved"].as_array().is_some_and(|list| list.iter().any(|item| item == id)) }

/// 🔭️ Reads the pool of a cache root; the reserved default lane is not part of it.
pub fn read_pool(root: &Path, now: u64) -> Vec<PoolLane> {
    let locks = root.join(layout("locks"));
    let product = policy()["pool"]["product"]["prefix"].as_str().expect("product prefix");
    lane_ids(root).into_iter().filter(|id| !reserved(id)).filter_map(|id| {
        let paths = lane_paths(root, &id)?;
        let last_used_ms = lane_used_ms(root, &id);
        let record = read_lane(root, &id);
        let flavour = record.as_ref().and_then(|row| row.flavour.clone());
        let hold = record.as_ref().and_then(|row| row.hold_until_ms);
        let is_product = id.starts_with(product);
        Some(PoolLane {
            product: is_product,
            owner: record.as_ref().and_then(|row| Some(Owner { session: row.session.clone()?, agent: row.agent.clone()? }.key())),
            retained: lane_retained(&id, last_used_ms, now, hold),
            held: hold.is_some_and(|until| now < until) && !is_product,
            recent: lane_recent(flavour.as_deref(), last_used_ms, now),
            claimed: claim_held(&locks, &format!("lane-{id}")) || lane_live(&paths),
            workspace: record.as_ref().and_then(|row| row.workspace.clone()),
            crate_key: record.as_ref().and_then(|row| row.crate_key.clone()).unwrap_or_default(),
            bytes: lane_bytes(root, &id),
            flavour,
            written_bytes: None,
            last_used_ms,
            id,
        })
    }).collect()
}

/// 🪪️ Names who holds the given lanes for a wait message.
pub fn lane_holders(root: &Path, ids: &[String]) -> String {
    let locks = root.join(layout("locks"));
    let listed = rule("listedHolders") as usize;
    let named: Vec<String> = ids.iter().filter_map(|id| {
        let holder = claim_holder(&locks, &format!("lane-{id}"))?;
        let lane = read_lane(root, id);
        Some(format!("{id}: {holder}{}", lane.and_then(|row| row.agent).map(|agent| format!(", agent {agent}")).unwrap_or_default()))
    }).collect();
    if named.is_empty() { return "nobody readable".to_owned(); }
    let shown = named.iter().take(listed).cloned().collect::<Vec<_>>().join("; ");
    if named.len() > listed { format!("{shown}; and {} more", named.len() - listed) } else { shown }
}

/// 🛡️ Keeps whole lanes with unresolved receipt custody, links, unreadable entries or an exceeded scan bound.
pub fn lane_removal_unencumbered(base: &Path) -> bool {
    let Ok(root) = std::fs::symlink_metadata(base) else { return false };
    if !root.is_dir() || root.file_type().is_symlink() { return false; }
    let mut pending = std::collections::VecDeque::from([base.to_path_buf()]);
    let mut directories = 1u64;
    let mut entries = 0u64;
    while let Some(directory) = pending.pop_front() {
        let Ok(rows) = std::fs::read_dir(directory) else { return false };
        for row in rows {
            let Ok(row) = row else { return false };
            entries += 1;
            if entries > retention::limit("scanMaximumEntries") { return false; }
            let name = row.file_name();
            if name == retention::removal_binding() || name == retention::layout("destination") || name == retention::rules()["ledger"].as_str().expect("ledger name") { return false; }
            let Ok(kind) = row.file_type() else { return false };
            if kind.is_symlink() { return false; }
            if kind.is_dir() {
                directories += 1;
                if directories > retention::limit("scanMaximumDirectories") { return false; }
                pending.push_back(row.path());
            } else if !kind.is_file() { return false; }
        }
    }
    true
}

/// 🗑️ Removes one idle lane under its own claim, never while a live marker exists or a restart hold runs; `false` when the lane is held, live or already gone.
pub fn remove_idle_lane(root: &Path, id: &str, now: u64) -> bool { remove_idle_lane_if(root, id, now, &|| true) }

/// 🔐️ Removes one lane only while holding its exclusive lane claim (one non-blocking try, skipped when held) and only when `still` confirms, under that claim, what the caller's plan assumed (for example that the lane is still idle); a modification time alone never removes a lane. `false` when the claim is held, a live marker or restart hold exists, `still` refuses or the lane is gone.
pub fn remove_idle_lane_if(root: &Path, id: &str, now: u64, still: &dyn Fn() -> bool) -> bool {
    let Some(paths) = lane_paths(root, id) else { return false };
    let Some(claim) = try_claim(&root.join(layout("locks")), &format!("lane-{id}"), None) else { return false };
    let removable = !lane_live(&paths) && !read_lane(root, id).and_then(|row| row.hold_until_ms).is_some_and(|until| now < until) && still() && lane_removal_unencumbered(&paths.base);
    let removed = removable && std::fs::remove_dir_all(&paths.base).is_ok();
    claim.release();
    removed
}

/// 🧹️ Removes the idle lanes the pool must shed, never one the starting build requests; returns how many went and the recorded bytes freed.
pub fn trim_pool(root: &Path, bounds: &PoolBounds, now: u64, requested: &[String], flavour: Option<&str>, pressure: bool) -> (usize, u64) {
    let lanes = bounded_pool(&read_pool(root, now));
    let sizes: HashMap<&str, u64> = lanes.iter().map(|lane| (lane.id.as_str(), lane.bytes.unwrap_or(0))).collect();
    let need = pool_need_bytes(&lanes);
    let mut asked: Vec<String> = requested.to_vec();
    asked.extend(lanes.iter().filter(|lane| flavour.is_some() && lane.flavour.as_deref() == flavour && lane.recent).map(|lane| lane.id.clone()));
    let widened = PoolBounds { quota_bytes: bounds.quota_bytes.max(need), ..*bounds };
    let (mut removed, mut freed) = (0, 0);
    for id in plan_trim(&lanes, &widened, &asked, pressure) {
        if remove_idle_lane(root, &id, now) { removed += 1; freed += sizes.get(id.as_str()).copied().unwrap_or(0); }
    }
    (removed, freed)
}

/// 🧟️ One lane as the reaper of orphans sees it: whether its `lane.json` exists and parses, whether a claim or a live process holds it and when it was last used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanProbe { pub id: String, pub recorded: bool, pub claimed: bool, pub last_used_ms: u64 }

/// 🧟️ Chooses the orphaned lanes to reap: no `lane.json`, no claim and no live holder, unused for at least `grace_ms`; oldest first. Pure; the TypeScript `planOrphanLanesV1` is its twin.
/// @see ../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧟️lane-reaping/🔣️.json
pub fn plan_orphan_lanes(lanes: &[OrphanProbe], now: u64, grace_ms: u64) -> Vec<String> {
    let mut rows: Vec<&OrphanProbe> = lanes.iter().filter(|lane| !lane.recorded && !lane.claimed && now.saturating_sub(lane.last_used_ms) >= grace_ms).collect();
    rows.sort_by(|a, b| a.last_used_ms.cmp(&b.last_used_ms).then_with(|| a.id.cmp(&b.id)));
    rows.into_iter().map(|lane| lane.id.clone()).collect()
}

/// 🧮️ Chooses the idle lanes beyond the lane cap of their workspace, least recently used first, never a claimed, held, retained, product, recent or requested lane. Pure; the TypeScript `planWorkspaceCapV1` is its twin.
/// @see ../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧟️lane-reaping/🔣️.json
pub fn plan_workspace_cap(lanes: &[PoolLane], maximum: usize, requested: &[String]) -> Vec<String> {
    let mut groups: BTreeMap<&str, Vec<&PoolLane>> = BTreeMap::new();
    for lane in lanes.iter().filter(|lane| !lane.product) {
        if let Some(workspace) = lane.workspace.as_deref().filter(|name| !name.is_empty()) { groups.entry(workspace).or_default().push(lane); }
    }
    let mut victims: Vec<&PoolLane> = Vec::new();
    for group in groups.values_mut() {
        group.sort_by(|a, b| oldest(a, b));
        let mut excess = group.len() as i64 - maximum as i64;
        for lane in group.iter().copied() {
            if excess <= 0 { break; }
            if lane.claimed || lane.held || lane.retained || lane.recent || requested.contains(&lane.id) { continue; }
            victims.push(lane);
            excess -= 1;
        }
    }
    victims.sort_by(|a, b| oldest(a, b));
    victims.into_iter().map(|lane| lane.id.clone()).collect()
}

/// 🆘️ The order in which idle lanes go when the host volume is short of free space: never a claimed, held or requested lane; the lanes that are not retained first, then the retained ones, each least recently used first. Pure; the TypeScript `planSpaceEvictionV1` is its twin.
/// @see ../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧟️lane-reaping/🔣️.json
pub fn plan_space_eviction(lanes: &[PoolLane], requested: &[String]) -> Vec<String> {
    let mut idle: Vec<&PoolLane> = lanes.iter().filter(|lane| !lane.claimed && !lane.held && !requested.contains(&lane.id)).collect();
    idle.sort_by(|a, b| a.retained.cmp(&b.retained).then_with(|| oldest(a, b)));
    idle.into_iter().map(|lane| lane.id.clone()).collect()
}

/// 🧹️ What a shedding removed: the lanes, the recorded bytes they held and the lines (both languages) that say so.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shed { pub lanes: Vec<String>, pub freed_bytes: u64, pub said: Vec<String> }

/// 🧟️ Reaps the orphaned lanes of a cache root (see [`plan_orphan_lanes`]) under their own claims, so a lane taken since the plan survives; runs before a lane is chosen and in the collection ladder.
pub fn reap_orphan_lanes(root: &Path, now: u64) -> Shed {
    let locks = root.join(layout("locks"));
    let probes: Vec<OrphanProbe> = lane_ids(root).into_iter().filter(|id| !reserved(id)).filter_map(|id| {
        let paths = lane_paths(root, &id)?;
        Some(OrphanProbe { recorded: read_lane(root, &id).is_some(), claimed: claim_held(&locks, &format!("lane-{id}")) || lane_live(&paths), last_used_ms: lane_used_ms(root, &id), id })
    }).collect();
    let grace = rule("orphanGraceMilliseconds");
    let mut shed = Shed::default();
    for id in plan_orphan_lanes(&probes, now, grace) {
        let bytes = lane_paths(root, &id).map_or(0, |paths| measure_directory(&paths.base).0);
        if remove_idle_lane(root, &id, now) { shed.lanes.push(id); shed.freed_bytes += bytes; }
    }
    if !shed.lanes.is_empty() {
        shed.said.push(say("orphanLanesReaped", &[("count", shed.lanes.len().to_string()), ("lanes", shed.lanes.join(", ")), ("minutes", (grace / 60000).to_string()), ("freedMib", mib(shed.freed_bytes))]));
    }
    shed
}

/// 🧮️ Removes the idle lanes beyond the lane cap of their workspace (see [`plan_workspace_cap`]), never a requested lane.
pub fn enforce_workspace_cap(root: &Path, now: u64, requested: &[String]) -> Shed {
    let lanes = bounded_pool(&read_pool(root, now));
    let sizes: HashMap<&str, u64> = lanes.iter().map(|lane| (lane.id.as_str(), lane.bytes.unwrap_or(0))).collect();
    let maximum = rule("maximumLanesPerWorkspace");
    let mut shed = Shed::default();
    for id in plan_workspace_cap(&lanes, maximum as usize, requested) {
        let bytes = sizes.get(id.as_str()).copied().unwrap_or(0);
        if !remove_idle_lane(root, &id, now) { continue; }
        let workspace = lanes.iter().find(|lane| lane.id == id).and_then(|lane| lane.workspace.clone()).unwrap_or_default();
        shed.said.push(say("laneWorkspaceCapped", &[("workspace", workspace), ("maximum", maximum.to_string()), ("count", "1".to_owned()), ("lanes", id.clone()), ("freedMib", mib(bytes))]));
        shed.lanes.push(id);
        shed.freed_bytes += bytes;
    }
    shed
}

/// 🆘️ Evicts idle lanes before the host volume is refused for lack of free space: least recently used first (see [`plan_space_eviction`]), one lane at a time under its own claim, measuring `free` after each and stopping as soon as `gate` bytes are free; a lane a live process holds is never removed. The caller refuses only when the gate is still not met.
pub fn evict_idle_for_space(root: &Path, now: u64, requested: &[String], gate: u64, free: &mut dyn FnMut() -> u64) -> Shed {
    let mut shed = Shed::default();
    if free() >= gate { return shed; }
    let lanes = read_pool(root, now);
    let sizes: HashMap<String, u64> = lanes.iter().map(|lane| (lane.id.clone(), lane.bytes.unwrap_or(0))).collect();
    for id in plan_space_eviction(&lanes, requested) {
        if !remove_idle_lane(root, &id, now) { continue; }
        shed.freed_bytes += sizes.get(&id).copied().unwrap_or(0);
        shed.lanes.push(id);
        if free() >= gate { break; }
    }
    if !shed.lanes.is_empty() {
        let gib = |bytes: u64| format!("{:.1}", bytes as f64 / (1u64 << 30) as f64);
        shed.said.push(say("lanesEvictedForSpace", &[("freeGib", gib(free())), ("gateGib", gib(gate)), ("count", shed.lanes.len().to_string()), ("lanes", shed.lanes.join(", "))]));
    }
    shed
}

/// 📦️ What a lane that is about to be placed is expected to hold: the high percentile (`pool.estimate.percentileBasisPoints`, at least `pool.estimate.floorBytes`, the sizing a lane image is born with; below `pool.estimate.smallSampleCount` samples the median rank `smallSampleRankBasisPoints`, because with few samples a high percentile is the maximum and one outlier would set it, the growth the running lanes still owe and the free floor carry that risk) of the recorded sizes of the lanes of its flavour and crate set, else of its flavour (`0` while none was measured). Never the maximum of all lanes, so one outlier does not refuse everyone. Pure.
/// @see ../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts
pub fn lane_expected_bytes(lanes: &[PoolLane], flavour: Option<&str>, crate_key: Option<&str>) -> u64 {
    let percentile = lane_percentile_bytes(lanes, flavour, crate_key);
    if percentile == 0 { 0 } else { percentile.max(policy()["pool"]["estimate"]["floorBytes"].as_u64().expect("estimate floor")) }
}

/// 📊️ The recorded size a lane of this flavour and crate set has by the percentile rule of [`lane_expected_bytes`] without its floor; 0 without samples.
pub fn lane_percentile_bytes(lanes: &[PoolLane], flavour: Option<&str>, crate_key: Option<&str>) -> u64 {
    let sizes = |same_set: bool| -> Vec<u64> {
        let mut sizes: Vec<u64> = lanes.iter().filter(|lane| lane.flavour.as_deref() == flavour && (!same_set || crate_key.is_some_and(|key| !key.is_empty() && lane.crate_key == key))).filter_map(|lane| lane.bytes).filter(|bytes| *bytes > 0).collect();
        sizes.sort_unstable();
        sizes
    };
    let own = sizes(true);
    let sorted = if own.is_empty() { sizes(false) } else { own };
    if sorted.is_empty() { return 0; }
    let estimate = &policy()["pool"]["estimate"];
    let basis = if (sorted.len() as u64) < estimate["smallSampleCount"].as_u64().expect("estimate small sample") { estimate["smallSampleRankBasisPoints"].as_u64().expect("estimate small rank") } else { estimate["percentileBasisPoints"].as_u64().expect("estimate percentile") };
    let rank = ((sorted.len() as u64 * basis).div_ceil(10000)).max(1) as usize - 1;
    sorted[rank]
}

/// 🌡️ What the pool knows about the build that is starting: the image capacity, the lane it asks for (never a victim), its flavour, the bytes a new lane is expected to take, whether a lane is placed (the pool then keeps one lane of room) and the volume (`total`, `available`) the image lives on.
#[derive(Debug, Clone, Default)]
pub struct Need<'a> { pub capacity_bytes: u64, pub requested: &'a [String], pub flavour: Option<&'a str>, pub wanted_bytes: u64, pub placing: bool, pub volume: Option<(u64, u64)>, pub floor_bytes: u64, pub host_free_bytes: Option<u64> }

/// 🚫️ Why even a fully trimmed pool cannot hold a new lane: what it needs, what running or requested lanes keep, the image capacity, the free bytes of the volume, the bytes of idle lanes that could go and the bytes the running lanes of the flavour are still expected to write (`growth_bytes`: the estimate less what each holds now), so a lane that is admitted never starves the lanes already running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortage { pub wanted_bytes: u64, pub kept_bytes: u64, pub capacity_bytes: u64, pub free_bytes: Option<u64>, pub reclaimable_bytes: u64, pub growth_bytes: u64, pub floor_bytes: u64, pub written_bytes: u64, pub running: usize }

/// 🧹️ What the pool does to make room: the lanes to remove, or why it cannot, or that the image cannot hold the largest flavour at all.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Room { pub victims: Vec<String>, pub shortage: Option<Shortage>, pub waiting: Option<Shortage>, pub cannot_hold: Option<(u64, u64)> }

/// 🚦️ What a new lane of the pool does: `Place` (it fits), `Wait` (it fits alone but not beside the running lanes, which release their bytes when they end) or `Refuse` (it can never fit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict { Place, Wait, Refuse }

/// 🚦️ The pure verdict over the bytes of a new lane: `reserve` is what the volume must keep beside it (the growth of running lanes and the free floor); twin of `lanePoolVerdictV1`.
/// @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts
pub fn room_verdict(wanted: u64, kept: u64, reclaimable: u64, capacity: u64, free: Option<u64>, reserve: u64) -> Verdict {
    if wanted == 0 { return Verdict::Place; }
    let demand = wanted.saturating_add(reserve);
    if wanted > capacity || free.is_some_and(|free| demand > free.saturating_add(kept).saturating_add(reclaimable)) { return Verdict::Refuse; }
    if kept.saturating_add(wanted) > capacity || free.is_some_and(|free| demand > free.saturating_add(reclaimable)) { return Verdict::Wait; }
    Verdict::Place
}

/// ⏳️ What a running lane is still expected to write: the final size it is expected to reach (`expected`, learned from finished lanes) less what it already holds, the larger of its last recorded size and what a live measure found (`written`); never below 0. Twin of `laneOwedBytesV1`.
/// @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts
pub fn owed_bytes(expected: u64, recorded: Option<u64>, written: Option<u64>) -> u64 { expected.saturating_sub(recorded.unwrap_or(0).max(written.unwrap_or(0))) }

/// 🧮️ Plans the room for a lane: refuses (removing nothing) when the lanes that cannot go (running or requested) plus the new lane exceed the image capacity or the free bytes of the volume plus the idle lanes that could go; says the image cannot hold the largest flavour below its high-water mark and removes nothing; otherwise the least valuable idle lanes (`plan_trim`, never a live, requested or retained one) until the pool, with the new lane, is inside its bounds, recent lanes of a declared flavour only under free-space pressure. Pure and deterministic; `lanes` are the bounded lanes of the pool.
pub fn plan_room(lanes: &[PoolLane], bounds: &PoolBounds, need: &Need<'_>) -> Room {
    let high = need.volume.map_or(u64::MAX, |(total, _)| (total as f64 * policy()["gc"]["highWaterShare"].as_f64().expect("high water")).floor() as u64);
    let largest = pool_need_bytes(lanes);
    let kept = |lane: &PoolLane| lane.claimed || need.requested.contains(&lane.id);
    let (kept_bytes, reclaimable_bytes) = lanes.iter().fold((0u64, 0u64), |(held, free), lane| if kept(lane) { (held + lane.bytes.unwrap_or(0), free) } else { (held, free + lane.bytes.unwrap_or(0)) });
    if need.wanted_bytes > 0 {
        let free_bytes = need.host_free_bytes.or(need.volume.map(|(_, free)| free));
        let running: Vec<&PoolLane> = lanes.iter().filter(|lane| kept(lane) && lane.flavour.as_deref() == need.flavour).collect();
        let growth_bytes: u64 = running.iter().map(|lane| owed_bytes(need.wanted_bytes, lane.bytes, lane.written_bytes)).sum();
        let written_bytes: u64 = running.iter().map(|lane| lane.written_bytes.unwrap_or(0)).sum();
        let short = Shortage { wanted_bytes: need.wanted_bytes, kept_bytes, capacity_bytes: need.capacity_bytes, free_bytes, reclaimable_bytes, growth_bytes, floor_bytes: need.floor_bytes, written_bytes, running: running.len() };
        match room_verdict(need.wanted_bytes, kept_bytes, reclaimable_bytes, need.capacity_bytes, free_bytes, growth_bytes.saturating_add(need.floor_bytes)) {
            Verdict::Refuse => return Room { shortage: Some(short), ..Room::default() },
            Verdict::Wait => return Room { waiting: Some(short), ..Room::default() },
            Verdict::Place => {}
        }
    }
    if largest > high { return Room { cannot_hold: Some((largest, high)), ..Room::default() }; }
    let pressure = need.volume.is_some_and(|(total, free)| total.saturating_sub(free) > high);
    let asked: Vec<String> = need.requested.iter().cloned().chain(lanes.iter().filter(|lane| need.flavour.is_some() && lane.flavour.as_deref() == need.flavour && lane.recent).map(|lane| lane.id.clone())).collect();
    let widened = PoolBounds { maximum_lanes: bounds.maximum_lanes.saturating_sub(usize::from(need.placing)), maximum_live_lanes: bounds.maximum_live_lanes, quota_bytes: bounds.quota_bytes.max(largest).saturating_sub(need.wanted_bytes) };
    Room { victims: plan_trim(lanes, &widened, &asked, pressure), ..Room::default() }
}

/// 🏊️ What the pool enforces its budget with: the cache root, its bounds, the image capacity, the flavour of the build and the phase ledger file that receives the decisions.
pub struct Settle<'a> { pub root: &'a Path, pub bounds: &'a PoolBounds, pub capacity_bytes: u64, pub flavour: Option<&'a str>, pub crate_key: Option<&'a str>, pub ledger: Option<&'a Path>, pub host: Option<HostDisk> }

/// 💽️ The free bytes of the host disk and the floor the shared disk recovery keeps free (its hard watermark): the room of the pool is the free bytes above that floor, whatever the image a lane lives in holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostDisk { pub free_bytes: u64, pub floor_bytes: u64 }

/// 💽️ The host disk of a disk-recovery publication (`volume.freeBytes`, `thresholds.hardBytes`), `None` when it is older than `pool.room.publicationStaleMilliseconds`, from the future by more than that, or lacks a number. Pure.
/// @see ../../../../🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json
pub fn host_disk_of(publication: &Value, now: u64) -> Option<HostDisk> {
    let at = publication["atMs"].as_u64()?;
    if now.abs_diff(at) > policy()["pool"]["room"]["publicationStaleMilliseconds"].as_u64().expect("room stale") { return None; }
    Some(HostDisk { free_bytes: publication["volume"]["freeBytes"].as_u64()?, floor_bytes: publication["thresholds"]["hardBytes"].as_u64()? })
}

/// 💽️ The host disk by the publication file of the disk warden in `warden` (`pool.room.publicationFile`), `None` while it is missing, stale or unreadable.
pub fn host_disk_in(warden: &Path, now: u64) -> Option<HostDisk> {
    let file = policy()["pool"]["room"]["publicationFile"].as_str().expect("room file");
    host_disk_of(&serde_json::from_slice(&std::fs::read(warden.join(file)).ok()?).ok()?, now)
}

static LIVE_SIZES: std::sync::Mutex<BTreeMap<String, (u64, u64)>> = std::sync::Mutex::new(BTreeMap::new());

/// 📏️ What a running lane holds right now, measured live without recording it (a recorded size would stop the release from measuring the end state), at most once per `pool.room.liveMeasureMilliseconds` per lane; the lane's incremental part does not count, like the recorded size.
pub fn live_lane_bytes(root: &Path, id: &str, now: u64) -> Option<u64> {
    let key = format!("{}|{id}", root.display());
    let keep = policy()["pool"]["room"]["liveMeasureMilliseconds"].as_u64().expect("room measure");
    if let Some((at, bytes)) = LIVE_SIZES.lock().ok()?.get(&key).copied() { if now.saturating_sub(at) < keep { return Some(bytes); } }
    let (total, incremental) = measure_directory(&lane_paths(root, id)?.base);
    let bytes = total.saturating_sub(incremental);
    let mut sizes = LIVE_SIZES.lock().ok()?;
    sizes.retain(|_, (at, _)| now.saturating_sub(*at) < keep.saturating_mul(4));
    sizes.insert(key, (now, bytes));
    Some(bytes)
}

/// ✅️ What one enforcement did: the lanes removed with the recorded bytes they held, the lanes left, the text the pool says (`None` when it did nothing to say) and the shortage that refuses a new lane.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Made { pub removed: usize, pub freed_bytes: u64, pub lanes: usize, pub said: Option<String>, pub refused: Option<Shortage>, pub waiting: Option<Shortage> }

fn mib(bytes: u64) -> String { (bytes / (1 << 20)).to_string() }

/// 📒️ Records a pool decision in the phase ledger of the store: phase `store`, point `end` for room made, `error` for a refusal.
fn record_decision(ledger: Option<&Path>, point: &str, began: Instant) {
    let Some(file) = ledger else { return };
    if let Ok(row) = semio_framework_repo_cargo_ledger::ledger_row(std::process::id(), "cargo:lane-pool", "store", point, now_ms(), began.elapsed().as_millis() as u64, None) {
        semio_framework_repo_cargo_ledger::append(file, &row, semio_framework_repo_cargo_ledger::maximum_log_bytes());
    }
}

/// 🧱️ Enforces the byte and count budget of the pool for a lane that is about to be placed (`placing`: it must fit beside the pool) or has just run: removes the least valuable idle lanes (`plan_room`) under their own claims and records a decision in the phase ledger; a new lane the pool cannot hold even fully trimmed is refused with a bilingual message and nothing is removed.
pub fn make_room(settle: &Settle<'_>, now: u64, requested: &[String], placing: bool) -> Made {
    let began = Instant::now();
    let lanes = bounded_pool(&read_pool(settle.root, now));
    let floor = policy()["pool"]["estimate"]["floorBytes"].as_u64().expect("estimate floor");
    let wanted_bytes = if placing { let recorded = lane_percentile_bytes(&lanes, settle.flavour, settle.crate_key); if recorded == 0 { 0 } else { recorded.max(floor.min(settle.capacity_bytes / (settle.bounds.maximum_lanes.max(1) as u64))) } } else { 0 };
    let lanes: Vec<PoolLane> = if wanted_bytes > 0 { lanes.into_iter().map(|lane| if lane.claimed && lane.flavour.as_deref() == settle.flavour { PoolLane { written_bytes: live_lane_bytes(settle.root, &lane.id, now), ..lane } } else { lane }).collect() } else { lanes };
    let need = Need { capacity_bytes: settle.capacity_bytes, requested, flavour: settle.flavour, wanted_bytes, placing, volume: volume_bytes(settle.root), floor_bytes: settle.host.map_or_else(|| policy()["pool"]["estimate"]["freeFloorBytes"].as_u64().expect("estimate free floor"), |host| host.floor_bytes), host_free_bytes: settle.host.map(|host| host.free_bytes) };
    let room = plan_room(&lanes, settle.bounds, &need);
    let mut made = Made { lanes: lanes.len(), ..Made::default() };
    if let Some(shortage) = room.shortage {
        made.said = Some(say("poolRefused", &[("wantedMib", mib(shortage.wanted_bytes)), ("keptMib", mib(shortage.kept_bytes)), ("capacityMib", mib(shortage.capacity_bytes)), ("freeMib", shortage.free_bytes.map_or("?".to_owned(), mib)), ("reclaimableMib", mib(shortage.reclaimable_bytes)), ("growthMib", mib(shortage.growth_bytes)), ("floorMib", mib(shortage.floor_bytes)), ("writtenMib", mib(shortage.written_bytes)), ("runningCount", shortage.running.to_string()), ("roomMib", shortage.free_bytes.map_or("?".to_owned(), |free| mib(free.saturating_sub(shortage.floor_bytes))))]));
        made.refused = Some(shortage);
        record_decision(settle.ledger, "error", began);
        return made;
    }
    if let Some(shortage) = room.waiting {
        made.said = Some(say("poolWaiting", &[("wantedMib", mib(shortage.wanted_bytes)), ("keptMib", mib(shortage.kept_bytes)), ("capacityMib", mib(shortage.capacity_bytes)), ("freeMib", shortage.free_bytes.map_or("?".to_owned(), mib)), ("reclaimableMib", mib(shortage.reclaimable_bytes)), ("growthMib", mib(shortage.growth_bytes)), ("floorMib", mib(shortage.floor_bytes)), ("writtenMib", mib(shortage.written_bytes)), ("runningCount", shortage.running.to_string()), ("roomMib", shortage.free_bytes.map_or("?".to_owned(), |free| mib(free.saturating_sub(shortage.floor_bytes))))]));
        made.waiting = Some(shortage);
        return made;
    }
    if let Some((largest, high)) = room.cannot_hold {
        made.said = Some(say("poolCannotHold", &[("flavour", settle.flavour.unwrap_or("").to_owned()), ("needMib", mib(largest)), ("imageMib", mib(high))]));
        record_decision(settle.ledger, "end", began);
        return made;
    }
    let sizes: HashMap<&str, u64> = lanes.iter().map(|lane| (lane.id.as_str(), lane.bytes.unwrap_or(0))).collect();
    for id in &room.victims {
        if remove_idle_lane(settle.root, id, now) { made.removed += 1; made.freed_bytes += sizes.get(id.as_str()).copied().unwrap_or(0); }
    }
    if made.removed > 0 {
        made.lanes -= made.removed;
        made.said = Some(say("poolTrimmed", &[("removed", made.removed.to_string()), ("freedMib", mib(made.freed_bytes)), ("count", made.lanes.to_string()), ("quotaMib", mib(settle.bounds.quota_bytes))]));
        record_decision(settle.ledger, "end", began);
    }
    made
}

/// 🔐️ A lane taken for one Cargo process: its claim and live marker are held until [`PooledLane::release`], which records the size of the lane and enforces the budget of the pool again.
pub struct PooledLane { pub paths: LanePaths, pub choice: String, entered: Entered, claim: Option<Claim>, root: PathBuf, bounds: PoolBounds, capacity_bytes: u64, flavour: Option<String>, crate_key: String, ledger: Option<PathBuf>, since_ms: u64 }

fn size_measured_at(root: &Path, id: &str) -> Option<u64> {
    let row: Value = serde_json::from_slice(&std::fs::read(lane_paths(root, id)?.size).ok()?).ok()?;
    row["atMs"].as_u64()
}

impl PooledLane {
    /// 🔓️ Gives the lane back to the pool: measures it unless it was measured while held, then removes the idle lanes the grown pool must shed, never this one.
    pub fn release(mut self) {
        let id = self.paths.id.clone();
        if size_measured_at(&self.root, &id).is_none_or(|at| at < self.since_ms) { record_lane_size(&self.root, &id); }
        self.entered.release();
        if let Some(claim) = self.claim.take() { claim.release(); }
        let settle = Settle { root: &self.root, bounds: &self.bounds, capacity_bytes: self.capacity_bytes, flavour: self.flavour.as_deref(), crate_key: Some(self.crate_key.as_str()), ledger: self.ledger.as_deref(), host: None };
        make_room(&settle, now_ms(), &[id], false);
    }
}

/// 📣️ Facts a wait or a choice reports.
pub enum Report<'a> { Chose { lane: &'a str, choice: &'a str, live: usize, maximum: usize }, Waiting { holders: &'a str }, Pool { text: &'a str } }

/// 🧾️ What an acquisition needs: the quota of the idle lanes, the capacity of the image, the phase ledger and the host disk observation read before each new placement.
pub struct Acquire<'a> {
    pub share: bool,
    pub workspace: Option<&'a Path>,
    pub crates: &'a [String],
    pub quota_bytes: u64,
    pub capacity_bytes: u64,
    pub ledger: Option<PathBuf>,
    pub owner: Option<Owner>,
    pub flavour: Option<String>,
    pub fresh: bool,
    pub host: &'a dyn Fn() -> Option<HostDisk>,
}

/// 🔐️ Takes a lane for one Cargo process: exactly one process holds a lane (its claim, a file created exclusively), so no two Cargo processes share a build directory and Cargo's unit locks never form a cycle between processes. The lane of the same crate set is preferred, so its incremental state stays warm; a lane held by a live process for the same owner and crate set is waited for as long as it lives. Before a new lane is placed the pool makes room (`make_room`): it removes its least valuable idle lanes, and it refuses with a bilingual message (an `Err`) when even a fully trimmed pool cannot hold the lane; afterwards the idle lanes are trimmed to the bounds. At the live maximum the acquisition waits by polling and holds nothing; it returns `None` when `cancelled` says stop.
pub fn acquire_pooled_lane(root: &Path, request: &Acquire<'_>, cancelled: &dyn Fn() -> bool, report: &mut dyn FnMut(Report<'_>)) -> std::io::Result<Option<PooledLane>> {
    acquire_pooled_lane_prepared(root, request, &mut |_| Ok(()), cancelled, report)
}

/// 🚫️ Why the nearest existing directory of `path` cannot be written (a probe file created exclusively and removed), `None` when it can: a pool that cannot be written is reported to the caller instead of waited for, because no claim will ever succeed in it.
pub fn unwritable(path: &Path) -> Option<String> {
    let mut directory = path;
    while !directory.is_dir() { directory = directory.parent()?; }
    let probe = directory.join(format!(".write-probe-{}-{}", std::process::id(), now_ms()));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => { let _ = std::fs::remove_file(&probe); None }
        Err(error) => Some(format!("{}: {error}", directory.display())),
    }
}

/// 🌱️ Takes a lane like `acquire_pooled_lane` and calls `prepare` with the id of the claimed lane before the lane is entered, the moment the image of the lane may be born, mounted again or grown (nothing of the lane is open yet, no marker beats inside its image); an error of `prepare` (`StorageFull` while the host has no room for the image) releases the claim and is returned, so the caller waits for room instead of entering the home image. The twin of `ensureLaneImageV1` in the acquisition of the pool.
/// @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts
pub fn acquire_pooled_lane_prepared(root: &Path, request: &Acquire<'_>, prepare: &mut dyn FnMut(&str) -> std::io::Result<()>, cancelled: &dyn Fn() -> bool, report: &mut dyn FnMut(Report<'_>)) -> std::io::Result<Option<PooledLane>> {
    let locks = root.join(layout("locks"));
    let bounds = pool_bounds(request.quota_bytes);
    let key = crate_key(request.crates);
    let place = request.workspace.map(workspace_key);
    std::fs::create_dir_all(root.join(layout("lanes")))?;
    let mut poll = protocol("waitMilliseconds").as_u64().expect("wait");
    let maximum_poll = protocol("waitMaximumMilliseconds").as_u64().expect("maximum wait");
    let backoff = protocol("waitBackoffBasisPoints").as_u64().expect("backoff");
    let (mut noticed, mut reported, mut pool_said) = (0u64, false, false);
    let unavailable = BTreeSet::new();
    let settle = |host| Settle { root, bounds: &bounds, capacity_bytes: request.capacity_bytes, flavour: request.flavour.as_deref(), crate_key: Some(key.as_str()), ledger: request.ledger.as_deref(), host };
    loop {
        if cancelled() { return Ok(None); }
        let Some(catalog) = try_claim(&locks, policy()["pool"]["catalogClaim"].as_str().expect("catalog claim"), None) else {
            if let Some(reason) = unwritable(&locks) { return Err(std::io::Error::other(reason)); }
            std::thread::sleep(Duration::from_millis(poll));
            continue;
        };
        let now = now_ms();
        for text in reap_orphan_lanes(root, now).said { report(Report::Pool { text: &text }); }
        let pool = read_pool(root, now);
        let mut lanes = bounded_pool(&pool);
        lanes.extend(pool.iter().filter(|lane| lane.held).cloned());
        let asked = Request { workspace: place.clone(), crate_key: key.clone(), owner: request.owner.as_ref().map(Owner::key), flavour: request.flavour.clone(), share: request.share };
        let choice = if request.fresh { Choice::New } else { plan_acquire(&lanes, &asked, &bounds, &unavailable) };
        let acquired = match &choice {
            Choice::Busy(twin) => {
                let ids: Vec<String> = twin.iter().cloned().chain(if twin.is_none() { lanes.iter().map(|lane| lane.id.clone()).collect() } else { Vec::new() }).collect();
                if !reported || (twin.is_some() && now.saturating_sub(noticed) >= rule("twinNoticeMilliseconds")) {
                    reported = true;
                    noticed = now;
                    report(Report::Waiting { holders: &lane_holders(root, &ids) });
                }
                None
            }
            other => {
                if matches!(other, Choice::New) {
                    let made = make_room(&settle((request.host)()), now, &[], true);
                    if made.waiting.is_none() || !pool_said {
                        if let Some(text) = made.said.as_deref() { report(Report::Pool { text }); }
                    }
                    if made.refused.is_some() { catalog.release(); return Err(std::io::Error::new(std::io::ErrorKind::StorageFull, made.said.unwrap_or_default())); }
                    if made.waiting.is_some() {
                        pool_said = true;
                        drop(catalog);
                        std::thread::sleep(Duration::from_millis(poll));
                        poll = maximum_poll.min((poll * backoff).div_ceil(10000));
                        continue;
                    }
                }
                let id = match other { Choice::Warm(id) | Choice::Kin(id) | Choice::Lru(id) => id.clone(), _ => format!("{}{}", protocol("newPrefix").as_str().expect("prefix"), &nonce()[..5]) };
                match try_claim(&locks, &format!("lane-{id}"), None) {
                    None => None,
                    Some(claim) => match prepare(&id).and_then(|()| enter_lane(root, &id, request.owner.as_ref(), Some(request.crates), request.flavour.as_deref(), request.workspace)) {
                        Err(error) => { claim.release(); catalog.release(); return Err(error); }
                        Ok(entered) => Some((id, claim, entered, other.kind())),
                    },
                }
            }
        };
        drop(catalog);
        if let Some((id, claim, entered, kind)) = acquired {
            let counted = lanes.iter().filter(|lane| !lane.held).count();
            report(Report::Chose { lane: &id, choice: kind, live: counted + usize::from(kind == "new"), maximum: bounds.maximum_live_lanes });
            let made = make_room(&settle(None), now_ms(), &[id.clone()], false);
            if let Some(text) = made.said.as_deref() { report(Report::Pool { text }); }
            for text in enforce_workspace_cap(root, now_ms(), &[id.clone()]).said { report(Report::Pool { text: &text }); }
            return Ok(Some(PooledLane { paths: entered.paths.clone(), choice: kind.to_owned(), entered, claim: Some(claim), root: root.to_owned(), bounds, capacity_bytes: request.capacity_bytes, flavour: request.flavour.clone(), crate_key: key.clone(), ledger: request.ledger.clone(), since_ms: now }));
        }
        std::thread::sleep(Duration::from_millis(poll));
        poll = maximum_poll.min((poll * backoff).div_ceil(10000));
    }
}

/// 🌱️ The one environment entry that makes Cargo follow the incremental mode of the policy for a subcommand (`run` is an interactive loop that keeps sessions, every other subcommand and none verifies and keeps none), whatever the caller's environment or the profile says: a lane that verifies must never grow the incremental sessions of the crates it tests. The twin of `laneIncrementalEnvironmentV1`.
/// @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🌱️incremental-mode/🟦️.ts
pub fn incremental_environment(subcommand: Option<&str>) -> (&'static str, &'static str) {
    let rules = &policy()["incremental"];
    let purpose = subcommand.and_then(|name| rules["subcommands"][name].as_str()).unwrap_or_else(|| rules["defaultPurpose"].as_str().expect("default purpose"));
    let mode = rules["purposes"][purpose].as_str().or_else(|| rules["default"].as_str()).expect("incremental mode");
    (rules["variable"].as_str().expect("incremental variable"), rules["values"][mode].as_str().expect("incremental value"))
}

/// 🚿️ Removes a lane the owner built for one run only (a fresh lane).
pub fn remove_lane(root: &Path, id: &str) -> bool {
    remove_idle_lane(root, id, now_ms())
}

/// 💽️ The total and available bytes of the volume that holds `path`, by the platform's own call through plain FFI; `None` when it cannot say.
pub fn volume_bytes(path: &Path) -> Option<(u64, u64)> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        unsafe extern "system" { fn GetDiskFreeSpaceExW(directory: *const u16, available: *mut u64, total: *mut u64, free: *mut u64) -> i32; }
        let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let (mut available, mut total, mut free) = (0u64, 0u64, 0u64);
        return (unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut available, &mut total, &mut free) } != 0).then_some((total, available));
    }
    #[cfg(target_os = "macos")]
    {
        #[repr(C)]
        struct Statfs { bsize: u32, iosize: i32, blocks: u64, bfree: u64, bavail: u64, files: u64, ffree: u64, fsid: [i32; 2], owner: u32, kind: u32, flags: u32, subtype: u32, name: [u8; 16], on: [u8; 1024], from: [u8; 1024], extension: u32, reserved: [u32; 7] }
        unsafe extern "C" {
            #[cfg_attr(target_arch = "x86_64", link_name = "statfs$INODE64")]
            fn statfs(path: *const std::ffi::c_char, buffer: *mut Statfs) -> i32;
        }
        let text = std::ffi::CString::new(path.to_str()?).ok()?;
        let mut buffer = std::mem::MaybeUninit::<Statfs>::zeroed();
        if unsafe { statfs(text.as_ptr(), buffer.as_mut_ptr()) } != 0 { return None; }
        let row = unsafe { buffer.assume_init() };
        return Some((row.blocks * u64::from(row.bsize), row.bavail * u64::from(row.bsize)));
    }
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    {
        #[repr(C)]
        struct Statvfs { bsize: u64, frsize: u64, blocks: u64, bfree: u64, bavail: u64, files: u64, ffree: u64, favail: u64, fsid: u64, flag: u64, namemax: u64, spare: [u64; 16] }
        unsafe extern "C" { fn statvfs(path: *const std::ffi::c_char, buffer: *mut Statvfs) -> i32; }
        use std::os::unix::ffi::OsStrExt;
        let text = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
        let mut buffer = std::mem::MaybeUninit::<Statvfs>::zeroed();
        if unsafe { statvfs(text.as_ptr(), buffer.as_mut_ptr()) } != 0 { return None; }
        let row = unsafe { buffer.assume_init() };
        return Some((row.blocks * row.frsize, row.bavail * row.frsize));
    }
    #[allow(unreachable_code)]
    { let _ = path; None }
}

/// 📏️ The bytes of every file below `directory` and, apart, of the directories named `incremental` below it.
pub fn measure_directory(directory: &Path) -> (u64, u64) {
    let (mut total, mut incremental) = (0u64, 0u64);
    let mut stack = vec![(directory.to_owned(), false)];
    while let Some((path, inside)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                let marked = inside || entry.file_name() == "incremental";
                stack.push((entry.path(), marked));
            } else if kind.is_file() {
                let length = entry.metadata().map_or(0, |meta| meta.len());
                total += length;
                if inside { incremental += length; }
            }
        }
    }
    (total, incremental)
}

/// 📏️ Measures a lane and records the size where the pool reads it (`lane.size`), returns the recorded bytes without the incremental part.
pub fn record_lane_size(root: &Path, id: &str) -> Option<u64> {
    let paths = lane_paths(root, id)?;
    let (bytes, incremental) = measure_directory(&paths.base);
    write_atomic(&paths.size, &serde_json::json!({"bytes": bytes, "incrementalBytes": incremental, "measuredMs": now_ms()}).to_string()).ok()?;
    Some(bytes.saturating_sub(incremental))
}

/// 🔑️ The logical path of a lane below the home mount of its partition (`u/l/<id>`), the key of its image shard. The twin of `laneImagePathV1`.
pub fn lane_image_path(id: &str) -> String { format!("u/{}/{id}", layout("lanes")) }

/// 📏️ The most bytes a lane of the crate set of lane `id` is known to have needed: the larger of the recorded peak of its affinity and the size last measured for the lane; `None` without evidence.
pub fn lane_need_bytes(root: &Path, id: &str) -> Option<u64> {
    let own = read_lane(root, id).and_then(|record| affinity(record.workspace.as_deref(), record.crate_key.as_deref()));
    let peaks: serde_json::Map<String, Value> = std::fs::read(root.join(layout("peaks"))).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default();
    let peak = own.and_then(|key| peaks.get(&key).and_then(Value::as_u64));
    let size = std::fs::read(lane_paths(root, id)?.size).ok().and_then(|text| serde_json::from_slice::<Value>(&text).ok()).and_then(|row| row["bytes"].as_u64());
    peak.into_iter().chain(size).max()
}

/// 📈️ Raises the recorded peak of the crate set of a lane to `bytes` (`lane.peaks`, never lowers it), the evidence a lane born after this one is sized from; best effort, a lane without a crate set or a write that fails records nothing. The twin of `recordLanePeakV1`.
/// @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts
pub fn record_lane_peak(root: &Path, id: &str, bytes: u64) {
    let Some(record) = read_lane(root, id) else { return };
    let Some(key) = affinity(record.workspace.as_deref(), record.crate_key.as_deref()) else { return };
    let path = root.join(layout("peaks"));
    let mut peaks: serde_json::Map<String, Value> = std::fs::read(&path).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default();
    if peaks.get(&key).and_then(Value::as_u64).is_some_and(|known| known >= bytes) { return; }
    peaks.insert(key, Value::from(bytes));
    let _ = write_atomic(&path, &Value::Object(peaks).to_string());
}

/// 🪪️ Who runs this command: the agent session address and agent id of the environment, `None` outside a session.
pub fn owner_from_environment() -> Option<Owner> {
    let session = std::env::var("SEMIO_AGENT_SESSION").ok().filter(|text| !text.is_empty())?;
    let agent = std::env::var("SEMIO_AGENT").ok().filter(|text| !text.is_empty()).unwrap_or_else(|| "agent".to_owned());
    Some(Owner { session, agent })
}

/// 🏷️ The flavour of a build mode: its name when the pool grammar admits it.
pub fn flavour_of_mode(mode: &str) -> Option<String> {
    let pattern_ok = !mode.is_empty() && mode.len() <= 16 && mode.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    pattern_ok.then(|| mode.to_owned())
}

/// 💰️ The compiler store's lane capacity: the override of the environment, else the host share of the volume that holds `path`, else the schema default.
pub fn capacity_of(path: &Path) -> u64 { capacity_from(&|name| std::env::var(name).ok(), path) }

/// 💰️ [`capacity_of`] with the environment read through `environment`.
pub fn capacity_from(environment: &dyn Fn(&str) -> Option<String>, path: &Path) -> u64 {
    let host_share = protocol("hostShare").as_f64().expect("host share");
    let lanes = protocol("capacityEnvironment").as_str().expect("capacity variable");
    if let Some(bytes) = environment(lanes).and_then(|text| text.parse().ok()) { return bytes; }
    volume_bytes(path).map_or_else(|| protocol("capacityBytes").as_u64().expect("capacity"), |(total, _)| (total as f64 * host_share) as u64)
}

/// 🗣️ A message of a schema `Messages` table in English and German, `{name}` placeholders filled; an unknown placeholder becomes empty as in the TypeScript lanes.
pub fn bilingual(messages: &Value, name: &str, values: &[(&str, String)]) -> (String, String) {
    let say = |language: &str| {
        let Some(template) = messages[name][language].as_str() else {
            semio_framework_runtime_language::report("unknown-key", name);
            return semio_framework_runtime_language::fallback(name, &values.iter().map(|(key, value)| (*key, value.as_str())).collect::<Vec<_>>());
        };
        let mut text = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            text.push_str(&rest[..open]);
            let tail = &rest[open + 1..];
            match tail.find('}').filter(|end| *end > 0 && tail[..*end].bytes().all(|byte| byte.is_ascii_alphabetic())) {
                Some(end) => { text.push_str(values.iter().find(|(key, _)| *key == &tail[..end]).map_or("", |(_, value)| value.as_str())); rest = &tail[end + 1..]; }
                None => { text.push('{'); rest = tail; }
            }
        }
        text.push_str(rest);
        text
    };
    (say("en"), say("de"))
}

/// 🗣️ The English and German text of a message joined as every repository diagnostic is: `English / Deutsch`.
pub fn joined((english, german): &(String, String)) -> String { format!("{english} / {german}") }

/// 🧭️ A path with `.` and `..` resolved lexically and duplicate separators dropped, as `path.normalize` of Node does: no link is followed and the file need not exist.
pub fn normalize(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    let mut depth = 0usize;
    for part in path.components() {
        match part {
            Component::Prefix(_) | Component::RootDir => out.push(part.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if depth > 0 { out.pop(); depth -= 1; } else if !path.has_root() { out.push(".."); }
            }
            Component::Normal(name) => { out.push(name); depth += 1; }
        }
    }
    if out.as_os_str().is_empty() { PathBuf::from(".") } else { out }
}

/// 🧭️ An absolute path with `.` and `..` resolved lexically, as `path.resolve` of Node does.
pub fn resolve(path: &Path) -> PathBuf {
    normalize(&if path.is_absolute() { path.to_owned() } else { std::env::current_dir().unwrap_or_default().join(path) })
}

/// 🔤️ Orders two strings by UTF-16 code unit, the order of `Array.prototype.sort`, so a sorted list equals the TypeScript list even beside astral characters.
pub fn utf16_cmp(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

/// 🔒️ The `/`-separated text of a path for a digest or a record, equal on every platform.
pub fn posix(path: &Path) -> String { path.to_string_lossy().replace('\\', "/") }

/// 📤️ The retention of a lane's provenance receipts: before a lane is released (and so becomes evictable) its receipts are published, by content, into the shared ledger of the store; a name that exists there with other bytes is reported and stays in the lane. The laws and vectors are those of the unit cache (`../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention`).
/// @see ../🧬️schema/retention.json
pub mod retention {
    use super::{bilingual, joined, lane_paths, resolve, utf16_cmp};
    use serde::{Deserialize, Serialize};
    use serde_json::Value;
    use std::io::{Read, Write};
    use std::path::{Path, PathBuf};
    use std::sync::LazyLock;

    static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/retention.json")).expect("retention schema"));

    pub(super) fn rules() -> &'static Value { &SCHEMA["definitions"]["Retention"]["const"] }
    pub(super) fn layout(name: &str) -> &'static str { SCHEMA["definitions"]["Layout"]["const"][name].as_str().expect("layout name") }
    #[cfg(test)]
    pub(super) fn message(name: &str) -> &'static Value { &SCHEMA["definitions"]["Messages"]["const"][name] }
    pub(super) fn limit(name: &str) -> u64 { rules()[name].as_u64().expect("retention limit") }
    pub(super) fn removal_binding() -> &'static str { SCHEMA["definitions"]["RemovalGuard"]["const"]["binding"].as_str().expect("removal binding") }
    fn say(name: &str, values: &[(&str, String)]) -> String { joined(&bilingual(&SCHEMA["definitions"]["Messages"]["const"], name, values)) }
    fn failure(name: &str, values: &[(&str, String)]) -> std::io::Error { std::io::Error::other(say(name, values)) }

    /// 🧾️ One retained file as the plan sees it: its name, the SHA-256 of its bytes and their count.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    pub struct Retained { pub name: String, pub sha256: String, pub bytes: u64 }

    /// 🎬️ What retention does with one lane file: `publish` it to the shared ledger, drop it as the same bytes are there (`same`), keep it and report it as the name exists there with other bytes (`conflict`), or leave it because it is too large (`refuse`).
    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    pub struct Planned { pub action: &'static str, pub name: String, pub bytes: u64 }

    /// 🏷️ Whether a file name is the name of a provenance receipt.
    pub fn ledger_name(name: &str) -> bool {
        let parts = &rules()["ledgerParts"];
        let (prefix, suffix, characters) = (parts["prefix"].as_str().expect("prefix"), parts["suffix"].as_str().expect("suffix"), parts["characters"].as_str().expect("characters"));
        let Some(middle) = name.strip_prefix(prefix).and_then(|rest| rest.strip_suffix(suffix)) else { return false };
        let count = middle.chars().count();
        (parts["minimum"].as_u64().expect("minimum") as usize..=parts["maximum"].as_u64().expect("maximum") as usize).contains(&count) && middle.chars().all(|character| characters.contains(character))
    }

    /// 🧭️ Plans the retention of a lane's provenance ledger. Pure and deterministic: lane files named like a receipt, in name order, at most the maximum number of them; a name the shared ledger lacks is published, one it holds with the same digest is dropped, one it holds with another digest is a conflict that is never overwritten, one over the file bound is refused. Applying the result and planning again publishes nothing.
    pub fn plan(lane: &[Retained], shared: &[Retained]) -> Vec<Planned> {
        let known: std::collections::HashMap<&str, &Retained> = shared.iter().map(|entry| (entry.name.as_str(), entry)).collect();
        let mut named: Vec<&Retained> = lane.iter().filter(|entry| ledger_name(&entry.name)).collect();
        named.sort_by(|left, right| utf16_cmp(&left.name, &right.name));
        named.into_iter().take(limit("maximumFiles") as usize).map(|entry| {
            let action = if entry.bytes > limit("maximumFileBytes") { "refuse" } else { match known.get(entry.name.as_str()) { None => "publish", Some(old) if old.sha256 == entry.sha256 => "same", Some(_) => "conflict" } };
            Planned { action, name: entry.name.clone(), bytes: entry.bytes }
        }).collect()
    }

    /// 🛤️ Whether a build directory is the build directory of a lane of the pool under `cache_root`: `<cache_root>/<lanes>/<id>/<build>` with a valid lane identifier.
    pub fn lane_build_directory_owned(cache_root: &Path, build_directory: &Path) -> bool {
        let (root, build) = (resolve(cache_root), resolve(build_directory));
        let Ok(rest) = build.strip_prefix(root.join(super::layout("lanes"))) else { return false };
        let mut parts = rest.components();
        let (Some(id), None) = (parts.next(), parts.next()) else { return false };
        lane_paths(&root, &id.as_os_str().to_string_lossy()).is_some_and(|paths| resolve(&paths.build) == build)
    }

    /// 🪪️ Whether a recorded compiler origin belongs to the compiler store whose lanes live under `cache_root`: the shared build and target directories themselves, or the build root of one of the store's lanes with a target directory in that lane's target namespace. A lookalike directory, a path with `..` or a lane of another cache root is never owned.
    pub fn compiler_origin_owned(cache_root: &Path, shared_build: &Path, shared_target: &Path, origin_build: &Path, origin_target: &Path) -> bool {
        let (build, target) = (resolve(origin_build), resolve(origin_target));
        if build == resolve(shared_build) && target == resolve(shared_target) { return true; }
        if !lane_build_directory_owned(cache_root, &build) { return false; }
        let id = build.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let Some(paths) = lane_paths(&resolve(cache_root), &id) else { return false };
        let expected = resolve(&paths.target);
        target == expected || target.strip_prefix(&expected).is_ok_and(|rest| !rest.as_os_str().is_empty())
    }

    /// 🪪️ What names a file on disk: device, inode, size and link count.
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct Identity { dev: u64, ino: u64, size: u64, links: u64 }

    #[cfg(unix)]
    fn identity(meta: &std::fs::Metadata) -> Identity {
        use std::os::unix::fs::MetadataExt;
        Identity { dev: meta.dev(), ino: meta.ino(), size: meta.size(), links: meta.nlink() }
    }

    #[cfg(not(unix))]
    fn identity(meta: &std::fs::Metadata) -> Identity {
        Identity { dev: 0, ino: 0, size: meta.len(), links: 1 }
    }

    /// 👁️ The identity of the physical entry `path` names right now, never following a link.
    pub fn observe(path: &Path) -> std::io::Result<Identity> { Ok(identity(&std::fs::symlink_metadata(path)?)) }

    /// 🔬️ Names what differs between a lane receipt as planned and as found just before its retirement: the file it is, its size, its link count and its bytes. Timestamps are no identity: a touch, an attribute change or a rewrite with the same bytes leaves the published receipt exactly the file that is retired.
    pub fn changes(before: &Identity, now: &Identity, found: &str, planned: &str) -> Vec<&'static str> {
        let mut changed = Vec::new();
        for (name, differs) in [("dev", before.dev != now.dev), ("ino", before.ino != now.ino), ("size", before.size != now.size), ("nlink", before.links != now.links), ("sha256", found != planned)] { if differs { changed.push(name); } }
        changed
    }

    fn digest(path: &Path) -> std::io::Result<(String, u64)> {
        let before = std::fs::symlink_metadata(path)?;
        if !before.is_file() || identity(&before).links != 1 { return Err(failure("physicalReceipt", &[])); }
        let mut file = std::fs::File::open(path)?;
        let opened = identity(&file.metadata()?);
        if (opened.dev, opened.ino, opened.size, opened.links) != (identity(&before).dev, identity(&before).ino, identity(&before).size, 1) { return Err(failure("changedReceipt", &[])); }
        let (mut hash, mut chunk, mut bytes) = (semio_framework_hash::Sha256::new(), vec![0u8; limit("chunkBytes") as usize], 0u64);
        loop {
            let read = file.read(&mut chunk)?;
            if read == 0 { break; }
            hash.update(&chunk[..read]);
            bytes += read as u64;
        }
        let (after, named) = (identity(&file.metadata()?), std::fs::symlink_metadata(path)?);
        let named_identity = identity(&named);
        if after != opened || named_identity.dev != opened.dev || named_identity.ino != opened.ino || named.file_type().is_symlink() || named_identity.links != 1 || bytes != opened.size { return Err(failure("changedReceipt", &[])); }
        Ok((semio_framework_hash::hex_lower(&hash.finalize()), bytes))
    }

    fn regular_names(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(directory).map(|entries| entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file())).map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| ledger_name(name)).collect()).unwrap_or_default();
        names.sort_by(|left, right| utf16_cmp(left, right));
        names
    }

    fn entries(directory: &Path, names: &[String]) -> std::io::Result<Vec<Retained>> {
        let mut rows = Vec::new();
        for name in names {
            let Ok(facts) = std::fs::symlink_metadata(directory.join(name)) else { continue };
            if !facts.is_file() { continue; }
            rows.push(if facts.len() > limit("maximumFileBytes") { Retained { name: name.clone(), sha256: String::new(), bytes: facts.len() } } else { let (sha256, bytes) = digest(&directory.join(name))?; Retained { name: name.clone(), sha256, bytes } });
        }
        Ok(rows)
    }

    fn taken(destination: &Path, sha256: &str) -> &'static str { if digest(destination).is_ok_and(|(found, _)| found == sha256) { "same" } else { "conflict" } }

    /// 🪢️ The publication on a file system without hard links: the destination name is created exclusively from the verified temporary, so a name taken by a peer at any moment is never replaced, and the copy is read back; a copy that does not read back as the receipt is removed again.
    pub fn publish_without_link(temporary: &Path, destination: &Path, sha256: &str) -> std::io::Result<&'static str> {
        let copied = std::fs::OpenOptions::new().write(true).create_new(true).open(destination).and_then(|mut target| std::io::copy(&mut std::fs::File::open(temporary)?, &mut target).map(|_| ()));
        match copied {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(taken(destination, sha256)),
            Err(error) => { let _ = std::fs::remove_file(destination); return Err(error); }
            Ok(()) => {}
        }
        if digest(destination).is_ok_and(|(found, _)| found == sha256) { return Ok("published"); }
        let _ = std::fs::remove_file(destination);
        Err(failure("provenanceChanged", &[("file", destination.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default())]))
    }

    fn publish(source: &Path, destination: &Path, sha256: &str) -> std::io::Result<&'static str> {
        let name = destination.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let temporary = destination.with_file_name(format!(".{name}.{}.tmp", &super::nonce()[..8]));
        let outcome = (|| {
            std::io::copy(&mut std::fs::File::open(source)?, &mut std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary)?)?;
            if digest(&temporary)?.0 != sha256 { return Err(failure("provenanceChanged", &[("file", name.clone())])); }
            std::fs::OpenOptions::new().write(true).open(&temporary)?.sync_all()?;
            match std::fs::hard_link(&temporary, destination) {
                Ok(()) => Ok("published"),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(taken(destination, sha256)),
                Err(error) if rules()["exclusiveRetries"].as_array().expect("retries").iter().any(|kind| kind.as_str() == Some(&format!("{:?}", error.kind()))) => publish_without_link(&temporary, destination, sha256),
                Err(error) => Err(error),
            }
        })();
        let _ = std::fs::remove_file(&temporary);
        outcome
    }

    /// 📊️ What one retention pass did.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Summary { pub published: u64, pub same: u64, pub conflicts: Vec<String>, pub refused: u64, pub bytes: u64 }

    /// 📦️ The retention rule: the provenance receipts of `lane` (its build directory) are copied beside their destination in the shared ledger, verified against their digests, linked into place without ever replacing an existing name and only then removed from the lane, so an interrupted pass loses nothing and the next release of the same lane finishes it. A name that exists with other bytes is reported (English and German) and stays in the lane.
    pub fn retain_lane_outputs(lane: &Path, shared: &Path, lane_id: &str, report: &mut dyn FnMut(&str)) -> std::io::Result<Summary> {
        let (mut summary, ledger) = (Summary { published: 0, same: 0, conflicts: Vec::new(), refused: 0, bytes: 0 }, rules()["ledger"].as_str().expect("ledger"));
        let (from, to) = (lane.join(ledger), shared.join(ledger));
        let names = regular_names(&from);
        if !names.is_empty() {
            let identities: Vec<(String, Identity)> = names.iter().map(|name| std::fs::symlink_metadata(from.join(name)).map(|facts| (name.clone(), identity(&facts)))).collect::<std::io::Result<_>>()?;
            let rows = entries(&from, &names)?;
            let present: Vec<String> = regular_names(&to).into_iter().filter(|name| names.contains(name)).collect();
            let shared_rows = entries(&to, &present)?;
            let actions = plan(&rows, &shared_rows);
            std::fs::create_dir_all(&to)?;
            for action in actions {
                if action.action == "refuse" { summary.refused += 1; continue; }
                let sha = rows.iter().find(|row| row.name == action.name).map(|row| row.sha256.clone()).unwrap_or_default();
                let outcome = match action.action { "same" => "same", "conflict" => "conflict", _ => publish(&from.join(&action.name), &to.join(&action.name), &sha)? };
                if outcome == "conflict" { summary.conflicts.push(action.name); continue; }
                if outcome == "published" { summary.published += 1; summary.bytes += action.bytes; } else { summary.same += 1; }
                let path = from.join(&action.name);
                let before = identities.iter().find(|(name, _)| *name == action.name).map(|(_, id)| *id).expect("identity");
                let now = identity(&std::fs::symlink_metadata(&path)?);
                let changed = changes(&before, &now, &digest(&path)?.0, &sha);
                if !changed.is_empty() { return Err(failure("changedBeforeRetirement", &[("file", action.name.clone()), ("changed", changed.join(", "))])); }
                std::fs::remove_file(&path)?;
            }
        }
        if !summary.conflicts.is_empty() {
            report(&say("retentionConflict", &[("lane", lane_id.to_owned()), ("count", summary.conflicts.len().to_string()), ("names", summary.conflicts.iter().take(4).cloned().collect::<Vec<_>>().join(", "))]));
        }
        Ok(summary)
    }

    /// 🛡️ Whether the build directory of a lane holds provenance receipts, after checking that every entry is a bounded physical file; an unresolved entry is an error.
    pub fn ledger_unresolved(build: &Path) -> std::io::Result<bool> {
        let directory = build.join(rules()["ledger"].as_str().expect("ledger"));
        let Ok(facts) = std::fs::symlink_metadata(&directory) else { return Ok(false) };
        if !facts.is_dir() { return Err(failure("physicalReceipt", &[])); }
        let rows: Vec<String> = std::fs::read_dir(&directory)?.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| ledger_name(name)).collect();
        if rows.len() as u64 > limit("maximumFiles") { return Err(failure("unresolvedReceipt", &[])); }
        for name in &rows {
            let row = std::fs::symlink_metadata(directory.join(name))?;
            if !row.is_file() || identity(&row).links != 1 || row.len() > limit("maximumFileBytes") { return Err(failure("unresolvedReceipt", &[])); }
        }
        Ok(!rows.is_empty())
    }

    fn canonical(path: &Path) -> std::io::Result<String> {
        let text = std::fs::canonicalize(path)?.to_string_lossy().replace('\\', "/");
        Ok(text.strip_prefix("//?/").map_or(text.clone(), str::to_owned))
    }

    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Destination { version: u8, target_directory: String, shared_build: String }

    /// 📝️ Records beside a lane's target directory which shared ledger receives its receipts, so whoever removes the lane while its holder is gone knows where they belong.
    pub fn record_destination(target: &Path, shared: &Path) -> std::io::Result<()> {
        let path = target.join(layout("destination"));
        let temporary = path.with_extension(format!("{}.tmp", &super::nonce()[..6]));
        let text = serde_json::to_string(&Destination { version: 1, target_directory: canonical(target)?, shared_build: shared.to_string_lossy().into_owned() }).map_err(std::io::Error::other)? + "\n";
        let outcome = std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary).and_then(|mut file| file.write_all(text.as_bytes())).and_then(|()| std::fs::rename(&temporary, &path));
        let _ = std::fs::remove_file(&temporary);
        outcome
    }

    /// 🧭️ The shared ledger a lane's target directory records, read only from a canonical, physical, bounded marker.
    pub fn read_destination(target: &Path) -> std::io::Result<PathBuf> {
        let marker = target.join(layout("destination"));
        let facts = std::fs::symlink_metadata(&marker)?;
        if !facts.is_file() || identity(&facts).links != 1 || facts.len() > limit("markerMaximumBytes") { return Err(failure("destinationRequired", &[])); }
        let text = std::fs::read_to_string(&marker)?;
        let row: Destination = serde_json::from_str(&text).map_err(|_| failure("destinationRequired", &[]))?;
        let canonical_text = serde_json::to_string(&row).map_err(std::io::Error::other)? + "\n";
        if row.version != 1 || row.target_directory != canonical(target)? || text != canonical_text { return Err(failure("destinationRequired", &[])); }
        Ok(PathBuf::from(row.shared_build))
    }

    /// 🛑️ Why a retained run did not end well: its body failed, its retention failed, or both.
    #[derive(Debug)]
    pub enum Failure<E> { Body(E), Retention(std::io::Error), Both(E, std::io::Error) }

    /// 🔗️ Runs `body` in a held lane, then publishes the lane's provenance (whether `body` succeeded or failed) and only then calls `release`, so no pass can trim a lane whose provenance is not yet in the shared ledger. A failing body keeps its own error (a failing retention joins it); after a successful body a failing retention is the error, because the caller would otherwise lose the provenance of a build that looked successful.
    pub fn with_lane_retention<T, E>(target: &Path, build: &Path, lane_id: &str, shared: &Path, report: &mut dyn FnMut(&str), release: impl FnOnce(), body: impl FnOnce() -> Result<T, E>) -> Result<T, Failure<E>> {
        let admitted = (|| -> std::io::Result<()> {
            if target.join(layout("destination")).exists() {
                let previous = read_destination(target)?;
                if previous != shared {
                    let moved = retain_lane_outputs(build, &previous, lane_id, &mut |line| report(line))?;
                    if !moved.conflicts.is_empty() || moved.refused > 0 || ledger_unresolved(build)? { return Err(failure("previousUnresolved", &[])); }
                }
            } else if ledger_unresolved(build)? { return Err(failure("ledgerWithoutDestination", &[])); }
            record_destination(target, shared)?;
            read_destination(target).map(|_| ())
        })();
        let (value, bodied) = match &admitted { Ok(()) => match body() { Ok(value) => (Some(value), None), Err(error) => (None, Some(error)) }, Err(_) => (None, None) };
        let kept = admitted.is_ok().then(|| retain_lane_outputs(build, shared, lane_id, report).and_then(|summary| if summary.conflicts.is_empty() && summary.refused == 0 { Ok(()) } else { Err(failure("custodyUnresolved", &[])) })).and_then(Result::err);
        release();
        match (value, bodied, admitted.err().or(kept)) {
            (Some(value), None, None) => Ok(value),
            (_, Some(error), Some(second)) => Err(Failure::Both(error, second)),
            (_, Some(error), None) => Err(Failure::Body(error)),
            (_, None, Some(second)) => Err(Failure::Retention(second)),
            (None, None, None) => unreachable!("a body that neither returned nor failed"),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🏊️pool/🦀️.rs"]
mod pool_tests;
