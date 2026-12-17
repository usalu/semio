//! 🏜️ Whole target directories of idle lanes: when space is needed and the cheaper stages did not give it, the `build`, `deps`, `.fingerprint` and `incremental` directories of every profile no live process holds go, least recently used first. The reserved default lane is covered too, because no pool trim ever retires it.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🐍️idle_targets.py

use super::{allocated, grip, lane_profiles, modified_ms, policy, profile_units, Grip, Options, Report};
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_unit_hashes_policy::{area, number, say, size, words};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// 🏜️ One profile of a lane as the planner sees it: its allocated bytes, when anything in it last changed and whether a live process holds its lane or a compiler its locks.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub path: String,
    pub lane: String,
    pub bytes: u64,
    pub used_ms: u64,
    pub busy: bool,
}

/// 📥️ The clock, the idle time a profile needs, the bytes still needed and the profiles.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub now_ms: u64,
    pub idle_ms: u64,
    pub need_bytes: u64,
    pub targets: Vec<Target>,
}

/// 🧮️ Plans which profiles go: never a busy one or one changed within the idle time, least recently used first, until the planned bytes cover the need (nothing without a need). Pure and deterministic; the Python oracle of the tests agrees.
pub fn plan(input: &Input) -> Vec<String> {
    let mut eligible: Vec<&Target> = input.targets.iter().filter(|row| !row.busy && input.now_ms.saturating_sub(row.used_ms) >= input.idle_ms).collect();
    eligible.sort_by(|left, right| left.used_ms.cmp(&right.used_ms).then_with(|| left.path.cmp(&right.path)));
    let mut planned = 0u64;
    let mut gone = Vec::new();
    for row in eligible {
        if planned >= input.need_bytes { break; }
        planned += row.bytes;
        gone.push(row.path.clone());
    }
    gone
}

fn directories() -> Vec<String> { words("idleTargetDirectories").into_iter().map(str::to_owned).collect() }

fn compiling(profile: &Path) -> bool {
    words("compilerLocks").into_iter().any(|name| matches!(grip(&profile.join(name)), Grip::Held)) || profile_units(profile).iter().any(|unit| unit.leased)
}

fn used_ms(profile: &Path) -> u64 { directories().iter().map(|name| modified_ms(&profile.join(name))).chain([modified_ms(profile)]).max().unwrap_or(0) }

fn lane_busy(u_root: &Path, id: &str, pool_busy: &HashSet<String>) -> bool {
    pool_busy.contains(id) || lanes::lane_paths(u_root, id).map_or(true, |paths| lanes::lane_live(&paths))
}

fn lane_held(u_root: &Path, id: &str, now_ms: u64) -> bool {
    lanes::lane_paths(u_root, id).map_or(true, |paths| lanes::lane_live(&paths)) || lanes::read_lane(u_root, id).and_then(|row| row.hold_until_ms).is_some_and(|until| until > now_ms)
}

/// 👁️ When anything in each profile of every lane last changed, read before any other stage of a collection runs: the stages before this one remove units and so touch the very directories whose idleness decides here.
pub fn observe(u_root: &Path) -> HashMap<String, u64> {
    let store = u_root.parent().unwrap_or(u_root);
    lanes::lane_ids(u_root).into_iter().flat_map(|id| lane_profiles(store, &id)).map(|profile| (profile.to_string_lossy().into_owned(), used_ms(&profile))).collect()
}

fn targets(u_root: &Path, now_ms: u64, observed: Option<&HashMap<String, u64>>) -> Vec<(Target, PathBuf)> {
    let store = u_root.parent().unwrap_or(u_root);
    let pool_busy: HashSet<String> = lanes::read_pool(u_root, now_ms).into_iter().filter(|lane| lane.claimed || lane.held).map(|lane| lane.id).collect();
    let mut found = Vec::new();
    for id in lanes::lane_ids(u_root) {
        let busy_lane = lane_busy(u_root, &id, &pool_busy);
        for profile in lane_profiles(store, &id) {
            let bytes = directories().iter().map(|name| allocated(&profile.join(name))).sum();
            if bytes == 0 { continue; }
            found.push((Target { path: profile.to_string_lossy().into_owned(), lane: id.clone(), bytes, used_ms: observed.and_then(|rows| rows.get(profile.to_string_lossy().as_ref()).copied()).unwrap_or_else(|| used_ms(&profile)), busy: busy_lane || compiling(&profile) }, profile));
        }
    }
    found
}

/// 🏜️ Frees `need_bytes` by the rule of [`plan`]. Each profile goes under the collection claim of its lane with the lane's liveness, the compiler locks and the idle time checked again, so a build that starts meanwhile keeps its files. `freed_bytes` is what was removed or, in a dry run, planned. Cancellation and progress are served between profiles.
pub fn reclaim(u_root: &Path, need_bytes: u64, options: &Options<'_>) -> Report { reclaim_observed(u_root, need_bytes, options, None) }

/// 🏜️ [`reclaim`] judging idleness by an earlier [`observe`] instead of the directories as the stages before it left them.
pub fn reclaim_observed(u_root: &Path, need_bytes: u64, options: &Options<'_>, observed: Option<&HashMap<String, u64>>) -> Report {
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    if need_bytes == 0 { return report; }
    let measured = targets(u_root, options.now_ms, observed);
    report.live_lanes = measured.iter().filter(|(row, _)| row.busy).map(|(row, _)| row.lane.as_str()).collect::<HashSet<_>>().len();
    let idle_ms = number("idleLaneMilliseconds");
    let gone = plan(&Input { now_ms: options.now_ms, idle_ms, need_bytes, targets: measured.iter().map(|(row, _)| row.clone()).collect() });
    report.kept = measured.len().saturating_sub(gone.len());
    let (total, by_path): (usize, HashMap<&str, &(Target, PathBuf)>) = (gone.len(), measured.iter().map(|row| (row.0.path.as_str(), row)).collect());
    for (done, path) in gone.iter().enumerate() {
        if (options.cancelled)() { report.cancelled = true; return report; }
        let Some((row, profile)) = by_path.get(path.as_str()).copied() else { continue };
        (options.progress)(done, total, path);
        if !options.dry_run {
            let Some(claim) = lanes::try_claim(&u_root.join(policy()["apply"]["locksDirectory"].as_str().expect("locks directory")), &format!("lane-{}", row.lane), None) else { report.held += 1; continue; };
            let still = !lane_held(u_root, &row.lane, options.now_ms) && !compiling(profile) && options.now_ms.saturating_sub(row.used_ms) >= idle_ms;
            if still { for name in directories() { let _ = std::fs::remove_dir_all(profile.join(name)); } }
            claim.release();
            if !still { report.held += 1; continue; }
        }
        report.removed += 1;
        report.freed_bytes += row.bytes;
        let entry = report.lanes.entry(row.lane.clone()).or_default();
        entry.0 += 1;
        entry.1 += row.bytes;
    }
    report
}

/// 💬️ The line of an idle target collection in `en`, `de` or both.
pub fn render(report: &Report, language: &str) -> String {
    say(if report.dry_run { "idleTargetsPlanned" } else { "idleTargets" }, language, &[("area", area().to_owned()), ("profiles", report.removed.to_string()), ("lanes", report.lanes.len().to_string()), ("names", report.lanes.keys().cloned().collect::<Vec<_>>().join(", ")), ("freed", size(report.freed_bytes)), ("kept", report.kept.to_string()), ("held", report.held.to_string()), ("minutes", (number("idleLaneMilliseconds") / 60_000).to_string())])
}
