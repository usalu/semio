//! 🏺 Stale Cargo unit hashes: the `build/<crate>/<hash>` directories of a lane that its latest build no longer uses, with the `deps` and `.fingerprint` entries of the same hash, collected as the area `cargo-unit-hashes`.
//! Used is read from Cargo's own fingerprint files (never from access times) and from the lane's build record; the same rule runs in `repo cache gc` and in the admission of `repo cargo` before it refuses.
//! @see ./🧬️schema/🔣️.json

use semio_framework_repo_cargo_lanes as lanes;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

#[path = "📈️fill/🦀️.rs"]
pub mod fill;
#[path = "♻️reclaim/🦀️.rs"]
pub mod reclaim;
use semio_framework_repo_cargo_unit_hashes_relief as relief;
#[path = "🧹️apply/🦀️.rs"]
pub mod apply;
#[path = "🎟️lease/🦀️.rs"]
pub mod lease;
#[path = "🌊️watch/🦀️.rs"]
pub mod watch;
#[path = "🧽️prune/🦀️.rs"]
pub mod prune;
#[path = "🥀️retire/🦀️.rs"]
pub mod retire;
#[path = "📒️ledger/🦀️.rs"]
pub mod ledger;
use semio_framework_repo_cargo_unit_hashes_headroom as headroom;
#[path = "🖥️host/🦀️.rs"]
pub mod host;
#[path = "📏️measure/🦀️.rs"]
pub mod measure;
#[path = "🧩️runs/🦀️.rs"]
pub mod runs;
#[path = "🎯️targets/🦀️.rs"]
pub mod targets;

use semio_framework_repo_cargo_unit_hashes_policy::{area, number, policy, say, size, stage_name, word, words};

/// 🧱️ One unit directory as the planner sees it: `kind` is the sorted `dep-*` names of its fingerprint, `fingerprint` the hash Cargo wrote for it and `deps` the fingerprints of the units it was built from.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub path: String,
    #[serde(rename = "crate")]
    pub krate: String,
    pub kind: String,
    pub valid: bool,
    pub used_ms: u64,
    pub fingerprint: Option<String>,
    pub deps: Vec<String>,
    pub leased: bool,
}

/// 📥️ What the planner decides on: the clock, the age guard, when the latest build of the lane began and its units.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub now_ms: u64,
    pub age_guard_ms: u64,
    pub build_start_ms: Option<u64>,
    pub units: Vec<Unit>,
}

/// 📤️ The kept units with why, and the removed ones with why, both in a fixed order.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    pub keep: Vec<(String, &'static str)>,
    pub remove: Vec<(String, &'static str)>,
}

fn newer(unit: &Unit, best: &Unit) -> bool { unit.used_ms > best.used_ms || unit.used_ms == best.used_ms && unit.path < best.path }

