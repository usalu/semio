//! 🎯 The stale target collector: the Cargo target directories tickets left in the store (`.ticket-<id>/<name>`).
//! @see ../🧬️schema/🔣️.json

use super::{allocated, grip, modified_ms, policy, say, size, Grip, Options, Report};
use serde::Deserialize;
use std::path::{Path, PathBuf};

fn rule(name: &str) -> &'static serde_json::Value { &policy()["targets"][name] }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("targets policy number") }
fn list(name: &str) -> Vec<&'static str> { rule(name).as_array().expect("targets policy list").iter().filter_map(|item| item.as_str()).collect() }

/// 🎯️ One target directory: allocated bytes (zero while held or young), last build write and whether a running compiler holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target { pub path: String, pub bytes: u64, pub last_used_ms: u64, pub held: bool }

/// 📋️ What the pure planner decides on: the bytes still to free, the clock and the targets found.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input { pub need_bytes: u64, pub now_ms: u64, pub targets: Vec<Target> }

/// 🧮️ Plans the removals, least recently used first: only an unheld target unused for `idleMilliseconds`, and only while the need is not freed. Pure and deterministic.
pub fn plan(input: &Input) -> Vec<(String, u64)> {
    let mut ordered: Vec<&Target> = input.targets.iter().collect();
    ordered.sort_by(|left, right| left.last_used_ms.cmp(&right.last_used_ms).then_with(|| left.path.cmp(&right.path)));
    let (mut freed, mut out) = (0u64, Vec::new());
    for target in ordered {
        if freed >= input.need_bytes { break; }
        if target.held || input.now_ms.saturating_sub(target.last_used_ms) < number("idleMilliseconds") { continue; }
        out.push((target.path.clone(), target.bytes));
        freed += target.bytes;
    }
    out
}

fn directories(path: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(path) else { return Vec::new() };
    let mut found: Vec<PathBuf> = entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.path()).collect();
    found.sort();
    found
}

/// 🗺️ The target directories a ticket left below `store`: every directory below a `.ticket-<id>` directory that carries a Cargo marker file.
pub fn stale_targets(store: &Path) -> Vec<PathBuf> {
    let prefix = rule("prefix").as_str().expect("prefix");
    let mut found: Vec<PathBuf> = directories(store).into_iter().filter(|path| path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(prefix))).flat_map(|ticket| directories(&ticket)).filter(|target| list("markers").iter().any(|marker| std::fs::symlink_metadata(target.join(marker)).is_ok())).collect();
    found.sort();
    found
}

/// 🕰️ The last time a build wrote into a target: the newest change of the directory, its markers, its profiles, their compiler lock and their fingerprint, dependency, build and incremental directories.
pub fn used_at(target: &Path) -> u64 {
    let mut latest = list("markers").iter().map(|marker| modified_ms(&target.join(marker))).max().unwrap_or(0).max(modified_ms(target));
    for profile in directories(target) {
        latest = latest.max(modified_ms(&profile)).max(modified_ms(&profile.join(list("lockNames")[0])));
        for name in list("recencyDirectories") { latest = latest.max(modified_ms(&profile.join(name))); }
    }
    latest
}

/// 🔐️ Takes, without waiting, the compiler locks of the target and every profile directory: `None` while a running compiler holds one, else the locks this process holds until they drop, so a build that starts meanwhile waits.
pub fn hold(target: &Path) -> Option<Vec<std::fs::File>> {
    let mut taken = Vec::new();
    for profile in std::iter::once(target.to_path_buf()).chain(directories(target)) {
        for name in list("lockNames") {
            match grip(&profile.join(name)) { Grip::Held => return None, Grip::Free(file) => taken.push(file), Grip::Absent => {} }
        }
    }
    Some(taken)
}

/// 🧹️ Removes the stale targets below `store` that no build wrote to for a day and no compiler holds, least recently used first, until `need_bytes` are freed or `enough()` says the volume has them; a target a build touches between measuring and removing stays. A need of zero removes nothing.
pub fn reclaim(store: &Path, need_bytes: u64, enough: &dyn Fn() -> bool, options: &Options<'_>) -> Report {
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    let mut targets = Vec::new();
    for path in stale_targets(store) {
        if (options.cancelled)() { report.cancelled = true; return report; }
        let (last_used_ms, held) = (used_at(&path), hold(&path).is_none());
        let bytes = if held || options.now_ms.saturating_sub(last_used_ms) < number("idleMilliseconds") { 0 } else { allocated(&path) };
        targets.push(Target { path: path.to_string_lossy().into_owned(), bytes, last_used_ms, held });
    }
    let rows = plan(&Input { need_bytes, now_ms: options.now_ms, targets: targets.clone() });
    report.held = targets.iter().filter(|target| target.held).count();
    for (done, (path, bytes)) in rows.iter().enumerate() {
        if (options.cancelled)() { report.cancelled = true; break; }
        if !options.dry_run {
            if enough() { break; }
            let target = Path::new(path);
            let Some(taken) = hold(target) else { report.held += 1; continue };
            let before = targets.iter().find(|row| &row.path == path).map_or(0, |row| row.last_used_ms);
            if used_at(target) > before { continue; }
            drop(taken);
            if std::fs::remove_dir_all(target).is_err() { report.held += 1; continue; }
            if let Some(parent) = target.parent() { let _ = std::fs::remove_dir(parent); }
            (options.progress)(done, rows.len(), path);
        }
        report.removed += 1;
        report.freed_bytes += bytes;
    }
    report.kept = targets.len().saturating_sub(report.removed + targets.iter().filter(|target| target.held).count());
    report
}

/// 💬️ The line of a stale target collection in `en`, `de` or both.
pub fn render(report: &Report, language: &str) -> String {
    say(if report.dry_run { "targetsPlanned" } else { "targets" }, language, &[("count", report.removed.to_string()), ("bytes", size(report.freed_bytes)), ("held", report.held.to_string()), ("kept", report.kept.to_string())])
}
