//! 🧹️ The lane stages of a collection: measure the lanes of a cache root, remove what a plan says under each lane's own claim and with its liveness and restart hold rechecked, record what went in the bounded eviction log, bound the event logs and retire the admission memos nobody needs. The plan itself is `watch::plan`.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🐍️apply.py
//! @see https://doc.rust-lang.org/cargo/guide/build-cache.html

use super::watch::{Lane, Plan};
use semio_framework_repo_cargo_lanes as lanes;
use serde_json::{json, Value};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

fn rule(name: &str) -> &'static Value { &super::policy()["apply"][name] }
fn number(name: &str) -> u64 { rule(name).as_u64().unwrap_or_else(|| panic!("apply policy number {name}")) }
fn word(name: &str) -> &'static str { rule(name).as_str().unwrap_or_else(|| panic!("apply policy word {name}")) }

fn modified_ms(path: &Path) -> Option<u64> { Some(std::fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64) }

/// 📐️ The logical bytes of the files below a path (the bytes `stat` reports, links not followed), bounded by the maximum file count, skipping one directory.
pub fn tree_bytes(path: &Path, skip: Option<&Path>) -> u64 {
    fn walk(path: &Path, skip: Option<&Path>, left: &mut u64) -> u64 {
        let Ok(entries) = std::fs::read_dir(path) else { return 0 };
        let mut total = 0;
        for entry in entries.flatten() {
            if *left == 0 { return total; }
            *left -= 1;
            let child = entry.path();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { if skip != Some(child.as_path()) { total += walk(&child, skip, left); } } else if kind.is_file() { total += std::fs::metadata(&child).map_or(0, |meta| meta.len()); }
        }
        total
    }
    let mut left = number("maximumFiles");
    walk(path, skip, &mut left)
}

/// 📁️ The incremental-compilation directories of a lane's build directory (`<profile>/incremental` and `<triple>/<profile>/incremental`), never below the target, live or stamp directories at its top.
pub fn incremental_directories(build: &Path, excluded: &[String]) -> Vec<PathBuf> {
    fn walk(directory: &Path, depth: u32, excluded: &[String], found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(directory) else { return };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            let name = entry.file_name().to_string_lossy().into_owned();
            if !kind.is_dir() || depth == 0 && excluded.contains(&name) { continue; }
            if name == word("incrementalName") { found.push(entry.path()); } else if depth < 2 { walk(&entry.path(), depth + 1, excluded, found); }
        }
    }
    let mut found = Vec::new();
    walk(build, 0, excluded, &mut found);
    found.sort();
    found
}

fn excluded_names(paths: &lanes::LanePaths) -> Vec<String> {
    [&paths.target, &paths.live, &paths.stamps].iter().filter_map(|path| path.file_name().map(|name| name.to_string_lossy().into_owned())).collect()
}

/// 📏️ What a lane holds right now: its logical bytes, the part its incremental sessions hold and the part its compiler temporaries hold.
pub fn measure_lane(paths: &lanes::LanePaths) -> (u64, u64, u64) {
    let incremental = incremental_directories(&paths.build, &excluded_names(paths)).iter().map(|path| tree_bytes(path, None)).sum();
    let temporaries = tree_bytes(&paths.temporaries, None);
    (temporaries + tree_bytes(&paths.base, Some(&paths.temporaries)), incremental, temporaries)
}

/// 📏️ The size a lane recorded when it was last measured, while it is younger than the schema's fresh age (`apply.measureFreshMilliseconds`): a collection that decides what to give back must not walk every tree of a host that holds hundreds of gigabytes again for a size it knows within the hour.
fn recorded_size(paths: &lanes::LanePaths, now_ms: u64) -> Option<(u64, u64, u64)> {
    let row: Value = serde_json::from_str(&std::fs::read_to_string(&paths.size).ok()?).ok()?;
    let measured = row["measuredMs"].as_u64()?;
    if now_ms.saturating_sub(measured) >= number("measureFreshMilliseconds") { return None; }
    Some((row["bytes"].as_u64()?, row["incrementalBytes"].as_u64()?, row["temporariesBytes"].as_u64()?))
}