/// 🧮️ Plans which unit hashes of one profile stay: a leased one, one inside the age guard, one written since the latest build of its lane began, the newest of its crate and kind, and every unit a kept one was built from (by fingerprint). All others go: a unit with a fingerprint is `superseded`, a directory without one `orphan`. Pure and deterministic; the Python oracle of the tests agrees.
pub fn plan(input: &Input) -> Plan {
    let mut best: HashMap<(&str, &str), &Unit> = HashMap::new();
    for unit in input.units.iter().filter(|unit| unit.valid) {
        let slot = best.entry((unit.krate.as_str(), unit.kind.as_str())).or_insert(unit);
        if newer(unit, slot) { *slot = unit; }
    }
    let mut why: HashMap<&str, &'static str> = HashMap::new();
    for unit in &input.units {
        let reason = if unit.leased { "leased" }
            else if input.now_ms.saturating_sub(unit.used_ms) < input.age_guard_ms { "recent" }
            else if unit.valid && input.build_start_ms.is_some_and(|start| unit.used_ms >= start) { "latest-plan" }
            else if unit.valid && best.get(&(unit.krate.as_str(), unit.kind.as_str())).is_some_and(|top| top.path == unit.path) { "newest" }
            else { continue };
        why.insert(unit.path.as_str(), reason);
    }
    let mut by_fingerprint: HashMap<&str, Vec<&Unit>> = HashMap::new();
    for unit in input.units.iter().filter(|unit| unit.valid) {
        if let Some(fingerprint) = &unit.fingerprint { by_fingerprint.entry(fingerprint.as_str()).or_default().push(unit); }
    }
    let mut queue: Vec<&Unit> = input.units.iter().filter(|unit| unit.valid && why.contains_key(unit.path.as_str())).collect();
    while let Some(unit) = queue.pop() {
        for dependency in unit.deps.iter().filter_map(|fingerprint| by_fingerprint.get(fingerprint.as_str())).flatten() {
            if !why.contains_key(dependency.path.as_str()) { why.insert(dependency.path.as_str(), "dependency"); queue.push(dependency); }
        }
    }
    let mut keep: Vec<(String, &'static str)> = input.units.iter().filter_map(|unit| why.get(unit.path.as_str()).map(|reason| (unit.path.clone(), *reason))).collect();
    keep.sort();
    let mut gone: Vec<&Unit> = input.units.iter().filter(|unit| !why.contains_key(unit.path.as_str())).collect();
    gone.sort_by(|left, right| left.used_ms.cmp(&right.used_ms).then_with(|| left.path.cmp(&right.path)));
    Plan { keep, remove: gone.into_iter().map(|unit| (unit.path.clone(), if unit.valid { "superseded" } else { "orphan" })).collect() }
}

fn modified_ms(path: &Path) -> u64 {
    std::fs::symlink_metadata(path).ok().and_then(|facts| facts.modified().ok()).and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn subdirectories(path: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(path) else { return Vec::new() };
    let mut found: Vec<PathBuf> = entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.path()).collect();
    found.sort();
    found
}

fn is_hash(name: &str) -> bool { name.len() == 16 && name.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

fn fingerprint_of(directory: &Path, names: &[String]) -> (Option<String>, Vec<String>) {
    let suffix = word("fingerprintSuffix");
    for name in names.iter().filter(|name| name.ends_with(suffix)) {
        let stem = &name[..name.len() - suffix.len()];
        let own = std::fs::read_to_string(directory.join(stem)).ok().map(|text| text.trim().to_owned()).filter(|text| is_hash(text));
        let row: Option<Value> = std::fs::read(directory.join(name)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let deps = row.as_ref().and_then(|row| row["deps"].as_array()).map(|list| list.iter().filter_map(|dependency| dependency[3].as_u64()).map(|value| format!("{value:016x}")).collect()).unwrap_or_default();
        if own.is_some() { return (own, deps); }
    }
    (None, Vec::new())
}

/// 🔭️ Reads one unit directory: valid with a fingerprint directory, whose files give the kind, the fingerprint, the dependency fingerprints and the last write; a directory without one is an orphan whose last write is its own and its output's.
pub fn read_unit(path: &Path, krate: &str) -> Unit {
    let marker = path.join(word("marker"));
    let mut names: Vec<String> = std::fs::read_dir(&marker).map(|entries| entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect()).unwrap_or_default();
    names.sort();
    let valid = marker.is_dir();
    let prefix = word("dependencyPrefix");
    let used_ms = if valid { names.iter().map(|name| modified_ms(&marker.join(name))).max().unwrap_or_else(|| modified_ms(&marker)) } else { modified_ms(path).max(modified_ms(&path.join("out"))) };
    let (fingerprint, deps) = if valid { fingerprint_of(&marker, &names) } else { (None, Vec::new()) };
    Unit { path: path.to_string_lossy().into_owned(), krate: krate.to_owned(), kind: names.iter().filter(|name| name.starts_with(prefix)).cloned().collect::<Vec<_>>().join("|"), valid, used_ms, fingerprint, deps, leased: false }
}

#[allow(dead_code)]
enum Grip { Free(File), Held, Absent }

fn grip(path: &Path) -> Grip {
    let Ok(file) = OpenOptions::new().read(true).write(true).open(path) else { return Grip::Absent };
    match file.try_lock() { Ok(()) => Grip::Free(file), Err(TryLockError::WouldBlock | TryLockError::Error(_)) => Grip::Held }
}

fn held(path: &Path) -> bool { matches!(grip(path), Grip::Held) }

fn allocated(path: &Path) -> u64 {
    let (mut total, mut seen, mut stack) = (0u64, 0u64, vec![path.to_path_buf()]);
    while let Some(next) = stack.pop() {
        let Ok(facts) = std::fs::symlink_metadata(&next) else { continue };
        #[cfg(unix)]
        { total += std::os::unix::fs::MetadataExt::blocks(&facts) * 512; }
        #[cfg(not(unix))]
        { total += facts.len(); }
        seen += 1;
        if seen > number("maximumEntriesPerUnit") { break; }
        if facts.is_dir() { stack.extend(std::fs::read_dir(&next).into_iter().flatten().flatten().map(|entry| entry.path())); }
    }
    total
}

fn siblings(profile: &Path, hash: &str) -> Vec<PathBuf> {
    let needle = format!("-{hash}");
    words("siblings").into_iter().flat_map(|name| std::fs::read_dir(profile.join(name)).into_iter().flatten().flatten()).filter(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        name.match_indices(&needle).any(|(at, _)| name[at + needle.len()..].is_empty() || name[at + needle.len()..].starts_with('.'))
    }).map(|entry| entry.path()).collect()
}

fn expand(store: &Path, pattern: &str) -> Vec<PathBuf> {
    pattern.split('/').fold(vec![store.to_path_buf()], |paths, part| if part == "*" { paths.iter().flat_map(|path| subdirectories(path)).collect() } else { paths.into_iter().map(|path| path.join(part)).filter(|path| path.is_dir()).collect() })
}

fn profiles(base: &Path, excluded: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut level = subdirectories(base).into_iter().filter(|path| path.file_name().and_then(|name| name.to_str()).is_some_and(|name| !excluded.contains(&name))).collect::<Vec<_>>();
    for depth in 1..=number("maximumProfileDepth") {
        let mut next = Vec::new();
        for path in level { if path.join(word("directory")).is_dir() { found.push(path); } else if depth < number("maximumProfileDepth") { next.extend(subdirectories(&path)); } }
        level = next;
    }
    found
}

fn idle_sessions(profile: &Path, now_ms: u64) -> Vec<PathBuf> {
    let suffix = word("sessionLockSuffix");
    subdirectories(&profile.join(word("incrementalDirectory"))).into_iter().filter(|session| {
        let entries: Vec<PathBuf> = std::fs::read_dir(session).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
        let used = entries.iter().map(|path| modified_ms(path)).chain([modified_ms(session)]).max().unwrap_or(0);
        now_ms.saturating_sub(used) >= number("incrementalIdleMilliseconds") && !entries.iter().any(|path| path.to_string_lossy().ends_with(suffix) && held(path))
    }).collect()
}

/// 🌱️ One Cargo incremental session directory (`incremental/<crate-hash>/s-<stamp>-<id>-<hash>`) as the planner sees it: when it or its lock was last touched and whether a running compiler holds its lock.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRow {
    pub name: String,
    pub used_ms: u64,
    pub held: bool,
}

/// 📥️ The sessions of one crate directory, the clock and the idle time after which a superseded one may go.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInput {
    pub now_ms: u64,
    pub idle_ms: u64,
    pub sessions: Vec<SessionRow>,
}

/// 🧮️ Plans which sessions of one crate directory go: the newest (by use, then name) always stays, every older one goes once it is idle for `idle_ms` and no compiler holds its lock, oldest first. Pure and deterministic.
pub fn plan_sessions(input: &SessionInput) -> Vec<String> {
    let Some(newest) = input.sessions.iter().max_by(|left, right| left.used_ms.cmp(&right.used_ms).then_with(|| left.name.cmp(&right.name))) else { return Vec::new() };
    let mut gone: Vec<&SessionRow> = input.sessions.iter().filter(|row| row.name != newest.name && !row.held && input.now_ms.saturating_sub(row.used_ms) >= input.idle_ms).collect();
    gone.sort_by(|left, right| left.used_ms.cmp(&right.used_ms).then_with(|| left.name.cmp(&right.name)));
    gone.into_iter().map(|row| row.name.clone()).collect()
}

/// 🔒️ The lock file of a session directory: its name without the trailing content hash, plus the lock suffix.
fn session_lock(crate_dir: &Path, name: &str) -> PathBuf { crate_dir.join(format!("{}{}", name.rsplit_once('-').map_or(name, |(head, _)| head), word("sessionLockSuffix"))) }

