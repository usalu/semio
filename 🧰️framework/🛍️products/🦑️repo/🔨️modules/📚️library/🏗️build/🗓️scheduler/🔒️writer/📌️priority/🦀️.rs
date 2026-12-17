//! 📌️ Commits the scheduler's host-capacity marks under the shared priority writer lock.

use super::{invalid, physical, session_store, text, Environment, HOST};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const IDENTITY: &str = include_str!("../../../../../../../../🔨️modules/🏃️process/🔖️identity/🧬️schema/🔣️.json");

pub(in super::super) struct Plan {
    directory: PathBuf,
    validate_waiter: OwnedJsonSchemaValidator,
}

fn protocol() -> &'static Value { &HOST["definitions"]["Protocol"]["const"] }

impl Plan {
    pub(in super::super) fn prepare(env: Environment<'_>) -> Option<Self> {
        let directory = if let Some(override_path) = env(text(&protocol()["directoryEnvironment"])).filter(|value| !value.is_empty()) {
            std::path::absolute(override_path).ok()?
        } else {
            super::super::store::cache_base(env)?.join("semio/host-capacity")
        };
        let mut schema = HOST.clone();
        schema["$ref"] = json!("#/definitions/Waiter");
        let validate_waiter = OwnedJsonSchemaValidator::compile(&schema.to_string()).ok()?;
        Some(Self { directory, validate_waiter })
    }

    pub(in super::super) fn update(&self, target: &str, top: bool, job: Option<&str>, mut check: impl FnMut() -> io::Result<()>) -> io::Result<bool> {
        if job.is_none() && !self.directory.exists() { return Ok(false); }
        check()?;
        fs::create_dir_all(&self.directory)?;
        let lock = physical::PhysicalLock::open(&self.directory.join(text(&protocol()["topMarksLockFile"])))?;
        let timeout = Duration::from_millis(protocol()["topMarksLockWaitMilliseconds"].as_u64().ok_or_else(invalid)?);
        let deadline = Instant::now() + timeout;
        while !lock.try_take(physical::PhysicalLockMode::Exclusive)? {
            check()?;
            if Instant::now() >= deadline { return Err(io::Error::from(io::ErrorKind::TimedOut)); }
            std::thread::sleep(Duration::from_millis(12));
        }
        let now = session_store::now();
        let file = self.directory.join(text(&protocol()["topMarksFile"]));
        let maximum = protocol()["maximumTopMarks"].as_u64().ok_or_else(invalid)? as usize;
        let ttl = protocol()["topMarkTtlMilliseconds"].as_u64().ok_or_else(invalid)?;
        let value = read(&file).unwrap_or_default();
        let mut marks: Vec<_> = session_store::rows(&value["marks"]).iter().filter(|row| row["target"].is_string()
            && row["atMs"].as_f64().is_some_and(|at| now as f64 - at < ttl as f64)).cloned().collect();
        let old = marks.len().saturating_sub(maximum);
        marks.drain(..old);
        let named = marks.iter().any(|row| row["target"] == target) || self.matches_live_waiter(target, now, &mut check)?;
        let mut targets: Vec<_> = job.into_iter().collect();
        if named && job != Some(target) { targets.push(target); }
        if targets.is_empty() { return Ok(named); }
        marks.retain(|row| !targets.contains(&text(&row["target"])));
        if top { marks.extend(targets.into_iter().map(|target| json!({"target":target,"atMs":now}))); }
        let kept = &marks[marks.len().saturating_sub(maximum)..];
        check()?;
        lock.verify()?;
        super::durable_replace(&file, &serde_json::to_vec(&json!({"version":1,"marks":kept}))?)?;
        Ok(named)
    }

    fn matches_live_waiter(&self, target: &str, now: u64, check: &mut impl FnMut() -> io::Result<()>) -> io::Result<bool> {
        let Ok(entries) = fs::read_dir(self.directory.join("queue")) else { return Ok(false); };
        let limits = &super::super::BUILD["hostCapacity"]["wait"];
        let stale = limits["pollMilliseconds"].as_u64().ok_or_else(invalid)?.saturating_mul(30);
        let identity: Value = serde_json::from_str(IDENTITY)?;
        let tolerance = identity["definitions"]["Policy"]["const"]["toleranceMilliseconds"].as_u64().ok_or_else(invalid)?;
        for entry in entries.filter_map(Result::ok) {
            check()?;
            if entry.path().extension().and_then(|value| value.to_str()) != Some("json") { continue; }
            let Some(row) = read(&entry.path()) else { continue; };
            if row["request"]["id"] != target && row["request"]["label"] != target && row["session"] != target { continue; }
            if !self.validate_waiter.is_valid_json(&row.to_string()) { continue; }
            let Some(modified) = entry.metadata().ok().and_then(|facts| facts.modified().ok()) else { continue; };
            if now.saturating_sub(session_store::milliseconds(modified)) > stale { continue; }
            let Some(pid) = row["pid"].as_u64().filter(|pid| session_store::alive(*pid)) else { continue; };
            if let Some(start) = row["startMs"].as_u64() {
                if session_store::usage::process_start(pid).is_some_and(|actual| actual.abs_diff(start) > tolerance) { continue; }
            }
            return Ok(true);
        }
        Ok(false)
    }
}

fn read(path: &Path) -> Option<Value> {
    let limit = protocol()["maximumFileBytes"].as_u64()?;
    let file = File::open(path).ok()?;
    let facts = file.metadata().ok()?;
    if !facts.is_file() || facts.len() > limit { return None; }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > limit { return None; }
    serde_json::from_slice(&bytes).ok()
}