/// 🔭️ Measures every lane of a cache root for the collector (the lanes in parallel, at most `apply.measureThreads` at once, and a lane with a fresh recorded size not at all) and records each size beside a recorded lane, where the pool reads it. A lane whose directory is the mount point of its own image is `own`.
pub fn list_lanes(root: &Path, now_ms: u64) -> Vec<Lane> {
    let ids: Vec<String> = lanes::lane_ids(root).into_iter().filter(|id| !lanes::reserved(id)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<Lane>>> = ids.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..(number("measureThreads") as usize).clamp(1, ids.len().max(1)) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(id) = ids.get(at) else { break };
                *slots[at].lock().expect("lane slot") = lane_row(root, id, now_ms);
            });
        }
    });
    slots.into_iter().filter_map(|slot| slot.into_inner().expect("lane slot")).collect()
}

fn lane_row(root: &Path, id: &str, now_ms: u64) -> Option<Lane> {
    let paths = lanes::lane_paths(root, id)?;
    let last_used_ms = lanes::lane_used_ms(root, id);
    let record = lanes::read_lane(root, id);
    let (bytes, incremental_bytes, _) = match recorded_size(&paths, now_ms) {
        Some(known) => known,
        None => {
            let measured = measure_lane(&paths);
            if record.is_some() { let _ = lanes::write_atomic(&paths.size, &json!({"bytes": measured.0, "incrementalBytes": measured.1, "measuredMs": now_ms, "temporariesBytes": measured.2}).to_string()); }
            measured
        }
    };
    let hold = record.as_ref().and_then(|row| row.hold_until_ms);
    let own = std::fs::symlink_metadata(&paths.base).ok().zip(paths.base.parent().and_then(|parent| std::fs::symlink_metadata(parent).ok())).is_some_and(|(base, parent)| base.dev() != parent.dev());
    Some(Lane { live: lanes::lane_live(&paths), retained: lanes::lane_retained(id, last_used_ms, now_ms, hold) || lanes::lane_recent(record.as_ref().and_then(|row| row.flavour.as_deref()), last_used_ms, now_ms), held: hold.is_some_and(|until| until > now_ms), own, id: id.to_owned(), bytes, incremental_bytes, last_used_ms })
}

/// 🗑️ What to remove of a lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope { Lane, Incremental }

fn remove_lane_tree(base: &Path) {
    let mounted = std::fs::symlink_metadata(base).ok().zip(base.parent().and_then(|parent| std::fs::symlink_metadata(parent).ok())).is_some_and(|(own, parent)| own.dev() != parent.dev());
    if !mounted { let _ = std::fs::remove_dir_all(base); return; }
    let keep: Vec<&str> = rule("volumeMetadata").as_array().expect("volume metadata").iter().filter_map(Value::as_str).collect();
    if let Ok(entries) = std::fs::read_dir(base) {
        for entry in entries.flatten() {
            if keep.contains(&entry.file_name().to_string_lossy().as_ref()) { continue; }
            let path = entry.path();
            let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        }
    }
}

/// 🗑️ Removes a whole lane or its incremental directories under the lane's collection claim and rechecks liveness and the restart hold under it; `false` when the claim is taken or the lane is live or held.
pub fn remove_lane(root: &Path, id: &str, scope: Scope, now_ms: u64) -> bool {
    let Some(paths) = lanes::lane_paths(root, id) else { return false };
    let Some(claim) = lanes::try_claim(&root.join(word("locksDirectory")), &format!("lane-{id}"), None) else { return false };
    let held = lanes::read_lane(root, id).and_then(|row| row.hold_until_ms).is_some_and(|until| until > now_ms);
    let removable = !lanes::lane_live(&paths) && !held && (scope != Scope::Lane || lanes::lane_removal_unencumbered(&paths.base));
    if removable {
        match scope {
            Scope::Lane => remove_lane_tree(&paths.base),
            Scope::Incremental => for directory in incremental_directories(&paths.build, &excluded_names(&paths)) { let _ = std::fs::remove_dir_all(directory); },
        }
    }
    claim.release();
    removable
}

