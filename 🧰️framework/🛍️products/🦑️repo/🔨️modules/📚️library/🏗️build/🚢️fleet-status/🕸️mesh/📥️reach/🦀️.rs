//! 🗺️ Reads the local fleet mesh reach matrix without launching a runtime or contacting peers.

use serde_json::{json, Value};
use std::{fs, io::{self, Read}, path::{Path, PathBuf}, sync::LazyLock, thread};

#[path = "../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧭️reach/🧪️cause.rs"]
mod cause;

const COMMAND: &str = include_str!("../🧬️schema/🔣️.json");
const MESH: &str = include_str!("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json");
static COMMAND_SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(COMMAND).expect("fleet mesh command schema"));
static MESH_SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(MESH).expect("fleet mesh schema"));

#[derive(Debug)]
pub(super) enum Fault { Unprovisioned, Unavailable }

fn policy() -> &'static Value { &COMMAND_SCHEMA["definitions"]["Policy"]["const"] }
fn mesh_policy() -> &'static Value { &MESH_SCHEMA["definitions"]["Policy"]["const"] }

pub(super) fn launcher() -> &'static str {
    policy()["launcher"][if cfg!(windows) { "windows" } else { "posix" }].as_str().expect("mesh launcher")
}

pub(super) fn directory(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(directory) = env("SEMIO_FLEET_MESH_DIR") { return Some(PathBuf::from(directory)); }
    let home = env("HOME").or_else(|| env("USERPROFILE")).map(PathBuf::from).or_else(std::env::home_dir)?;
    let platform = match std::env::consts::OS { "macos" => "macos", "windows" => "windows", _ => "linux" };
    let relative = mesh_policy()["directory"][platform].as_str()?;
    Some(relative.split(['/', '\\']).fold(home, |path, part| path.join(part)))
}

fn origin_id(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= 40
        && bytes.next().is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn read_json(path: &Path) -> Result<Value, Fault> {
    let limit = policy()["reachRead"]["maximumFileBytes"].as_u64().expect("mesh file limit");
    let mut bytes = Vec::new();
    match fs::metadata(path) {
        Ok(info) if info.is_file() => {
            if info.len() > limit { return Err(Fault::Unavailable); }
            fs::File::open(path).and_then(|file| file.take(limit + 1).read_to_end(&mut bytes)).map_err(|_| Fault::Unavailable)?;
            if bytes.len() as u64 > limit { return Err(Fault::Unavailable); }
            Ok(serde_json::from_slice(&bytes).unwrap_or(Value::Null))
        }
        Ok(_) => Ok(Value::Null),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Value::Null),
        Err(_) => Err(Fault::Unavailable),
    }
}

fn observation(name: &str, location: &Path, roster: &Path, probes: &Value, now: i64) -> Result<(String, &'static str), Fault> {
    let mut published = read_json(&roster.join(format!("{name}.json")))?;
    if published["originId"].as_str() != Some(name) { published = Value::Null; }
    let parked = !read_json(&location.join("parked.json"))?.is_null();
    let attestation = read_json(&location.join("attest.json"))?["wallMs"].as_i64().map(|wall| now.saturating_sub(wall).max(0));
    let facts = json!({"parked": parked, "entry": published, "attestAgeMs": attestation, "probe": probes["probes"][name]});
    Ok((name.into(), cause::reach_cause(&facts, now, mesh_policy())))
}

pub(super) fn read(directory: &Path, now: i64) -> Result<Vec<Value>, Fault> {
    let marker = directory.join(policy()["launcher"]["origin"].as_str().expect("mesh origin record"));
    if !directory.join(launcher()).is_file() || !marker.is_file() { return Err(Fault::Unprovisioned); }
    let registration = read_json(&marker)?;
    let own = registration["originId"].as_str().filter(|name| origin_id(name)).ok_or(Fault::Unprovisioned)?;
    let store = registration["storeRoot"].as_str().map(PathBuf::from).filter(|path| path.is_absolute()).ok_or(Fault::Unprovisioned)?;
    let origins = store.join("v1/origins");
    let entries = match fs::read_dir(&origins) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(Fault::Unavailable),
    };
    let maximum = policy()["reachRead"]["maximumEntries"].as_u64().expect("mesh entry limit") as usize;
    let probes = read_json(&origins.join(own).join("mesh.json"))?;
    let roster = store.join("v1/fleet/mesh/roster");
    let mut peers = Vec::new();
    for (index, entry) in entries.enumerate() {
        if index >= maximum { return Err(Fault::Unavailable); }
        let entry = entry.map_err(|_| Fault::Unavailable)?;
        let Ok(name) = entry.file_name().into_string() else { continue };
        if name == own || !origin_id(&name) { continue; }
        peers.push((name, entry.path()));
    }
    let hardware = thread::available_parallelism().map_or(1, usize::from);
    let parallel = hardware.min(policy()["reachRead"]["parallelOrigins"].as_u64().expect("mesh read parallelism") as usize).max(1);
    let batch = peers.len().div_ceil(parallel).max(1);
    let mut rows = thread::scope(|scope| {
        let workers: Vec<_> = peers.chunks(batch).map(|peers| {
            let (roster, probes) = (&roster, &probes);
            scope.spawn(move || peers.iter().map(|(name, location)| observation(name, location, roster, probes, now)).collect::<Result<Vec<_>, Fault>>())
        }).collect();
        let mut rows = Vec::with_capacity(peers.len());
        for worker in workers {
            rows.extend(worker.join().map_err(|_| Fault::Unavailable)??);
        }
        Ok(rows)
    })?;
    rows.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    Ok(rows.into_iter().map(|(origin, verdict)| json!({"originId": origin, "cause": verdict, "fix": mesh_policy()["reach"]["fix"][verdict]})).collect())
}

pub(super) fn message(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut text = COMMAND_SCHEMA["definitions"]["Messages"]["const"][key][language].as_str().unwrap_or(key).to_owned();
    for (field, value) in values { text = text.replace(&format!("{{{field}}}"), value); }
    text
}

pub(super) fn render(rows: &[Value], language: &str) -> Vec<String> {
    if rows.is_empty() { return vec![message(language, "reach.empty", &[])]; }
    let mut lines = vec![message(language, "reach.header", &[("count", &rows.len().to_string())])];
    for row in rows {
        let origin = row["originId"].as_str().expect("mesh origin");
        let cause = row["cause"].as_str().expect("mesh cause");
        let fix = row["fix"].as_str().expect("mesh fix");
        lines.push(format!("{origin:<12}{cause:<20}{fix:<15}{}; {}", message(language, &format!("cause.{cause}"), &[]), message(language, &format!("fix.{fix}"), &[])));
    }
    lines
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