/// 🗂️ The superseded sessions of a profile with their lock files, judged per crate directory by [`plan_sessions`]; crate directories in `skip` (removed whole) are left out.
fn superseded_sessions(profile: &Path, now_ms: u64, skip: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
    let mut found = Vec::new();
    for crate_dir in subdirectories(&profile.join(word("incrementalDirectory"))).into_iter().filter(|path| !skip.contains(path)) {
        let rows: Vec<(PathBuf, SessionRow)> = subdirectories(&crate_dir).into_iter().filter_map(|dir| {
            let name = dir.file_name()?.to_string_lossy().into_owned();
            if !name.starts_with(word("sessionPrefix")) { return None; }
            let lock = session_lock(&crate_dir, &name);
            Some((dir.clone(), SessionRow { used_ms: modified_ms(&dir).max(modified_ms(&lock)), held: held(&lock), name }))
        }).collect();
        let gone = plan_sessions(&SessionInput { now_ms, idle_ms: number("supersededSessionIdleMilliseconds"), sessions: rows.iter().map(|row| row.1.clone()).collect() });
        found.extend(gone.into_iter().filter_map(|name| rows.iter().find(|row| row.1.name == name).map(|row| (row.0.clone(), session_lock(&crate_dir, &name)))));
    }
    found
}

/// 🌱️ One session counted against the incremental budget of its profile: its allocated bytes, when it or its lock was last touched and whether a running compiler holds its lock.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapRow {
    pub name: String,
    pub used_ms: u64,
    pub bytes: u64,
    pub held: bool,
}

/// 🧮️ Plans which sessions of one lane profile go to hold it at `budget_bytes`: oldest first, never one a compiler holds nor one younger than `minimum_age_ms`, the newest of a crate included (a rebuild of that crate starts cold, the price of a bounded lane). Pure and deterministic.
pub fn plan_session_cap(rows: &[CapRow], now_ms: u64, minimum_age_ms: u64, budget_bytes: u64) -> Vec<String> {
    let mut total: u64 = rows.iter().map(|row| row.bytes).sum();
    let mut ordered: Vec<&CapRow> = rows.iter().collect();
    ordered.sort_by(|left, right| left.used_ms.cmp(&right.used_ms).then_with(|| left.name.cmp(&right.name)));
    let mut gone = Vec::new();
    for row in ordered {
        if total <= budget_bytes { break; }
        if row.held || now_ms.saturating_sub(row.used_ms) < minimum_age_ms { continue; }
        total -= row.bytes;
        gone.push(row.name.clone());
    }
    gone
}

fn sweep_sessions(report: &mut Report, profile: &Path, id: Option<&str>, base: &Path, options: &Options<'_>) {
    let whole = idle_sessions(profile, options.now_ms);
    let lane = || id.map_or_else(|| base.display().to_string(), str::to_owned);
    for session in &whole {
        let bytes = allocated(session);
        if !options.dry_run && std::fs::remove_dir_all(session).is_err() { report.held += 1; continue; }
        report.sessions += 1;
        report.freed_bytes += bytes;
        report.lanes.entry(lane()).or_default().1 += bytes;
    }
    for (session, lock) in superseded_sessions(profile, options.now_ms, &whole) {
        let bytes = allocated(&session) + allocated(&lock);
        if !options.dry_run {
            if std::fs::remove_dir_all(&session).is_err() { report.held += 1; continue; }
            let _ = std::fs::remove_file(&lock);
        }
        report.sessions += 1;
        report.freed_bytes += bytes;
        report.lanes.entry(lane()).or_default().1 += bytes;
    }
    if id.is_none() { return; }
    let gone_now: Vec<PathBuf> = if options.dry_run { superseded_sessions(profile, options.now_ms, &whole).into_iter().map(|row| row.0).collect() } else { Vec::new() };
    let mut rows: Vec<(PathBuf, PathBuf, CapRow)> = Vec::new();
    for crate_dir in subdirectories(&profile.join(word("incrementalDirectory"))).into_iter().filter(|path| !whole.contains(path)) {
        for dir in subdirectories(&crate_dir) {
            let name = dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            if !name.starts_with(word("sessionPrefix")) || gone_now.contains(&dir) { continue; }
            let lock = session_lock(&crate_dir, &name);
            rows.push((dir.clone(), lock.clone(), CapRow { name: dir.display().to_string(), used_ms: modified_ms(&dir).max(modified_ms(&lock)), bytes: allocated(&dir), held: held(&lock) }));
        }
    }
    let plan = plan_session_cap(&rows.iter().map(|row| row.2.clone()).collect::<Vec<_>>(), options.now_ms, number("supersededSessionIdleMilliseconds"), number("incrementalProfileBudgetBytes"));
    for name in plan {
        let Some((session, lock, row)) = rows.iter().find(|row| row.2.name == name) else { continue };
        if !options.dry_run {
            if std::fs::remove_dir_all(session).is_err() { report.held += 1; continue; }
            let _ = std::fs::remove_file(lock);
        }
        report.sessions += 1;
        report.freed_bytes += row.bytes;
        report.lanes.entry(id.map_or_else(|| base.display().to_string(), str::to_owned)).or_default().1 += row.bytes;
    }
}

/// 🔭️ Every unit directory of a profile, read with its fingerprint and whether a running compiler locks it.
fn profile_units(profile: &Path) -> Vec<Unit> {
    let mut units = Vec::new();
    for crate_dir in subdirectories(&profile.join(word("directory"))) {
        let name = crate_dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        for path in subdirectories(&crate_dir).into_iter().filter(|path| path.file_name().and_then(|name| name.to_str()).is_some_and(is_hash)) {
            let mut unit = read_unit(&path, &name);
            unit.leased = held(&path.join(word("lockName")));
            units.push(unit);
        }
    }
    units
}

/// 🎛️ How a reclaim runs: only plan or remove, the clock, the cancellation probe and the progress report `(done, total, path)`.
pub struct Options<'a> {
    pub dry_run: bool,
    pub now_ms: u64,
    pub cancelled: &'a dyn Fn() -> bool,
    pub progress: &'a dyn Fn(usize, usize, &str),
}

/// 📋️ What a reclaim did, or in a dry run would do: units and bytes per lane, units kept, units and lanes left because a holder was seen.
#[derive(Debug, Default, Clone)]
pub struct Report {
    pub dry_run: bool,
    pub removed: usize,
    pub sessions: usize,
    pub files: usize,
    pub live_lanes: usize,
    pub freed_bytes: u64,
    pub kept: usize,
    pub held: usize,
    pub cancelled: bool,
    pub lanes: BTreeMap<String, (usize, u64)>,
    pub held_names: Vec<String>,
}

fn lane_of(store: &Path, base: &Path) -> Option<String> {
    let parts: Vec<String> = base.strip_prefix(store).ok()?.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
    (parts.len() >= 3 && parts[..2].join("/") == word("laneDirectory")).then(|| parts[2].clone())
}