/// 🗓️ What an applied plan removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Applied { pub lanes: u64, pub incremental: u64 }

/// 🗓️ Applies a plan lane by lane (cancellable between lanes, with its progress), records the eviction and bounds the event logs.
pub fn apply(root: &Path, plan: &Plan, now_ms: u64, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize, usize)) -> Applied {
    let total = plan.remove_lanes.len() + plan.remove_incremental.len();
    let mut applied = Applied::default();
    let mut done = 0;
    for (ids, scope) in [(&plan.remove_lanes, Scope::Lane), (&plan.remove_incremental, Scope::Incremental)] {
        for id in ids {
            if cancelled() { return applied; }
            if remove_lane(root, id, scope, now_ms) { if scope == Scope::Lane { applied.lanes += 1 } else { applied.incremental += 1 } }
            done += 1;
            progress(done, total);
        }
    }
    prune_events(root);
    record_eviction(root, &[("lanes", applied.lanes), ("incremental", applied.incremental)]);
    applied
}

/// ♻️ Appends one record to the bounded eviction log: all-zero counts are not written, the log rotates to a single older segment at its bound.
pub fn record_eviction(root: &Path, counts: &[(&str, u64)]) {
    use std::io::Write;
    let kept: Vec<(&str, u64)> = counts.iter().copied().filter(|(_, count)| *count > 0).collect();
    if kept.is_empty() { return; }
    let mut row = json!({"version": 1, "atMs": lanes::now_ms(), "pid": std::process::id()});
    for (name, count) in kept { row[name] = json!(count); }
    let line = format!("{row}\n");
    let file = root.join(word("lookupsDirectory")).join(word("evictionsFile"));
    if line.len() as u64 > number("historyMaximumFileBytes") { return; }
    let _ = std::fs::create_dir_all(file.parent().expect("history directory"));
    if std::fs::metadata(&file).is_ok_and(|meta| meta.len() + line.len() as u64 > number("historyMaximumFileBytes")) { let _ = std::fs::rename(&file, file.with_extension("1.jsonl")); }
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(&file).and_then(|mut handle| handle.write_all(line.as_bytes()));
}

/// ✂️ Bounds every event log of a cache root: a log above its bound keeps its newest half, from the next whole line.
pub fn prune_events(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root.join(word("eventsDirectory"))) else { return };
    let bound = number("eventLogMaximumBytes");
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(bytes) = std::fs::read(&path) else { continue };
        if bytes.len() as u64 <= bound { continue; }
        let tail = &bytes[bytes.len() - (bound / 2) as usize..];
        let text = String::from_utf8_lossy(tail);
        let _ = std::fs::write(&path, text.find('\n').map_or("", |cut| &text[cut + 1..]));
    }
}

/// 📊️ What one retention pass over the admission memos removed and kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Retention { pub removed: u64, pub freed_bytes: u64, pub kept_bytes: u64, pub kept_files: u64 }

/// 🧹️ Retires the admission memos nobody needs: a memo only saves a hash, so a removed memo is a miss, never a wrong hit. Those older than the retention go, temporary files of dead writers after their short bound, then the oldest remaining ones until the rest fits `maximum_bytes`.
pub fn prune_admissions(root: &Path, now_ms: u64, retention_ms: u64, temporary_ms: u64, maximum_bytes: u64, cancelled: &dyn Fn() -> bool) -> Retention {
    let base = root.join(word("admissionsDirectory"));
    let Ok(shards) = std::fs::read_dir(&base) else { return Retention::default() };
    let (mut kept, mut result): (Vec<(PathBuf, u64, u64)>, Retention) = (Vec::new(), Retention::default());
    let drop_file = |path: &Path, bytes: u64, result: &mut Retention| { if std::fs::remove_file(path).is_ok() { result.removed += 1; result.freed_bytes += bytes; } };
    for shard in shards.flatten() {
        let Ok(names) = std::fs::read_dir(shard.path()) else { continue };
        for name in names.flatten() {
            if cancelled() { return result; }
            let path = name.path();
            let Ok(meta) = std::fs::metadata(&path) else { continue };
            if !meta.is_file() { continue; }
            let bytes = meta.len().max(meta.blocks() * 512);
            let modified = modified_ms(&path).unwrap_or(0);
            let limit = if name.file_name().to_string_lossy().ends_with(word("jsonSuffix")) { retention_ms } else { temporary_ms };
            if now_ms as i128 - modified as i128 > limit as i128 { drop_file(&path, bytes, &mut result); continue; }
            result.kept_bytes += bytes;
            kept.push((path, bytes, modified));
        }
    }
    let mut index = 0;
    if result.kept_bytes > maximum_bytes {
        kept.sort_by(|left, right| left.2.cmp(&right.2).then_with(|| left.0.cmp(&right.0)));
        while index < kept.len() && result.kept_bytes > maximum_bytes {
            if cancelled() { break; }
            drop_file(&kept[index].0, kept[index].1, &mut result);
            result.kept_bytes -= kept[index].1;
            index += 1;
        }
    }
    result.kept_files = (kept.len() - index) as u64;
    result
}

