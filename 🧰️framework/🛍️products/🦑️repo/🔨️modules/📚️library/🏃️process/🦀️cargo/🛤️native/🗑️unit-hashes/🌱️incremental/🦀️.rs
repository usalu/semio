//! 🌱️ Cargo incremental sessions bounded per lane: a lane's sessions never exceed its budget (least recently used go first, even in a lane a compiler holds, because every session is guarded by its own rustc lock) and, under space pressure, the sessions of lanes no live process holds go before anything larger does.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🐍️incremental.py
//! @see https://doc.rust-lang.org/cargo/guide/build-cache.html

use super::{allocated, expand, grip, held, lane_of, modified_ms, profiles, session_lock, subdirectories, Grip, Options, Report};
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_unit_hashes_policy::{area, number, say, size, word, words};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// 🌱️ One incremental session as the planner sees it: its lane, allocated bytes, last use, whether a running compiler holds its lock, whether it is still being written (`-working`) and whether a live process holds its lane or profile (`busy`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub path: String,
    pub lane: String,
    pub bytes: u64,
    pub used_ms: u64,
    pub held: bool,
    pub working: bool,
    pub busy: bool,
}

/// 📥️ What the planner decides on: the clock, the minimum age of a session that may go, the budget of one lane, the bytes pressure still needs and the sessions.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub now_ms: u64,
    pub minimum_age_ms: u64,
    pub lane_budget_bytes: u64,
    pub need_bytes: u64,
    pub sessions: Vec<Session>,
}

fn oldest(left: &&Session, right: &&Session) -> std::cmp::Ordering { left.used_ms.cmp(&right.used_ms).then_with(|| left.path.cmp(&right.path)) }

/// 🧮️ Plans which sessions go, least recently used first and never a held, working or young one: of every lane above its budget the oldest until it fits (busy or not), then of the lanes no live process holds the oldest until the planned bytes cover the need. Pure and deterministic; the Python oracle of the tests agrees.
pub fn plan(input: &Input) -> Vec<String> {
    let eligible = |row: &Session| !row.held && !row.working && input.now_ms.saturating_sub(row.used_ms) >= input.minimum_age_ms;
    let mut gone: Vec<&Session> = Vec::new();
    let mut lanes: BTreeMap<&str, Vec<&Session>> = BTreeMap::new();
    for row in &input.sessions { lanes.entry(row.lane.as_str()).or_default().push(row); }
    for rows in lanes.values_mut() {
        let mut total: u64 = rows.iter().map(|row| row.bytes).sum();
        rows.sort_by(oldest);
        for row in rows.iter().filter(|row| eligible(row)) {
            if total <= input.lane_budget_bytes { break; }
            total -= row.bytes;
            gone.push(row);
        }
    }
    let mut planned: u64 = gone.iter().map(|row| row.bytes).sum();
    let taken: HashSet<&str> = gone.iter().map(|row| row.path.as_str()).collect();
    let mut rest: Vec<&Session> = input.sessions.iter().filter(|row| !row.busy && eligible(row) && !taken.contains(row.path.as_str())).collect();
    rest.sort_by(oldest);
    gone.sort_by(oldest);
    let mut pressure = Vec::new();
    for row in rest {
        if planned >= input.need_bytes { break; }
        planned += row.bytes;
        pressure.push(row);
    }
    gone.into_iter().chain(pressure).map(|row| row.path.clone()).collect()
}

