//! 🧩 The component run collector: run directories (`components/runs/w…`) that a newer run supersedes and, while a build still needs their space, the failed ones.
//! @see ../🧬️schema/🔣️.json

use super::{allocated, modified_ms, policy, say, size, Options, Report};
use serde::Deserialize;
use std::path::{Path, PathBuf};

fn rule(name: &str) -> &'static serde_json::Value { &policy()["runs"][name] }
fn text(name: &str) -> &'static str { rule(name).as_str().expect("runs policy text") }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("runs policy number") }

/// 🧩️ One run directory: its last change, the components it materialized, whether a running build holds it and its allocated bytes.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run { pub path: String, pub last_used_ms: u64, pub components: Vec<String>, pub held: bool, pub bytes: u64 }

/// 📋️ What the pure planner decides on: the bytes still to free and the runs found.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input { pub need_bytes: u64, pub runs: Vec<Run> }

fn older(left: &Run, right: &Run) -> std::cmp::Ordering { left.last_used_ms.cmp(&right.last_used_ms).then_with(|| left.path.cmp(&right.path)) }

/// 🥈️ The runs a newer run supersedes, oldest first: a run that materialized components when a newer run materialized every one of them; a run that materialized nothing when it is beyond the newest `retainedFailedRuns` such runs or older than the newest run that materialized anything. A held run never.
pub fn superseded<'a>(runs: &'a [Run]) -> Vec<&'a Run> {
    let mut settled: Vec<&Run> = runs.iter().filter(|run| !run.held).collect();
    settled.sort_by(|left, right| older(left, right));
    let mut latest: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    for run in &settled { for component in &run.components { latest.insert(component, &run.path); } }
    let materialized = settled.iter().rev().find(|run| !run.components.is_empty()).copied();
    let failed: Vec<&Run> = settled.iter().filter(|run| run.components.is_empty()).copied().collect();
    let surplus: Vec<&str> = failed.iter().take(failed.len().saturating_sub(number("retainedFailedRuns") as usize)).map(|run| run.path.as_str()).collect();
    settled.into_iter().filter(|run| if run.components.is_empty() { surplus.contains(&run.path.as_str()) || materialized.is_some_and(|newest| older(newest, run).is_gt()) } else { run.components.iter().all(|component| latest.get(component.as_str()) != Some(&run.path.as_str())) }).collect()
}

/// 🪜️ The order of the removals: the superseded runs, then the failed runs kept for their reports, both oldest first; a kept report never outweighs a build that waits for its space. A held run and the latest run of a component never.
fn order(runs: &[Run]) -> Vec<&Run> {
    let mut ordered = superseded(runs);
    let mut reports: Vec<&Run> = runs.iter().filter(|run| !run.held && run.components.is_empty() && !ordered.iter().any(|gone| gone.path == run.path)).collect();
    reports.sort_by(|left, right| older(left, right));
    ordered.extend(reports);
    ordered
}

/// 🧮️ Plans the removals in their order until the need is freed (none for a need of zero). Pure and deterministic.
pub fn plan(input: &Input) -> Vec<(String, u64)> {
    let (mut freed, mut out) = (0u64, Vec::new());
    for run in order(&input.runs) {
        if freed >= input.need_bytes { break; }
        out.push((run.path.clone(), run.bytes));
        freed += run.bytes;
    }
    out
}

fn names(path: &Path) -> Vec<String> { std::fs::read_dir(path).into_iter().flatten().flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect() }

/// 🕰️ The last time anything of a run changed: the run folder, its activity folders and what they hold; never an access time.
pub fn recency(path: &Path) -> u64 {
    let mut newest = modified_ms(path);
    for name in rule("activityDirectories").as_array().expect("activity").iter().filter_map(|name| name.as_str()) {
        let directory = path.join(name);
        newest = newest.max(modified_ms(&directory)).max(names(&directory).iter().map(|child| modified_ms(&directory.join(child))).max().unwrap_or(0));
    }
    newest
}

/// 🧩️ The components a run materialized: the folders of its `w` store that carry the artifact marker, the linked copies counted as their component.
pub fn components(path: &Path) -> Vec<String> {
    let store = path.join(text("materializedDirectory"));
    let suffix = text("linkedSuffix");
    let mut found: Vec<String> = names(&store).into_iter().filter(|name| name.ends_with(suffix) || std::fs::symlink_metadata(store.join(name).join(text("artifactMarker"))).is_ok_and(|facts| facts.is_file())).map(|name| name.strip_suffix(suffix).unwrap_or(&name).to_owned()).collect();
    found.sort();
    found.dedup();
    found
}

/// 🔭️ Reads every run directory below `store` from shallow metadata.
fn census(store: &Path, now_ms: u64) -> Vec<Run> {
    let root = store.join(text("directory"));
    let mut entries = names(&root);
    entries.sort();
    entries.into_iter().filter_map(|name| {
        let path = root.join(name);
        if !std::fs::symlink_metadata(&path).is_ok_and(|facts| facts.is_dir()) { return None; }
        let last_used_ms = recency(&path);
        Some(Run { path: path.to_string_lossy().into_owned(), last_used_ms, components: components(&path), held: now_ms.saturating_sub(last_used_ms) < number("heldMilliseconds"), bytes: 0 })
    }).collect()
}

/// 🧹️ Collects the runs below `store` in their order (superseded, then failed) until `need_bytes` are freed or `enough()` says the volume has them; a run that changed while the collection planned stays. A need of zero removes nothing.
pub fn reclaim(store: &Path, need_bytes: u64, enough: &dyn Fn() -> bool, options: &Options<'_>) -> Report {
    let mut report = Report { dry_run: options.dry_run, ..Report::default() };
    let runs = census(store, options.now_ms);
    let candidates: Vec<Run> = order(&runs).into_iter().cloned().collect();
    let satisfied = |freed: u64| need_bytes == 0 || (if options.dry_run { freed >= need_bytes } else { enough() || freed >= need_bytes });
    for (done, run) in candidates.iter().enumerate() {
        if (options.cancelled)() { report.cancelled = true; break; }
        if satisfied(report.freed_bytes) { break; }
        let path = PathBuf::from(&run.path);
        let bytes = allocated(&path);
        if !options.dry_run {
            let now = recency(&path);
            if now != run.last_used_ms || options.now_ms.saturating_sub(now) < number("heldMilliseconds") { report.held += 1; continue; }
            if std::fs::remove_dir_all(&path).is_err() { report.held += 1; continue; }
            (options.progress)(done, candidates.len(), &run.path);
        }
        report.removed += 1;
        report.freed_bytes += bytes;
    }
    let busy = runs.iter().filter(|run| run.held).count();
    report.kept = runs.len().saturating_sub(report.removed + busy);
    report.held += busy;
    report
}

/// 💬️ The line of a component run collection in `en`, `de` or both.
pub fn render(report: &Report, language: &str) -> String {
    say(if report.dry_run { "runsPlanned" } else { "runs" }, language, &[("count", report.removed.to_string()), ("bytes", size(report.freed_bytes)), ("held", report.held.to_string()), ("kept", report.kept.to_string())])
}