/// 🪓️ Collects the stale unit hashes below every base of the store `u_root/..`: a lane in use or held for a restart, a profile a compiler holds and a unit a running compiler locks stay; the rest follows [`plan`]. Cancellation and progress are served between units.
pub fn reclaim(u_root: &Path, options: &Options<'_>) -> Report {
    let store = u_root.parent().unwrap_or(u_root);
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    let (mut visited, mut named) = (HashSet::new(), HashSet::new());
    let busy_lanes: HashSet<String> = lanes::read_pool(u_root, options.now_ms).into_iter().filter(|lane| lane.claimed || lane.held).map(|lane| lane.id).collect();
    for base in words("bases").into_iter().flat_map(|pattern| expand(store, pattern)) {
        if !visited.insert(base.clone()) { continue; }
        let id = lane_of(store, &base);
        if let Some(id) = id.as_deref().filter(|id| busy_lanes.contains(*id)) {
            if named.insert(id.to_owned()) { report.held_names.push(format!("lane {id}")); }
            let excluded = if base.strip_prefix(store).is_ok_and(|rest| rest.components().count() == 3) { words("excludedLaneChildren") } else { Vec::new() };
            for profile in profiles(&base, &excluded) { sweep_sessions(&mut report, &profile, Some(id), &base, options); }
            continue;
        }
        let start = id.as_deref().and_then(|id| lanes::read_builds(u_root, id).first().copied());
        let excluded = if id.is_some() && base.strip_prefix(store).is_ok_and(|rest| rest.components().count() == 3) { words("excludedLaneChildren") } else { Vec::new() };
        for profile in profiles(&base, &excluded) {
            if (options.cancelled)() { report.cancelled = true; return report; }
            let guards: Vec<Grip> = words("compilerLocks").into_iter().map(|name| grip(&profile.join(name))).collect();
            let busy = guards.iter().any(|guard| matches!(guard, Grip::Held));
            sweep_sessions(&mut report, &profile, id.as_deref(), &base, options);
            let units = profile_units(&profile);
            let plan = plan(&Input { now_ms: options.now_ms, age_guard_ms: number("ageGuardMilliseconds"), build_start_ms: start, units });
            report.kept += plan.keep.len();
            if busy { report.held += plan.remove.len(); report.held_names.push(format!("profile {}", profile.display())); continue; }
            let total = plan.remove.len();
            for (done, (path, _)) in plan.remove.iter().enumerate() {
                if (options.cancelled)() { report.cancelled = true; return report; }
                (options.progress)(done, total, path);
                let unit = Path::new(path);
                let lock = grip(&unit.join(word("lockName")));
                if matches!(lock, Grip::Held) { report.held += 1; continue; }
                let hash = unit.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                let extra = siblings(&profile, &hash);
                let bytes = allocated(unit) + extra.iter().map(|path| allocated(path)).sum::<u64>();
                if !options.dry_run {
                    if cfg!(windows) { drop(lock); }
                    if std::fs::remove_dir_all(unit).is_err() { report.held += 1; continue; }
                    for path in extra { let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) }; }
                }
                report.removed += 1;
                report.freed_bytes += bytes;
                let row = report.lanes.entry(id.clone().unwrap_or_else(|| base.display().to_string())).or_default();
                row.0 += 1;
                row.1 += bytes;
            }
            if !options.dry_run { for crate_dir in subdirectories(&profile.join(word("directory"))) { let _ = std::fs::remove_dir(crate_dir); } }
        }
    }
    report
}

/// 🧵️ Plans the lanes that go whole: neither in use nor held for a restart and idle for `idle_ms` since their last use, oldest first. Pure and deterministic.
pub fn plan_idle_lanes(pool: &[lanes::PoolLane], now_ms: u64, idle_ms: u64) -> Vec<String> {
    let mut idle: Vec<&lanes::PoolLane> = pool.iter().filter(|lane| !lane.claimed && !lane.held && now_ms.saturating_sub(lane.last_used_ms) >= idle_ms).collect();
    idle.sort_by(|left, right| left.last_used_ms.cmp(&right.last_used_ms).then_with(|| left.id.cmp(&right.id)));
    idle.into_iter().map(|lane| lane.id.clone()).collect()
}

/// 🛡️ Whether a compiler holds a lock of one of the profiles of lane `id`.
fn compiler_active(store: &Path, id: &str) -> bool {
    lane_profiles(store, id).iter().any(|profile| words("compilerLocks").into_iter().any(|name| matches!(grip(&profile.join(name)), Grip::Held)))
}

fn lane_profiles(store: &Path, id: &str) -> Vec<PathBuf> {
    words("bases").into_iter().filter(|pattern| pattern.starts_with(word("laneDirectory"))).flat_map(|pattern| expand(store, &pattern.replacen('*', id, 1))).flat_map(|base| {
        let excluded = if base.strip_prefix(store).is_ok_and(|rest| rest.components().count() == 3) { words("excludedLaneChildren") } else { Vec::new() };
        profiles(&base, &excluded)
    }).collect()
}

/// 🛡️ Whether a build may still be using a lane that no marker names: a compiler holds a lock of one of its profiles, or something in a profile (its build, dependency, fingerprint or incremental directory) changed within the idle window; checked again under the lane claim right before the removal.
fn lane_in_use(store: &Path, id: &str, now_ms: u64, idle_ms: u64) -> bool {
    compiler_active(store, id) || lane_profiles(store, id).iter().any(|profile| [word("directory"), "deps", ".fingerprint", word("incrementalDirectory")].into_iter().chain([""]).any(|child| now_ms.saturating_sub(modified_ms(&profile.join(child))) < idle_ms))
}

/// 🧵️ Removes the lanes [`plan_idle_lanes`] names, oldest first, until `free()` reaches `gate`. A lane goes only under its own exclusive lane claim (one non-blocking try, skipped when held), with its live markers and restart hold checked and its idleness (last use, compiler locks, recent changes in its profiles) checked again under that claim; the modification time alone never removes a lane. Cancellation is served between lanes.
pub fn reclaim_idle_lanes(u_root: &Path, gate: u64, free: &mut dyn FnMut() -> u64, options: &Options<'_>) -> Report {
    let store = u_root.parent().unwrap_or(u_root);
    let idle_ms = number("idleLaneMilliseconds");
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    let pool = lanes::read_pool(u_root, options.now_ms);
    let sizes: HashMap<String, u64> = pool.iter().map(|lane| (lane.id.clone(), lane.bytes.unwrap_or(0))).collect();
    for id in plan_idle_lanes(&pool, options.now_ms, idle_ms) {
        if (options.cancelled)() { report.cancelled = true; return report; }
        if !options.dry_run && free() >= gate { break; }
        let idle = || options.now_ms.saturating_sub(lanes::lane_used_ms(u_root, &id)) >= idle_ms && !lane_in_use(store, &id, options.now_ms, idle_ms);
        let removable = if options.dry_run { idle() } else { lanes::remove_idle_lane_if(u_root, &id, options.now_ms, &idle) };
        if !removable { report.held += 1; report.held_names.push(format!("lane {id}")); continue; }
        let bytes = sizes.get(&id).copied().unwrap_or(0);
        report.freed_bytes += bytes;
        report.lanes.insert(id, (0, bytes));
    }
    report
}