fn sessions(u_root: &Path, now_ms: u64) -> Vec<(Session, PathBuf)> {
    let store = u_root.parent().unwrap_or(u_root);
    let busy_lanes: HashSet<String> = lanes::read_pool(u_root, now_ms).into_iter().filter(|lane| lane.claimed || lane.held).map(|lane| lane.id).collect();
    let (mut visited, mut found) = (HashSet::new(), Vec::new());
    for base in words("bases").into_iter().flat_map(|pattern| expand(store, pattern)) {
        if !visited.insert(base.clone()) { continue; }
        let id = lane_of(store, &base);
        let excluded = if id.is_some() && base.strip_prefix(store).is_ok_and(|rest| rest.components().count() == 3) { words("excludedLaneChildren") } else { Vec::new() };
        let lane = id.clone().unwrap_or_else(|| base.display().to_string());
        for profile in profiles(&base, &excluded) {
            let compiling = words("compilerLocks").into_iter().any(|name| matches!(grip(&profile.join(name)), Grip::Held));
            let busy = compiling || id.as_ref().is_some_and(|id| busy_lanes.contains(id));
            for crate_dir in subdirectories(&profile.join(word("incrementalDirectory"))) {
                for dir in subdirectories(&crate_dir) {
                    let Some(name) = dir.file_name().map(|name| name.to_string_lossy().into_owned()) else { continue };
                    if !name.starts_with(word("sessionPrefix")) { continue; }
                    let lock = session_lock(&crate_dir, &name);
                    let row = Session { path: dir.to_string_lossy().into_owned(), lane: lane.clone(), bytes: allocated(&dir) + allocated(&lock), used_ms: modified_ms(&dir).max(modified_ms(&lock)), held: held(&lock), working: name.ends_with("-working"), busy };
                    found.push((row, lock));
                }
            }
        }
    }
    found
}

/// 🌱️ Bounds the incremental sessions of every lane to `incrementalLaneBudgetBytes` and frees `need_bytes` from the lanes no live process holds, by the rule of [`plan`]. Each session goes only while this process holds its rustc lock, which is re-taken right before the removal, so a compiler that starts meanwhile finds it taken and uses another session. `freed_bytes` is what was removed or, in a dry run, planned. Cancellation and progress are served between sessions.
pub fn reclaim(u_root: &Path, need_bytes: u64, options: &Options<'_>) -> Report { reclaim_within(u_root, need_bytes, number("incrementalLaneBudgetBytes"), options) }

/// 🌱️ [`reclaim`] with the lane budget named by the caller.
pub fn reclaim_within(u_root: &Path, need_bytes: u64, lane_budget_bytes: u64, options: &Options<'_>) -> Report {
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    let measured = sessions(u_root, options.now_ms);
    report.live_lanes = measured.iter().filter(|(row, _)| row.busy).map(|(row, _)| row.lane.as_str()).collect::<HashSet<_>>().len();
    let gone = plan(&Input { now_ms: options.now_ms, minimum_age_ms: number("supersededSessionIdleMilliseconds"), lane_budget_bytes, need_bytes, sessions: measured.iter().map(|(row, _)| row.clone()).collect() });
    report.kept = measured.len().saturating_sub(gone.len());
    let (total, by_path): (usize, HashMap<&str, &(Session, PathBuf)>) = (gone.len(), measured.iter().map(|row| (row.0.path.as_str(), row)).collect());
    for (done, path) in gone.iter().enumerate() {
        if (options.cancelled)() { report.cancelled = true; return report; }
        let Some((row, lock)) = by_path.get(path.as_str()).copied() else { continue };
        (options.progress)(done, total, path);
        let taken = grip(lock);
        if matches!(taken, Grip::Held) { report.held += 1; continue; }
        if !options.dry_run {
            if cfg!(windows) { drop(taken); }
            if std::fs::remove_dir_all(&row.path).is_err() { report.held += 1; continue; }
            let _ = std::fs::remove_file(lock);
            if let Some(parent) = Path::new(&row.path).parent() { let _ = std::fs::remove_dir(parent); }
        }
        report.sessions += 1;
        report.freed_bytes += row.bytes;
        let entry = report.lanes.entry(row.lane.clone()).or_default();
        entry.0 += 1;
        entry.1 += row.bytes;
    }
    report
}

/// 💬️ The line of an incremental collection in `en`, `de` or both.
pub fn render(report: &Report, language: &str) -> String {
    say(if report.dry_run { "incrementalPlanned" } else { "incremental" }, language, &[("area", area().to_owned()), ("sessions", report.sessions.to_string()), ("lanes", report.lanes.len().to_string()), ("freed", size(report.freed_bytes)), ("kept", report.kept.to_string()), ("held", report.held.to_string()), ("budget", size(number("incrementalLaneBudgetBytes")))])
}
