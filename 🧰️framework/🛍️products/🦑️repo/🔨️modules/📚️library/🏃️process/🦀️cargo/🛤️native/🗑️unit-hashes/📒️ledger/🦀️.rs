//! 📒️ The headroom ledger and its lease: one record file per command in the image, a history of what finished commands wrote, the claim that serialises the decision and the admission loop that waits for room with progress, reclaim and cancellation. The rule itself is `headroom::decide`.
//! @see ../🧬️schema/🔣️.json
//! @see https://developer.apple.com/documentation/foundation/filemanager

use super::headroom::{decide, estimate, prior, record, Decision, History, Input, Request, Row, Sample};
use super::measure::Facts;
use super::{relief, say};
use semio_framework_repo_cargo_lanes as lanes;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

fn rule(name: &str) -> &'static Value { &super::policy()["headroom"][name] }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("headroom policy number") }
fn word(name: &str) -> &'static str { rule(name).as_str().expect("headroom policy word") }
fn gib(bytes: u64) -> String { let tenths = (bytes as u128 * 10 + (1 << 29)) >> 30; format!("{}.{}", tenths / 10, tenths % 10) }

/// 📂️ Where the ledger of a cache root lives.
pub fn directory(root: &Path) -> PathBuf { root.join(word("headroomDirectory")) }

fn locks(root: &Path) -> PathBuf { root.join(word("locksDirectory")) }
fn history_path(directory: &Path) -> PathBuf { directory.join(word("historyFile")) }

/// 🏷️ The class of a command under a temperature: whitespace runs become one underscore, the name is cut to its maximum.
pub fn class_name(name: &str, temperature: &str) -> String {
    let mut text = String::new();
    let mut gap = false;
    for character in name.chars() {
        if character.is_whitespace() { gap = true; continue; }
        if gap { text.push('_'); gap = false; }
        text.push(character);
    }
    if gap { text.push('_'); }
    format!("{}#{temperature}", text.chars().take(number("maximumClassLength") as usize).collect::<String>())
}

fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let temporary = PathBuf::from(format!("{}.{}.tmp", path.display(), &lanes::nonce()[..6]));
    let outcome = std::fs::write(&temporary, text).and_then(|()| std::fs::rename(&temporary, path));
    if outcome.is_err() { let _ = std::fs::remove_file(&temporary); }
    outcome
}

fn roomy<T>(root: &Path, mut body: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    match body() {
        Err(error) if error.raw_os_error() == Some(28) && relief::release_ballast(root) => body(),
        other => other,
    }
}

fn age_ms(path: &Path) -> Option<u64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(SystemTime::now().duration_since(modified).map_or(0, |elapsed| elapsed.as_millis() as u64))
}

fn alive(pid: u64, start_ms: u64) -> bool {
    match semio_framework_process_identity::process_start(pid) {
        Some(started) => started.abs_diff(start_ms) <= number("livenessToleranceMilliseconds"),
        None => !semio_framework_process_identity::process_is_absent(pid),
    }
}

/// 📖️ The live commands of a ledger directory: a verified running process stays visible whatever its heartbeat age, a waiting record only while fresh, and records of dead, silent or abandoned commands are removed.
pub fn read_rows(directory: &Path) -> Vec<Row> {
    let Ok(entries) = std::fs::read_dir(directory) else { return Vec::new() };
    let names: Vec<String> = entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect();
    for name in names.iter().filter(|name| name.ends_with(".tmp")) {
        if age_ms(&directory.join(name)).is_some_and(|age| age > number("abandonedMilliseconds")) { let _ = std::fs::remove_file(directory.join(name)); }
    }
    let mut rows = Vec::new();
    for name in names.iter().filter(|name| name.ends_with(".json") && name.as_str() != word("historyFile")) {
        let path = directory.join(name);
        let Some(age) = age_ms(&path) else { continue };
        let Some(value) = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
        let holder = value["pid"].as_u64().filter(|pid| *pid > 0).zip(value["startMs"].as_u64().filter(|start| *start > 0));
        let live = holder.is_some_and(|(pid, start)| alive(pid, start));
        let state = value["state"].as_str().unwrap_or("");
        let row = (|| Some(Row { id: value["id"].as_str()?.to_owned(), state: state.to_owned(), reserved_bytes: value["reservedBytes"].as_u64()?, ramp_milliseconds: value["rampMilliseconds"].as_u64()?, arrived_ms: value["arrivedMs"].as_u64()?, admitted_ms: value["admittedMs"].as_u64() }))().filter(|_| state == "waiting" || state == "running");
        let running = row.is_some() && state == "running" && live;
        if !running && (age > number("abandonedMilliseconds") || holder.is_none() || age > number("staleMilliseconds") && !live) { let _ = std::fs::remove_file(&path); continue; }
        if let Some(row) = row.filter(|_| live && (running || age <= number("staleMilliseconds"))) { rows.push(row); }
    }
    rows
}

