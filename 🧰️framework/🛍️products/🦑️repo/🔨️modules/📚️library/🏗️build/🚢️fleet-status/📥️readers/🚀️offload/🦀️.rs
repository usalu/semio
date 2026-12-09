//! 🚀️ Offload: the compile slots and light slots the builds hold right now (a light slot is a unit running on the fleet), grouped by the parent process of each holder, and the offload counters of this machine with the count of every decline or fall-back reason.
//!
//! @see ../🟦️.ts `readFleetOffloadV1`, ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;
use semio_framework_repo_fleet_status::text::limit;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::SystemTime;

static LOCK: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json")).expect("unit cache schema")["definitions"]["Policy"]["const"].clone());
static FLEET: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json")).expect("unit cache fleet schema")["definitions"]["Policy"]["const"].clone());
const TOLERANCE_MILLISECONDS: i64 = 3000;

struct Holder { pid: u64, start_ms: u64 }

fn holder_of(path: &Path) -> Option<Holder> {
    let row = Json::parse(&std::fs::read_to_string(path).ok()?)?;
    let whole = |value: &Json, minimum: f64| value.is_number() && value.num().fract() == 0.0 && value.num() >= minimum && value.num() <= 9_007_199_254_740_991.0;
    (whole(row.at("pid"), 1.0) && (!row.is_defined("startMs") || whole(row.at("startMs"), 0.0))).then(|| Holder { pid: row.at("pid").num() as u64, start_ms: row.at("startMs").num() as u64 })
}

fn holder_alive(holder: &Holder) -> bool {
    if holder.start_ms == 0 { return true; }
    if !semio_framework_agent_sessions::alive(holder.pid) { return false; }
    semio_framework_process_identity::process_start(holder.pid).is_none_or(|seen| (seen as i64 - holder.start_ms as i64).abs() <= TOLERANCE_MILLISECONDS)
}

#[cfg(unix)]
fn zombie(pid: u64) -> bool {
    std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().ok().filter(|run| run.status.success())
        .map(|run| String::from_utf8_lossy(&run.stdout).trim().to_owned()).is_some_and(|state| state.starts_with('Z') || cfg!(target_os = "macos") && state.starts_with('?') && state.contains('E'))
}

#[cfg(not(unix))]
fn zombie(_: u64) -> bool { false }

fn stale(path: &Path, now_ms: f64) -> bool {
    let Some(age) = std::fs::metadata(path).ok().and_then(|meta| meta.modified().ok()).and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|time| now_ms - time.as_secs_f64() * 1000.0) else { return false };
    let stale_after = LOCK["lock"]["staleMilliseconds"].as_f64().unwrap_or(20000.0);
    let heartbeat = LOCK["lock"]["heartbeatMilliseconds"].as_f64().unwrap_or(2000.0);
    match holder_of(path) {
        None => age > stale_after,
        Some(holder) => age > 1000.0 && (!holder_alive(&holder) || age > 2.0 * heartbeat && zombie(holder.pid)),
    }
}

fn claim_holder(directory: &Path, name: &str, now_ms: f64) -> Option<Holder> {
    let path = directory.join(format!("{name}.lock"));
    if !path.exists() || stale(&path, now_ms) { return None; }
    holder_of(&path)
}

#[cfg(unix)]
fn parents(pids: &[u64]) -> std::collections::BTreeMap<u64, u64> {
    let list = pids.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
    let output = std::process::Command::new("ps").args(["-o", "pid=,ppid=", "-p", &list]).output().ok().map(|run| String::from_utf8_lossy(&run.stdout).into_owned()).unwrap_or_default();
    output.lines().filter_map(|line| { let mut words = line.split_whitespace().map(|word| word.parse::<u64>().ok()); let (pid, parent) = (words.next()??, words.next()??); (parent > 0).then_some((pid, parent)) }).collect()
}

#[cfg(not(unix))]
fn parents(_: &[u64]) -> std::collections::BTreeMap<u64, u64> { Default::default() }

fn counter(directory: &Path, name: &str) -> u64 { std::fs::metadata(directory.join(name)).map_or(0, |meta| meta.len()) }