/// 💬️ The line of an idle lane removal in `en`, `de` or both.
pub fn render_lanes(report: &Report, language: &str) -> String {
    say("lanes", language, &[("area", area().to_owned()), ("lanes", report.lanes.len().to_string()), ("minutes", (number("idleLaneMilliseconds") / 60_000).to_string()), ("names", report.lanes.keys().cloned().collect::<Vec<_>>().join(", ")), ("freed", size(report.freed_bytes))])
}

/// 🫀️ One running holder of a lane; `started_ms` is `None` when nothing is known of its start, which keeps every file of the lane.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporaryHolder { pub started_ms: Option<u64> }

/// 📄️ One file below a lane's compiler temporaries.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporaryFile { pub path: String, pub bytes: u64, pub mtime_ms: u64 }

/// 🧵️ One lane with its running holders and its temporary files.
#[derive(Debug, Clone, Deserialize)]
pub struct TemporaryLane { pub id: String, pub holders: Vec<TemporaryHolder>, pub files: Vec<TemporaryFile> }

/// 📋️ The measured state the pure temporaries planner decides on; `pressure` (default true) says whether the idle and holder rules apply besides the stale age.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporaryInput { pub now_ms: u64, pub pressure: Option<bool>, pub lanes: Vec<TemporaryLane> }

/// 🗑️ One planned temporary file removal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TemporaryRemoval { pub lane: String, pub path: String, pub bytes: u64 }

/// 🕰️ The modification time below which a file of a lane is garbage, `None` when nothing of the lane is: a holder of unknown start keeps everything; otherwise a file untouched for the stale age is garbage whatever runs, and under pressure also the files older than the grace before the oldest holder's start (the idle age without a holder).
pub fn temporaries_cutoff(holders: &[Option<u64>], now_ms: u64, pressure: bool) -> Option<i128> {
    if holders.iter().any(Option::is_none) { return None; }
    let stale = i128::from(now_ms) - i128::from(number("temporariesStaleMilliseconds"));
    let starts: Vec<u64> = holders.iter().flatten().copied().collect();
    let base = starts.iter().min().map_or(i128::from(now_ms) - i128::from(number("temporariesIdleMilliseconds")), |start| i128::from(*start) - i128::from(number("temporariesGraceMilliseconds")));
    Some(if pressure { stale.max(base) } else { stale })
}

/// 🧮️ Plans which temporary files go: the files older than the cutoff of their lane, lanes and paths in byte order. Pure and deterministic.
pub fn plan_temporaries(input: &TemporaryInput) -> Vec<TemporaryRemoval> {
    let mut lanes: Vec<&TemporaryLane> = input.lanes.iter().collect();
    lanes.sort_by(|left, right| left.id.cmp(&right.id));
    lanes.into_iter().flat_map(|lane| {
        let starts: Vec<Option<u64>> = lane.holders.iter().map(|holder| holder.started_ms).collect();
        let cutoff = temporaries_cutoff(&starts, input.now_ms, input.pressure.unwrap_or(true));
        let mut files: Vec<&TemporaryFile> = lane.files.iter().filter(|file| cutoff.is_some_and(|cutoff| i128::from(file.mtime_ms) < cutoff)).collect();
        files.sort_by(|left, right| left.path.cmp(&right.path));
        files.into_iter().map(|file| TemporaryRemoval { lane: lane.id.clone(), path: file.path.clone(), bytes: file.bytes }).collect::<Vec<_>>()
    }).collect()
}

fn temporary_files(directory: &Path) -> Vec<TemporaryFile> {
    let mut files = Vec::new();
    let mut stack = vec![directory.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            let Ok(facts) = std::fs::symlink_metadata(&path) else { continue };
            if facts.is_dir() { stack.push(path); continue; }
            #[cfg(unix)]
            let bytes = { use std::os::unix::fs::MetadataExt; facts.blocks() * 512 / facts.nlink().max(1) };
            #[cfg(not(unix))]
            let bytes = facts.len();
            let mtime_ms = facts.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis() as u64);
            files.push(TemporaryFile { path: path.to_string_lossy().into_owned(), bytes, mtime_ms });
        }
    }
    files
}

fn prune_removed_parents(root: &Path, removed: &[PathBuf]) {
    let mut directories = Vec::new();
    for file in removed {
        if !file.starts_with(root) { continue; }
        let mut parent = file.parent();
        while let Some(directory) = parent {
            if directory == root || !directory.starts_with(root) { break; }
            directories.push(directory.to_path_buf());
            parent = directory.parent();
        }
    }
    directories.sort_by(|left, right| right.components().count().cmp(&left.components().count()).then_with(|| left.cmp(right)));
    directories.dedup();
    for directory in directories { let _ = std::fs::remove_dir(directory); }
}