/// 📖️ The history of a ledger directory; a missing, unreadable or malformed file is an empty history and a malformed row is skipped.
pub fn read_history(directory: &Path) -> History {
    let Some(value) = std::fs::read(history_path(directory)).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { return History::default() };
    let mut classes = std::collections::BTreeMap::new();
    for (name, rows) in value["classes"].as_object().into_iter().flatten() {
        if let Some(rows) = rows.as_array() { classes.insert(name.clone(), rows.iter().filter_map(|row| serde_json::from_value::<Sample>(row.clone()).ok()).collect()); }
    }
    History { classes }
}

fn write_history(root: &Path, directory: &Path, history: &History) -> std::io::Result<()> {
    let text = json!({"version": 1, "classes": history.classes}).to_string();
    roomy(root, || write_atomic(&history_path(directory), &text))
}

/// 🙋️ What a command asks the ledger for.
pub struct Admission<'a> { pub root: &'a Path, pub classes: &'a [String], pub temperature: &'a str, pub label: &'a str, pub language: &'a str, pub minimum_bytes: Option<u64>, pub id: Option<String> }

/// 🔌️ What admission touches: the measure (`None` while unmeasured), the reclaim that frees the bytes it is given and answers whether a collection ran, the soft reclaim run every turn, the cancellation and the report.
pub struct Ports<'a> {
    pub measure: Arc<dyn Fn() -> Option<Facts> + Send + Sync>,
    pub reclaim: Arc<dyn Fn(u64) -> bool + Send + Sync>,
    pub soft: &'a dyn Fn(),
    pub cancelled: &'a dyn Fn() -> bool,
    pub report: &'a mut dyn FnMut(String),
}

/// 🚫️ Why an admission ended without a lease.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused { Cancelled, Unmeasured, Full }

impl Refused { pub fn message(self) -> &'static str { match self { Refused::Cancelled => "cargo.native-lease-cancelled", Refused::Unmeasured => "cargo.measured-headroom-required-for-a-minimum-reservation", Refused::Full => "cargo.native-lease-no-space-for-record" } } }

/// 🎟️ An admitted command's hold on the image; `release` ends the reservation and records what the command wrote under its classes.
pub struct Lease { pub id: String, pub reserved_bytes: u64, pub waited_ms: u64, root: PathBuf, directory: PathBuf, file: PathBuf, names: Vec<String>, classes: Vec<String>, admitted_ms: u64, stop: Arc<AtomicBool>, uncontended: bool, token: String, active: bool }

impl Lease {
    fn unlimited() -> Lease { Lease { id: "-".to_owned(), reserved_bytes: 0, waited_ms: 0, root: PathBuf::new(), directory: PathBuf::new(), file: PathBuf::new(), names: Vec::new(), classes: Vec::new(), admitted_ms: 0, stop: Arc::new(AtomicBool::new(true)), uncontended: false, token: String::new(), active: false } }

    /// 🔒️ Whether no other measured writer was admitted in the observation interval of this command.
    pub fn image_write_uncontended(&self) -> bool {
        self.active && self.uncontended && read_rows(&self.directory).iter().all(|row| row.id == self.id) && std::fs::read_to_string(self.directory.join(word("latestAdmissionFile"))).is_ok_and(|text| text == self.token)
    }

    /// 🔓️ Ends the reservation; with `grown` the command is recorded under its classes (or under `temperature` when it ran under another one than it was admitted).
    pub fn release(mut self, grown: Option<u64>, temperature: Option<&str>) {
        if !self.active { return; }
        self.active = false;
        self.stop.store(true, Ordering::Release);
        let _ = std::fs::remove_file(&self.file);
        let Some(grown) = grown else { return };
        let now = lanes::now_ms();
        let sample = Sample { bytes: grown.min(number("maximumRecordedBytes")), wall_ms: now.saturating_sub(self.admitted_ms).min(number("maximumRecordedWallMilliseconds")), at_ms: now };
        let names = temperature.map_or(self.names.clone(), |temperature| self.classes.iter().map(|name| class_name(name, temperature)).collect());
        for _ in 0..number("claimAttempts") {
            if let Some(claim) = lanes::try_claim(&locks(&self.root), word("claim"), None) {
                let _ = write_history(&self.root, &self.directory, &record(&read_history(&self.directory), &names, &sample));
                claim.release();
                return;
            }
            std::thread::sleep(Duration::from_millis(number("claimPollMilliseconds")));
        }
    }
}

impl Drop for Lease { fn drop(&mut self) { if self.active { self.stop.store(true, Ordering::Release); let _ = std::fs::remove_file(&self.file); } } }

fn pause(milliseconds: u64, cancelled: &dyn Fn() -> bool) -> bool {
    let mut left = milliseconds;
    while left > 0 { if cancelled() { return false; } let step = left.min(25); std::thread::sleep(Duration::from_millis(step)); left -= step; }
    !cancelled()
}

fn beat(path: PathBuf, stop: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut slept = 0;
        while !stop.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(25));
            slept += 25;
            if slept >= number("heartbeatMilliseconds") { slept = 0; let _ = std::fs::OpenOptions::new().write(true).open(&path).and_then(|file| file.set_modified(SystemTime::now())); }
        }
    });
}