/// 🔖️ The count of every decline or fall-back reason, one file per reason, in the order the directory lists them like the TypeScript twin.
pub fn reasons(directory: &Path) -> Json {
    let mut names: Vec<String> = std::fs::read_dir(directory.join("reason")).into_iter().flatten().filter_map(Result::ok).filter_map(|entry| entry.file_name().into_string().ok()).collect();
    Json::Obj(names.into_iter().filter_map(|name| { let size = std::fs::metadata(directory.join("reason").join(&name)).ok()?.len(); Some((name, Json::from(size))) }).collect())
}

fn spool(cache_root: &Path, available: Option<u64>) -> Json {
    let policy = &FLEET["spool"];
    let (minimum, maximum, share, entry) = (policy["minimumEntries"].as_u64().unwrap_or(16384), policy["maximumEntries"].as_u64().unwrap_or(262144), policy["freeSharePercent"].as_f64().unwrap_or(1.0), policy["entryBytes"].as_f64().unwrap_or(8192.0));
    let depth = std::fs::read_dir(cache_root.join(FLEET["layout"]["state"].as_str().unwrap_or("fl")).join(FLEET["layout"]["spool"].as_str().unwrap_or("up")))
        .map_or(0, |entries| entries.filter_map(Result::ok).filter(|row| row.file_name().to_string_lossy().ends_with(".json")).count());
    let bound = available.map_or(minimum, |bytes| ((bytes as f64 * share / 100.0 / entry).floor() as u64).clamp(minimum, maximum));
    obj! {"depth" => depth, "bound" => bound}
}

/// 🚀️ The offload fact from the slot directory of the unit cache and the counters directory.
pub fn read_offload(slots: &Path, cache_root: &Path, counters: &Path, available: Option<u64>, now_ms: f64) -> Json {
    let mut names: Vec<String> = std::fs::read_dir(slots).into_iter().flatten().filter_map(Result::ok).filter_map(|entry| entry.file_name().into_string().ok()).collect();
    names.sort();
    let mut held: Vec<(u64, bool)> = Vec::new();
    for name in &names {
        let Some(claim) = name.strip_suffix(".lock") else { continue };
        let (light, digits) = claim.strip_prefix("light-").map_or((false, claim), |rest| (true, rest));
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) { continue; }
        if let Some(holder) = claim_holder(slots, claim, now_ms) { held.push((holder.pid, light)); }
    }
    let mut pids: Vec<u64> = Vec::new();
    for (pid, _) in &held { if !pids.contains(pid) { pids.push(*pid); } }
    pids.truncate(limit(&["readers", "maximumBuildOwners"]) as usize);
    let parent = if pids.is_empty() { Default::default() } else { parents(&pids) };
    let mut builds: Vec<(u64, u64, u64)> = Vec::new();
    for (pid, light) in &held {
        let build = parent.get(pid).copied().unwrap_or(*pid);
        let at = builds.iter().position(|row| row.0 == build).unwrap_or_else(|| { builds.push((build, 0, 0)); builds.len() - 1 });
        if *light { builds[at].2 += 1 } else { builds[at].1 += 1 }
    }
    let mut fact = obj! {
        "local" => held.iter().filter(|row| !row.1).count(), "fleet" => held.iter().filter(|row| row.1).count(),
        "builds" => Json::Arr(builds.iter().map(|(pid, local, fleet)| obj! {"pid" => *pid, "local" => *local, "fleet" => *fleet}).collect()),
        "out" => counter(counters, "out"), "refused" => counter(counters, "refused"), "fellBack" => counter(counters, "fellBack"), "reasons" => reasons(counters),
    };
    fact.set("spool", spool(cache_root, available));
    obj! {"offload" => fact}
}

/// 🚀️ Reads the offload fact of this checkout.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let env = |name: &str| ctx.env(name);
    let cache_root: PathBuf = ctx.env("SEMIO_UNIT_CACHE_ROOT").filter(|value| !value.is_empty()).map_or_else(|| machine_state::path(&ctx.root, [".cache", "b", "r", "m", "u"], &env), PathBuf::from);
    let slots = cache_root.join(LOCK["layout"]["slots"].as_str().unwrap_or("s"));
    let counters = machine_state::path(&ctx.root, [".cache", "f", "offload-counters"], &env);
    let available = semio_framework_repo_preflight::physical::volume(&cache_root).ok().map(|volume| volume.available_bytes);
    let now = std::time::SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0.0, |time| time.as_secs_f64() * 1000.0);
    Ok(read_offload(&slots, &cache_root, &counters, available, now))
}