/// 🧹️ Collects the compiler temporaries and the test scratch (`CARGO_TARGET_TMPDIR`, which test binaries fill and a killed run never empties) of every lane of the cache root `u_root`, the reserved test lane included: the holders and the compilers of a lane are read again before every batch of files and each file is checked against them right before its removal, so a compiler that starts meanwhile keeps its files; a vanished file is fine. Without `pressure` only the files untouched for the stale age go. Removal stops once `enough()` says the volume has what was needed. Cancellation and progress are served between batches of 256 files.
pub fn reclaim_temporaries(u_root: &Path, pressure: bool, enough: &dyn Fn() -> bool, options: &Options<'_>) -> Report {
    let store = u_root.parent().unwrap_or(u_root);
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    let measured: Vec<(lanes::LanePaths, TemporaryLane)> = lanes::lane_ids(u_root).into_iter().filter_map(|id| {
        let paths = lanes::lane_paths(u_root, &id)?;
        let mut holders: Vec<TemporaryHolder> = lanes::holder_starts(&paths).into_iter().map(|started_ms| TemporaryHolder { started_ms }).collect();
        if compiler_active(store, &id) { holders.push(TemporaryHolder { started_ms: None }); }
        let mut files = temporary_files(&paths.temporaries);
        files.extend(temporary_files(&paths.target.join(word("testScratchDirectory"))));
        Some((paths, TemporaryLane { id, holders, files }))
    }).collect();
    report.live_lanes = measured.iter().filter(|(_, lane)| !lane.holders.is_empty()).count();
    let plan = plan_temporaries(&TemporaryInput { now_ms: options.now_ms, pressure: Some(pressure), lanes: measured.iter().map(|(_, lane)| lane.clone()).collect() });
    let (total, mut done) = (plan.len(), 0usize);
    for (paths, lane) in &measured {
        let rows: Vec<&TemporaryRemoval> = plan.iter().filter(|row| row.lane == lane.id).collect();
        if rows.is_empty() { continue; }
        let mut gained = (0usize, 0u64);
        let mut removed = Vec::new();
        for batch in rows.chunks(number("temporariesBatchFiles") as usize) {
            if (options.cancelled)() { report.cancelled = true; break; }
            if !options.dry_run && done > 0 && enough() { break; }
            if options.dry_run { gained.0 += batch.len(); gained.1 += batch.iter().map(|row| row.bytes).sum::<u64>(); done += batch.len(); continue; }
            let mut holders = lanes::holder_starts(paths);
            if compiler_active(store, &lane.id) { holders.push(None); }
            let cutoff = temporaries_cutoff(&holders, options.now_ms, pressure);
            for row in batch {
                let fresh = std::fs::symlink_metadata(&row.path).ok().and_then(|facts| facts.modified().ok()).and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map(|elapsed| elapsed.as_millis() as i128);
                if !matches!((fresh, cutoff), (Some(fresh), Some(cutoff)) if fresh < cutoff) { continue; }
                if std::fs::remove_file(&row.path).is_ok() { gained.0 += 1; gained.1 += row.bytes; removed.push(PathBuf::from(&row.path)); }
            }
            done += batch.len();
            (options.progress)(done, total, &lane.id);
        }
        report.files += gained.0;
        report.freed_bytes += gained.1;
        if gained.0 > 0 {
            report.lanes.insert(lane.id.clone(), (gained.0, gained.1));
            if !options.dry_run && lanes::holder_starts(paths).is_empty() && !compiler_active(store, &lane.id) {
                prune_removed_parents(&paths.temporaries, &removed);
                prune_removed_parents(&paths.target.join(word("testScratchDirectory")), &removed);
            }
        }
        if report.cancelled { break; }
    }
    report
}

/// 💬️ The line of a compiler temporaries collection in `en`, `de` or both.
pub fn render_temporaries(report: &Report, language: &str) -> String {
    say(if report.dry_run { "temporariesPlanned" } else { "temporaries" }, language, &[("area", area().to_owned()), ("files", report.files.to_string()), ("lanes", report.lanes.len().to_string()), ("freed", size(report.freed_bytes)), ("live", report.live_lanes.to_string())])
}

/// 🪙️ One unit as the budget planner sees it: its bytes with siblings, last use, whether a compiler locks it and whether it is the newest variant of its crate and kind.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetUnit {
    pub path: String,
    pub used_ms: u64,
    pub bytes: u64,
    pub leased: bool,
    pub newest: bool,
}

/// 📥️ What the budget planner decides on: the clock, the minimum age of a unit that may go, the bytes still to free and the candidates of every idle profile.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetInput {
    pub now_ms: u64,
    pub minimum_age_ms: u64,
    pub need_bytes: u64,
    pub units: Vec<BudgetUnit>,
}

/// 🧮️ Plans the removals that free `need_bytes` once the superseded hashes are gone, least recently used first: units no newer variant of their crate replaces before the newest variants, never a locked unit or one younger than the minimum age; stops as soon as the planned bytes cover the need. Pure and deterministic.
pub fn plan_budget(input: &BudgetInput) -> Vec<String> {
    let mut eligible: Vec<&BudgetUnit> = input.units.iter().filter(|unit| !unit.leased && input.now_ms.saturating_sub(unit.used_ms) >= input.minimum_age_ms).collect();
    eligible.sort_by(|left, right| left.newest.cmp(&right.newest).then_with(|| left.used_ms.cmp(&right.used_ms)).then_with(|| left.path.cmp(&right.path)));
    let mut planned = 0u64;
    let mut gone = Vec::new();
    for unit in eligible {
        if planned >= input.need_bytes { break; }
        planned += unit.bytes;
        gone.push(unit.path.clone());
    }
    gone
}

/// 🪙️ Frees `need_bytes` by the budget rule of [`plan_budget`] across every idle lane: a lane in use or held for a restart, a profile a compiler holds and a unit a running compiler locks stay. Cancellation and progress are served between units.
pub fn reclaim_budget(u_root: &Path, need_bytes: u64, options: &Options<'_>) -> Report {
    let store = u_root.parent().unwrap_or(u_root);
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    if need_bytes == 0 { return report; }
    let (mut visited, mut candidates) = (HashSet::new(), Vec::new());
    let busy_lanes: HashSet<String> = lanes::read_pool(u_root, options.now_ms).into_iter().filter(|lane| lane.claimed || lane.held).map(|lane| lane.id).collect();
    for base in words("bases").into_iter().flat_map(|pattern| expand(store, pattern)) {
        if !visited.insert(base.clone()) { continue; }
        let id = lane_of(store, &base);
        if id.as_deref().is_some_and(|id| busy_lanes.contains(id)) { continue; }
        let excluded = if id.is_some() && base.strip_prefix(store).is_ok_and(|rest| rest.components().count() == 3) { words("excludedLaneChildren") } else { Vec::new() };
        for profile in profiles(&base, &excluded) {
            if words("compilerLocks").into_iter().any(|name| matches!(grip(&profile.join(name)), Grip::Held)) { continue; }
            let units = profile_units(&profile);
            let mut best: HashMap<(&str, &str), &Unit> = HashMap::new();
            for unit in units.iter().filter(|unit| unit.valid) {
                let slot = best.entry((unit.krate.as_str(), unit.kind.as_str())).or_insert(unit);
                if newer(unit, slot) { *slot = unit; }
            }
            for unit in &units {
                let newest = unit.valid && best.get(&(unit.krate.as_str(), unit.kind.as_str())).is_some_and(|top| top.path == unit.path);
                let hash = Path::new(&unit.path).file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                let bytes = allocated(Path::new(&unit.path)) + siblings(&profile, &hash).iter().map(|path| allocated(path)).sum::<u64>();
                candidates.push((BudgetUnit { path: unit.path.clone(), used_ms: unit.used_ms, bytes, leased: unit.leased, newest }, profile.clone(), id.clone().unwrap_or_else(|| base.display().to_string())));
            }
        }
    }
    let plan = plan_budget(&BudgetInput { now_ms: options.now_ms, minimum_age_ms: number("budgetMinimumAgeMilliseconds"), need_bytes, units: candidates.iter().map(|row| row.0.clone()).collect() });
    report.kept = candidates.len().saturating_sub(plan.len());
    let total = plan.len();
    for (done, path) in plan.iter().enumerate() {
        if (options.cancelled)() { report.cancelled = true; return report; }
        if report.freed_bytes >= need_bytes { break; }
        (options.progress)(done, total, path);
        let Some((unit, profile, lane)) = candidates.iter().find(|row| &row.0.path == path) else { continue };
        let unit_path = Path::new(path);
        let lock = grip(&unit_path.join(word("lockName")));
        if matches!(lock, Grip::Held) { report.held += 1; continue; }
        let hash = unit_path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let extra = siblings(profile, &hash);
        if !options.dry_run {
            if cfg!(windows) { drop(lock); }
            if std::fs::remove_dir_all(unit_path).is_err() { report.held += 1; continue; }
            for path in extra { let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) }; }
        }
        report.removed += 1;
        report.freed_bytes += unit.bytes;
        let row = report.lanes.entry(lane.clone()).or_default();
        row.0 += 1;
        row.1 += unit.bytes;
    }
    report
}

