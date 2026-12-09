//! 📊️ Reads the live lease queues and grant roster held by an agent session.

#[cfg(target_os="macos")]
use super::ancestry::output;
use super::{alive, cache, milliseconds, number, rows, text, validates, Environment, SpawnCommand};
use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static LEASES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔒️leases/📋️status/🧬️schema/🔣️.json")).expect("lease report schema"));
static CAPACITY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json")).expect("capacity schema"));

static IDENTITY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔖️identity/🧬️schema/🔣️.json")).expect("process identity schema"));

fn files(path: &Path) -> io::Result<Vec<String>> {
    let names = match fs::read_dir(path) {
        Ok(names) => names,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    Ok(names.filter_map(Result::ok).filter_map(|row| row.file_name().into_string().ok()).collect())
}

fn json_file(path: &Path) -> Option<Value> {
    let metadata = fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > 1 << 20 { return None; }
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn registry_root(env: Environment<'_>, variable: &str, fallback: &str) -> PathBuf {
    env(variable).filter(|path| !path.is_empty()).map_or_else(|| cache(env).join(fallback), PathBuf::from)
}

pub use semio_framework_process_identity::process_start;

fn holder_live(row: &Value, read: &mut impl FnMut(u64) -> Option<u64>) -> bool {
    let pid = number(&row["pid"]);
    let recorded = number(&row["startMs"]);
    alive(pid) && (recorded == 0 || read(pid).is_none_or(|current| {
        current.abs_diff(recorded) <= number(&IDENTITY["definitions"]["Policy"]["const"]["toleranceMilliseconds"])
    }))
}

fn leases(address: &str, directory: &Path, env: Environment<'_>, time: u64, read: &mut impl FnMut(u64) -> Option<u64>) -> Option<usize> {
    let directory = std::path::absolute(directory).ok()?;
    let path = directory.to_str()?;
    let hash = sha256_hex(path.as_bytes());
    let roster = registry_root(env, "SEMIO_LEASE_REGISTRY_DIRECTORY", "lease-registry").join(&hash[..24]);
    let mut entries = BTreeMap::new();
    let mut known = BTreeSet::new();
    let mut holders = 0;
    for name in files(&roster).ok()? {
        let Some((pid, start)) = name.strip_suffix(".json").and_then(|name| name.split_once('-')) else { continue };
        if pid.is_empty() || start.is_empty() || !pid.bytes().chain(start.bytes()).all(|byte| byte.is_ascii_digit()) { continue; }
        let Some(row) = json_file(&roster.join(name)) else { continue; };
        if row["version"] != 1 || row["directory"] != path || row["standing"]["version"] != 1
            || !row["holds"].is_array() || !row["waits"].is_array() || !row["updatedAtMs"].is_number()
            || time.saturating_sub(number(&row["updatedAtMs"])) > 300_000 || !holder_live(&row, read) { continue; }
        let pid = number(&row["pid"]);
        let own = row["session"] == address;
        entries.insert(pid, own);
        for held in rows(&row["holds"]) {
            let Some(resource) = held["resource"].as_str() else { continue };
            known.insert((pid, sha256_hex(resource.as_bytes())));
            holders += usize::from(own);
        }
    }
    let maximum = number(&LEASES["definitions"]["Protocol"]["const"]["maximumQueueEntries"]) as usize;
    let is_hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    let is_digit = |byte: u8| byte.is_ascii_digit() || byte.is_ascii_lowercase();
    for name in files(&directory).ok()?.into_iter().filter(|name| name.strip_suffix(".queue").is_some_and(|hash| hash.len() == 64 && hash.bytes().all(is_hex))).take(maximum) {
        let hash = name[..64].to_owned();
        let queue = directory.join(name);
        let mut tickets = files(&queue).ok()?;
        tickets.sort_unstable();
        let mut head = true;
        for ticket in tickets {
            let Some((time, suffix)) = ticket.split_once('-') else { continue };
            let Some((order, owner)) = suffix.split_once('-') else { continue };
            if time.len() != 10 || order.len() != 7 || !time.bytes().chain(order.bytes()).all(is_digit)
                || !(1..=64).contains(&owner.len()) || !owner.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte,b'.'|b'_'|b'-')) { continue; }
            let Some(row) = json_file(&queue.join(ticket)) else { continue };
            let mode = text(&row["mode"]);
            let Some(pid) = row["pid"].as_u64() else { continue };
            if mode != "shared" && mode != "exclusive" { continue; }
            if mode == "exclusive" && !head { break; }
            if entries.get(&pid) == Some(&true) && !known.contains(&(pid, hash.clone())) { holders += 1; }
            if mode == "exclusive" { break; }
            head = false;
        }
    }
    Some(holders)
}