fn monitor(ports: &Ports<'_>, stop: Arc<AtomicBool>) {
    let (measure, reclaim) = (ports.measure.clone(), ports.reclaim.clone());
    let flight = Arc::new(AtomicBool::new(false));
    std::thread::spawn(move || {
        let mut slept = 0;
        while !stop.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(25));
            slept += 25;
            if slept < number("monitorMilliseconds") { continue; }
            slept = 0;
            let Some(facts) = measure() else { continue };
            let floor = super::headroom::floor_bytes(facts.volume_bytes);
            if facts.free_bytes < floor && !flight.swap(true, Ordering::AcqRel) {
                let (reclaim, flight) = (reclaim.clone(), flight.clone());
                std::thread::spawn(move || { reclaim(2 * floor - facts.free_bytes); flight.store(false, Ordering::Release); });
            }
        }
    });
}

enum Claimed<T> { Done(T), Cancelled }

fn with_claim<T>(root: &Path, cancelled: &dyn Fn() -> bool, body: impl FnOnce() -> T) -> Claimed<T> {
    let directory = locks(root);
    loop {
        if cancelled() { return Claimed::Cancelled; }
        let claim = lanes::try_claim(&directory, word("claim"), None).or_else(|| if !lanes::claim_held(&directory, word("claim")) && relief::release_ballast(root) { lanes::try_claim(&directory, word("claim"), None) } else { None });
        if let Some(claim) = claim { let outcome = body(); claim.release(); return Claimed::Done(outcome); }
        if !pause(number("claimPollMilliseconds"), cancelled) { return Claimed::Cancelled; }
    }
}