/// 💬️ The report in `en`, `de` or both: a line per lane that gave bytes, the held names and the summary.
pub fn render(report: &Report, language: &str) -> String {
    let values = |extra: &[(&'static str, String)]| -> Vec<(&'static str, String)> { let mut all = vec![("area", area().to_owned()), ("units", report.removed.to_string()), ("sessions", report.sessions.to_string()), ("lanes", report.lanes.len().to_string()), ("freed", size(report.freed_bytes)), ("kept", report.kept.to_string()), ("held", report.held.to_string())]; all.extend(extra.iter().cloned()); all };
    let mut lines: Vec<String> = report.lanes.iter().map(|(lane, (units, bytes))| say("lane", language, &values(&[("lane", lane.clone()), ("units", units.to_string()), ("freed", size(*bytes))]))).collect();
    lines.extend(report.held_names.iter().map(|name| say("held", language, &values(&[("lane", name.clone())]))));
    let key = if report.cancelled { "cancelled" } else if report.removed + report.sessions == 0 { "nothing" } else if report.dry_run { "planned" } else { "applied" };
    lines.push(say(key, language, &values(&[])));
    lines.join("\n")
}

/// 💬️ The line of a budget collection in `en`, `de` or both.
pub fn render_budget(report: &Report, language: &str) -> String {
    say("budget", language, &[("area", area().to_owned()), ("units", report.removed.to_string()), ("freed", size(report.freed_bytes)), ("kept", report.kept.to_string()), ("held", report.held.to_string())])
}

/// 💽️ The free bytes of the volume that holds the store `u_root`, unbounded when it cannot be read.
pub fn free_bytes(u_root: &Path) -> u64 { lanes::volume_bytes(u_root).map_or(u64::MAX, |(_, free)| free) }

/// 🧺️ What one native collection of the area did, stage by stage; `budget` is absent unless a volume was needed.
#[derive(Debug, Default, Clone)]
pub struct Collection { pub temporaries: Report, pub hashes: Report, pub budget: Option<Report>, pub runs: Option<Report>, pub targets: Report, pub lanes: Option<apply::Sweep>, pub rates: fill::Rates, pub free_bytes: u64 }

/// 🧰️ Collects the whole area ([`stages`]) and, when it removes, records one fill sample of the volume so that the report shows how fast the image fills.
pub fn collect(u_root: &Path, need_bytes: u64, capacity_bytes: u64, options: &Options<'_>) -> Collection {
    let start = free_bytes(u_root);
    let mut collection = stages(u_root, need_bytes, options);
    let stopped = collection.temporaries.cancelled || collection.hashes.cancelled || collection.budget.as_ref().is_some_and(|report| report.cancelled) || (options.cancelled)();
    if !stopped {
        let gained = if options.dry_run { collected_bytes(&collection) } else { free_bytes(u_root).saturating_sub(start) };
        let progress = |done: usize, total: usize| (options.progress)(done, total, "lanes");
        collection.lanes = Some(apply::sweep(u_root, capacity_bytes, need_bytes.saturating_sub(gained), options.now_ms, options.dry_run, options.cancelled, &progress));
    }
    if !options.dry_run { fill::sample(u_root, false); }
    collection.free_bytes = free_bytes(u_root);
    collection.rates = fill::rates(&fill::read(u_root), lanes::now_ms());
    collection
}

/// 🧰️ The stages of the collection in the order of the ladder: the compiler temporaries (under the pressure rules only when `need_bytes` asks for a volume), the stale unit hashes with the idle incremental sessions, then, only when `need_bytes` is above zero and the stages before it left it unmet, the budget collection of the least recently used units. A cancelled stage ends the collection.
pub fn stages(u_root: &Path, need_bytes: u64, options: &Options<'_>) -> Collection {
    let start = free_bytes(u_root);
    let gained = |reports: &[&Report]| if options.dry_run { reports.iter().map(|report| report.freed_bytes).sum() } else { free_bytes(u_root).saturating_sub(start) };
    let temporaries = reclaim_temporaries(u_root, need_bytes > 0, &|| need_bytes > 0 && gained(&[]) >= need_bytes, options);
    if temporaries.cancelled { return Collection { temporaries, ..Collection::default() }; }
    let hashes = reclaim(u_root, options);
    if hashes.cancelled || need_bytes == 0 { return Collection { temporaries, hashes, ..Collection::default() }; }
    let left = need_bytes.saturating_sub(gained(&[&temporaries, &hashes]));
    let budget = (left > 0).then(|| reclaim_budget(u_root, left, options));
    if budget.as_ref().is_some_and(|report| report.cancelled) { return Collection { temporaries, hashes, budget, ..Collection::default() }; }
    let store = u_root.parent().unwrap_or(u_root);
    let left = need_bytes.saturating_sub(gained(&[&temporaries, &hashes]));
    let compiling = words("bases").into_iter().flat_map(|pattern| expand(store, pattern)).any(|base| profiles(&base, &[]).iter().any(|profile| words("compilerLocks").into_iter().any(|name| held(&profile.join(name)))));
    let runs = (!compiling).then(|| runs::reclaim(store, left, &|| free_bytes(u_root).saturating_sub(start) >= need_bytes, options));
    let targets = targets::reclaim(store, left, &|| free_bytes(u_root).saturating_sub(start) >= need_bytes, options);
    Collection { temporaries, hashes, budget, runs, targets, ..Collection::default() }
}

/// 🔢️ The bytes a collection freed (or, in a dry run, would free) over all its stages.
pub fn collected_bytes(collection: &Collection) -> u64 { collection.temporaries.freed_bytes + collection.hashes.freed_bytes + collection.budget.as_ref().map_or(0, |report| report.freed_bytes) + collection.runs.as_ref().map_or(0, |report| report.freed_bytes) + collection.targets.freed_bytes }

/// 🔢️ The machine-readable last line of a `--bytes` collection: the schema's `bytesPrefix` and the freed bytes.
pub fn bytes_line(collection: &Collection) -> String { format!("{}{}", word("bytesPrefix"), collected_bytes(collection)) }

/// 💬️ The line of a lane collection in `en`, `de` or both.
pub fn render_sweep(sweep: &apply::Sweep, dry_run: bool, language: &str) -> String {
    let (lanes, incremental) = if dry_run { (sweep.plan.remove_lanes.len() as u64, sweep.plan.remove_incremental.len() as u64) } else { (sweep.applied.lanes, sweep.applied.incremental) };
    say(if dry_run { "sweepPlanned" } else { "sweep" }, language, &[("area", area().to_owned()), ("lanes", lanes.to_string()), ("incremental", incremental.to_string()), ("total", sweep.lanes.to_string()), ("memos", sweep.admissions.removed.to_string()), ("freed", size(sweep.admissions.freed_bytes))])
}

/// 💬️ Every line of a [`Collection`] in `en`, `de` or both.
pub fn render_collection(collection: &Collection, language: &str) -> String {
    let mut lines = vec![render_temporaries(&collection.temporaries, language), render(&collection.hashes, language)];
    lines.extend(collection.budget.iter().map(|report| render_budget(report, language)));
    lines.extend(collection.runs.iter().map(|report| runs::render(report, language)));
    lines.push(targets::render(&collection.targets, language));
    lines.extend(collection.lanes.iter().map(|sweep| render_sweep(sweep, collection.hashes.dry_run, language)));
    lines.push(fill::report(&collection.rates, collection.free_bytes, language));
    lines.join("\n")
}

/// 🧷️ The `repo cache gc` request this area answers: `reclaim_bytes` (`--reclaim`) is the volume the caller needs freed, which also turns on the pressure rules and the budget collection; `store` (`--store`) names the `u` root to collect instead of the repository's own; `bytes` (`--bytes`) appends the machine-readable [`bytes_line`]; `only` when it is the single selected area, none when `--area` selects others, an error when it is mixed with others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request { pub dry_run: bool, pub only: bool, pub reclaim_bytes: Option<u64>, pub capacity_bytes: u64, pub bytes: bool, pub store: Option<String>, pub request: bool, pub sample: bool, pub lease: bool, pub watch: bool }

/// 🔍️ Claims `gc` arguments: no `--area` is the whole collection (this area first, the others follow), `--area=cargo-unit-hashes` alone is this area, a mix is refused, other areas are not ours.
pub fn parse(arguments: &[String]) -> Option<Result<Request, ()>> {
    if arguments.first()?.as_str() == policy()["lease"]["operation"].as_str().expect("lease operation") {
        let mut store = None;
        let mut language = None;
        for argument in &arguments[1..] {
            if let Some(value) = argument.strip_prefix("--store=").filter(|value| !value.is_empty()) {
                if store.replace(value.to_owned()).is_some() { return Some(Err(())); }
            } else if let Some(value) = argument.strip_prefix("--language=").filter(|value| matches!(*value, "en" | "de")) {
                if language.replace(value).is_some() { return Some(Err(())); }
            } else { return Some(Err(())); }
        }
        return Some(if store.is_some() && language.is_some() { Ok(Request { dry_run: false, only: true, reclaim_bytes: None, capacity_bytes: 0, bytes: false, store, request: false, sample: false, lease: true, watch: false }) } else { Err(()) });
    }
    if arguments.first()?.as_str() != "gc" { return None; }
    if arguments.iter().any(|word| word == policy()["lease"]["flag"].as_str().expect("lease flag") || word.starts_with("--lease=")) { return Some(Err(())); }
    if arguments.iter().any(|word| matches!(word.as_str(), "-h" | "--help")) { return None; }
    let (mut dry_run, mut selected, mut reclaim_bytes, mut capacity_bytes, mut bytes, mut store, mut sample, mut request, lease, mut watching) = (false, Vec::new(), None, 0u64, false, None, false, false, false, false);
    let mut rest = arguments[1..].iter();
    while let Some(argument) = rest.next() {
        if argument == "--" { break; }
        if argument == "--dry-run" { dry_run = true; }
        if argument == "--bytes" { bytes = true; }
        if argument == "--sample" { sample = true; }
        if argument == "--request" { request = true; }
        if argument == "--watch" { watching = true; }
        let named = if argument == "--store" { rest.next().map(String::as_str) } else { argument.strip_prefix("--store=") };
        if let Some(path) = named { store = Some(path.to_owned()); continue; }
        let reclaim = if argument == "--reclaim" { rest.next().map(String::as_str) } else { argument.strip_prefix("--reclaim=") };
        if let Some(bytes) = reclaim.and_then(|value| value.parse::<u64>().ok()) { reclaim_bytes = Some(bytes); continue; }
        let capacity = argument.strip_prefix("--capacity=");
        if let Some(bytes) = capacity.and_then(|value| value.parse::<u64>().ok()) { capacity_bytes = bytes; continue; }
        let value = if argument == "--area" { rest.next().map(String::as_str) } else { argument.strip_prefix("--area=") };
        if let Some(value) = value { selected.extend(value.split(',').map(str::to_owned)); }
    }
    if selected.is_empty() { return Some(Ok(Request { dry_run, only: false, reclaim_bytes, capacity_bytes, bytes, store, request, sample, lease, watch: watching })); }
    if !selected.iter().any(|name| name == area()) { return None; }
    Some(if selected.len() == 1 { Ok(Request { dry_run, only: true, reclaim_bytes, capacity_bytes, bytes, store, request, sample, lease, watch: watching }) } else { Err(()) })
}

/// 🪜️ Runs the reclaim stages in order until `free()` reaches `gate`: after each stage `say` receives its bilingual line with what it freed. Answers whether the gate is met. A stage that frees nothing never stops the next.
pub fn ladder(gate: u64, free: &mut dyn FnMut() -> u64, stages: &mut [(&'static str, &mut dyn FnMut())], say_line: &mut dyn FnMut(String)) -> bool {
    if gate == u64::MAX { say_line(say("invalidGate", "both", &[])); return false; }
    if free() >= gate { return true; }
    for (id, run) in stages.iter_mut() {
        let before = free();
        run();
        let now = free();
        say_line(say("stage", "both", &[("stage", stage_name(id, "both")), ("freed", size(now.saturating_sub(before))), ("free", size(now)), ("gate", size(gate))]));
        if now >= gate { return true; }
    }
    false
}