/// 🧺️ What the lane stages of one collection did: the plan, what it removed and what the admission memos retention removed.
#[derive(Debug, Clone, Default)]
pub struct Sweep { pub plan: Plan, pub applied: Applied, pub admissions: Retention, pub lanes: usize, pub unmeasured: bool, pub cancelled: bool }

/// 🧺️ Measures the volume and the lanes of a cache root, plans on them with the demand (`demand_bytes`, the shortfall waiting compiles ask for) and applies the plan lane by lane; then retires the admission memos beyond their retention and byte share of `capacity_bytes`. A volume that cannot be read counts as empty and as large as its capacity, so no lane is removed on a guess. A dry run measures and plans and removes nothing.
pub fn sweep(root: &Path, capacity_bytes: u64, demand_bytes: u64, now_ms: u64, dry_run: bool, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize, usize)) -> Sweep {
    sweep_measured(root, capacity_bytes, super::lease::measure_host(root, capacity_bytes), demand_bytes, now_ms, dry_run, cancelled, progress)
}

/// 🧺️ [`sweep`] on a measurement the caller took (the facts of the image and the host free bytes), so a test or a caller that measured already does not depend on the disk it runs on.
#[allow(clippy::too_many_arguments)]
pub fn sweep_measured(root: &Path, capacity_bytes: u64, measured: Option<(super::measure::Facts, Option<u64>)>, demand_bytes: u64, now_ms: u64, dry_run: bool, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize, usize)) -> Sweep {
    let capacity = measured.map_or(capacity_bytes, |(facts, _)| capacity_bytes.max(facts.volume_bytes));
    let (volume_bytes, free_bytes) = measured.map_or((capacity, capacity), |(facts, _)| (facts.volume_bytes, facts.free_bytes));
    let rows = list_lanes(root, now_ms);
    let mut plan = super::watch::plan(&super::watch::Input { capacity_bytes: capacity, volume_bytes, free_bytes, now_ms, lanes: rows.clone(), demand_bytes, host_need_bytes: super::watch::host_need_bytes(measured.and_then(|(_, host)| host)) });
    plan.remove_lanes.retain(|id| lanes::lane_paths(root, id).is_some_and(|paths| lanes::lane_removal_unencumbered(&paths.base)));
    if dry_run { return Sweep { plan, lanes: rows.len(), unmeasured: measured.is_none(), ..Sweep::default() }; }
    let applied = apply(root, &plan, now_ms, cancelled, progress);
    if cancelled() { return Sweep { plan, applied, lanes: rows.len(), unmeasured: measured.is_none(), cancelled: true, ..Sweep::default() }; }
    let admissions = prune_admissions(root, now_ms, number("admissionRetentionMilliseconds"), number("admissionTemporaryMilliseconds"), (capacity as f64 * rule("admissionShare").as_f64().expect("admission share")).floor() as u64, cancelled);
    Sweep { plan, applied, admissions, lanes: rows.len(), unmeasured: measured.is_none(), cancelled: false }
}