/// 🏦️ Admits one command to the image: it reserves what its classes are expected to write, waits for room while it reports its progress and frees space on demand, and holds the reservation as a lease until it is released. An unmeasured image admits without a reservation unless a minimum was asked for.
pub fn admit(request: &Admission<'_>, ports: &mut Ports<'_>) -> Result<Lease, Refused> {
    let Some(start) = (ports.measure)() else { return if request.minimum_bytes.is_some() { Err(Refused::Unmeasured) } else { Ok(Lease::unlimited()) } };
    let directory = directory(request.root);
    let names: Vec<String> = request.classes.iter().map(|name| class_name(name, request.temperature)).collect();
    let learned = estimate(&read_history(&directory), &names, &prior(request.classes, request.temperature).expect("headroom prior"), start.volume_bytes);
    let reserved = learned.reserved_bytes.max(request.minimum_bytes.unwrap_or(0));
    let id = request.id.clone().unwrap_or_else(|| lanes::nonce()[..16].to_owned());
    let (file, arrived) = (directory.join(format!("{id}.json")), lanes::now_ms());
    let (pid, started) = { let pid = u64::from(std::process::id()); (pid, semio_framework_process_identity::process_start(pid).unwrap_or(arrived)) };
    let token = lanes::nonce()[..24].to_owned();
    relief::ensure_ballast(request.root, Some(start.free_bytes));
    let write = |state: &str, admitted: Option<u64>| roomy(request.root, || write_atomic(&file, &json!({"version": 1, "pid": pid, "startMs": started, "label": request.label.chars().take(number("labelMaximum") as usize).collect::<String>(), "id": id, "state": state, "reservedBytes": reserved, "rampMilliseconds": learned.ramp_milliseconds, "arrivedMs": arrived, "admittedMs": admitted}).to_string()));
    let stop = Arc::new(AtomicBool::new(false));
    let fail = |stop: &Arc<AtomicBool>, file: &Path, error: Refused| { stop.store(true, Ordering::Release); let _ = std::fs::remove_file(file); Err(error) };
    let (mut beating, mut deferred, mut poll, mut reclaimed) = (false, 0u64, number("pollMilliseconds"), false);
    let (mut next_reclaim, mut last_progress, mut admitted_at, mut uncontended) = (None::<u64>, None::<u64>, 0u64, false);
    loop {
        if (ports.cancelled)() { return fail(&stop, &file, Refused::Cancelled); }
        if !beating {
            match roomy(request.root, || lanes::create_below_existing(&directory)).and_then(|()| write("waiting", None)) {
                Ok(()) => { beating = true; beat(file.clone(), stop.clone()); }
                Err(error) if error.raw_os_error() == Some(28) => { deferred += 1; if deferred >= number("claimAttempts") { return fail(&stop, &file, Refused::Full); } }
                Err(_) => { return if request.minimum_bytes.is_some() { fail(&stop, &file, Refused::Full) } else { stop.store(true, Ordering::Release); Ok(Lease::unlimited()) }; }
            }
        }
        (ports.soft)();
        let decided = if beating {
            let outcome = with_claim(request.root, ports.cancelled, || {
                let volume = (ports.measure)().unwrap_or(start);
                let at = lanes::now_ms();
                let rows = read_rows(&directory);
                let decision = decide(&Input { free_bytes: volume.free_bytes, volume_bytes: volume.volume_bytes, now_ms: at, request: Request { id: id.clone(), reserved_bytes: reserved, arrived_ms: arrived }, rows: rows.clone(), reclaimed });
                if decision.verdict == "admit" {
                    admitted_at = at;
                    let _ = write("running", Some(at));
                    let _ = roomy(request.root, || write_atomic(&directory.join(word("latestAdmissionFile")), &token));
                    uncontended = rows.iter().all(|row| row.id == id);
                }
                (decision, volume, at)
            });
            match outcome { Claimed::Done(row) => { deferred = 0; Some(row) } Claimed::Cancelled => return fail(&stop, &file, Refused::Cancelled) }
        } else { None };
        let (volume, at) = decided.as_ref().map_or_else(|| ((ports.measure)().unwrap_or(start), lanes::now_ms()), |(_, volume, at)| (*volume, *at));
        let decision: Option<&Decision> = decided.as_ref().map(|(decision, _, _)| decision);
        let facts = [("need", gib(reserved)), ("free", gib(volume.free_bytes)), ("held", gib(decision.map_or(0, |d| d.held_bytes))), ("running", decision.map_or(0, |d| d.running).to_string()), ("ahead", gib(decision.map_or(0, |d| d.ahead_bytes))), ("floor", gib(decision.map_or_else(|| super::headroom::floor_bytes(volume.volume_bytes), |d| d.floor_bytes))), ("seconds", ((at.saturating_sub(arrived) + 500) / 1000).to_string())];
        if decision.is_some_and(|d| d.verdict == "admit") {
            if decision.is_some_and(|d| d.reason == "alone") { (ports.report)(say("headroomAlone", request.language, &facts)); } else if last_progress.is_some() { (ports.report)(say("headroomAdmitted", request.language, &facts)); }
            break;
        }
        if last_progress.is_none_or(|last| at.saturating_sub(last) >= number("progressMilliseconds")) { last_progress = Some(at); (ports.report)(say(if decision.is_some() { "headroomWaiting" } else { "headroomMetadataWaiting" }, request.language, &facts)); }
        if decision.is_none_or(|d| d.reason == "space") && next_reclaim.is_none_or(|next| at >= next) {
            let shortfall = decision.map_or_else(|| number("minimumBytes").max((reserved + super::headroom::floor_bytes(volume.volume_bytes)).saturating_sub(volume.free_bytes)), |d| d.shortfall_bytes);
            if next_reclaim.is_none() { (ports.report)(say("headroomReclaiming", request.language, &[("shortfall", gib(shortfall))])); }
            let mut interval = number("reclaimIntervalMilliseconds");
            if (ports.reclaim)(shortfall) {
                reclaimed = true;
                if (ports.measure)().is_some_and(|after| after.free_bytes <= volume.free_bytes) { interval = number("watchPollMilliseconds"); }
            }
            next_reclaim = Some(lanes::now_ms() + interval);
            continue;
        }
        if !pause(poll, ports.cancelled) { return fail(&stop, &file, Refused::Cancelled); }
        poll = number("pollMaximumMilliseconds").min((poll * number("pollBackoffBasisPoints")).div_ceil(10000));
    }
    monitor(ports, stop.clone());
    Ok(Lease { id, reserved_bytes: reserved, waited_ms: admitted_at.saturating_sub(arrived), root: request.root.to_owned(), directory, file, names, classes: request.classes.to_vec(), admitted_ms: admitted_at, stop, uncontended, token, active: true })
}

/// 🔒️ A shared flag a caller flips to cancel an admission.
pub fn cancellation() -> (Arc<Mutex<bool>>, impl Fn() -> bool) { let flag = Arc::new(Mutex::new(false)); let reader = flag.clone(); (flag, move || *reader.lock().expect("cancel flag")) }