#[cfg(target_os = "linux")]
fn uptime(_: u64, _: SpawnCommand) -> Option<u64> {
    let seconds = fs::read_to_string("/proc/uptime").ok()?.split_whitespace().next()?.parse::<f64>().ok()?;
    Some((seconds * 1000.0) as u64)
}

#[cfg(target_os = "macos")]
fn uptime(time: u64, spawn_command: SpawnCommand) -> Option<u64> {
    let (0, bytes) = output(spawn_command("/usr/sbin/sysctl").args(["-n", "kern.boottime"]), None)? else { return None };
    let value = std::str::from_utf8(&bytes).ok()?.split_once("sec = ")?.1.split(',').next()?.parse::<u64>().ok()?;
    Some(time.saturating_sub(value * 1000))
}

#[cfg(windows)]
fn uptime(_: u64, _: SpawnCommand) -> Option<u64> {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetTickCount64() -> u64; }
    Some(unsafe { GetTickCount64() })
}

fn grants(address: &str, env: Environment<'_>, time: u64, wait: &Value, read: &mut impl FnMut(u64) -> Option<u64>, spawn_command: SpawnCommand) -> Option<usize> {
    let protocol = &CAPACITY["definitions"]["Protocol"]["const"];
    let root = registry_root(env, text(&protocol["directoryEnvironment"]), "host-capacity");
    let directory = root.join("grants");
    let names = files(&directory).ok()?;
    if names.is_empty() { return Some(0); }
    let uptime = uptime(time, spawn_command)?;
    let boot = json_file(&root.join(text(&protocol["bootFile"]))).filter(|row| row["uptimeMs"].as_u64().is_some_and(|past| uptime >= past))
        .and_then(|row| row["bootAtMs"].as_u64()).unwrap_or_else(|| ((time.saturating_sub(uptime) + 500) / 1000) * 1000);
    let mut count = 0;
    for name in names {
        let Some(id) = name.strip_suffix(".json") else { continue };
        let path = directory.join(&name);
        let Some(row) = json_file(&path) else { continue };
        let Some(modified) = fs::metadata(&path).ok().and_then(|info| info.modified().ok()).map(milliseconds) else { continue };
        let age = time.saturating_sub(modified);
        if row["session"] != address || row["id"] != id || age > number(&wait["staleMilliseconds"])
            || number(&row["bootAtMs"]).abs_diff(boot) > number(&protocol["bootToleranceMilliseconds"])
            || !validates(&row, &CAPACITY["definitions"]["Grant"], &CAPACITY) || !holder_live(&row, read)
            || age > number(&wait["heartbeatMilliseconds"]) * 2 && read(number(&row["pid"])).is_some_and(|start| start > number(&row["admittedAtMs"]) + 5000) { continue; }
        let Some(format) = json_file(&directory.join(format!("{id}{}", text(&protocol["formatSuffix"])))) else { continue; };
        if format["format"] == protocol["grantFormat"] && validates(&format, &CAPACITY["definitions"]["GrantFormat"], &CAPACITY) { count += 1; }
    }
    Some(count)
}

pub fn read(address: &str, leases_path: &Path, sandbox: &Path, time: u64, capacity_wait: &Value, env: Environment<'_>, spawn_command: SpawnCommand) -> Option<Value> {
    let mut processes = BTreeMap::new();
    let mut started = |pid| *processes.entry(pid).or_insert_with(|| process_start(pid));
    Some(json!({
        "leases": leases(address, leases_path, env, time, &mut started)?,
        "grants": grants(address, env, time, capacity_wait, &mut started, spawn_command)?,
        "sandboxes": super::sandbox::count(sandbox)?,
    }))
}
