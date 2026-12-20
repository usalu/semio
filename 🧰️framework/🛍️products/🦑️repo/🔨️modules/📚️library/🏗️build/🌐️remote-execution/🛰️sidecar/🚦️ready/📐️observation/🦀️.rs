//! 🩺️ Reads worker readiness and recent results through the shared fleet store.

use semio_framework_filesystem_workspace::{IndexedRead,Workspace};
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Read};
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("readiness schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn limits() -> &'static Value { &SCHEMA["definitions"]["WorkerReadPolicy"]["const"] }
pub fn limit(key: &str) -> usize { limits()[key].as_u64().expect("worker read policy number") as usize }

pub fn valid_origin(name: &str) -> bool {
    name.len() <= 64 && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        && !name.ends_with(policy()["serverSuffix"].as_str().expect("server suffix"))
}

/// 📜️ An outcome summary from a worker's current stage journal.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recent {
    pub hours: usize,
    pub ok: u32,
    pub failed: u32,
    pub stalled: u32,
    pub timed_out: u32,
    pub seconds: f64,
}

/// 🚧️ The latest refusal and the worker's own localized explanation.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    pub code: String,
    pub en: String,
    pub de: String,
}

/// 🩹️ The degraded readiness a worker publishes: the failed stage and the capabilities no request may be given.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Degraded {
    pub stage: String,
    pub capabilities_withheld: Vec<String>,
}

/// 💓️ Fleet liveness based on both status and replica heartbeat age.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Liveness { Absent, Offline, Silent, Ready, Working, Idle }

/// 🖲️ The declared readiness projection consumed by fleet readers.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Worker {
    pub origin: String,
    pub platform: Option<String>,
    pub liveness: Liveness,
    pub recorded: Option<String>,
    pub stage: Option<String>,
    pub stage_index: u64,
    pub stage_count: u64,
    pub attempts: u64,
    pub record_age_seconds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_updated_ms: Option<u64>,
    pub heartbeat_age_seconds: Option<f64>,
    pub refusal: Option<Refusal>,
    pub fault: Option<String>,
    pub recent: Option<Recent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degraded: Option<Degraded>,
}

/// 📄️ Reads a bounded record from a regular file, even if it grows while being read.
pub fn read_record(path: &Path, maximum: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    bounded_record(path, maximum)?.read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= maximum).then_some(bytes)
}

fn bounded_record(path: &Path, maximum: u64) -> Option<io::Take<std::fs::File>> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > maximum { return None; }
    Some(std::fs::File::open(path).ok()?.take(maximum.saturating_add(1)))
}

/// 🛑️ Reads a bounded record while its observer is active, checking between buffer fills.
pub fn read_record_until(path: &Path, maximum: u64, cancelled: &dyn Fn() -> bool) -> Option<Vec<u8>> {
    if cancelled() { return None; }
    let mut reader = io::BufReader::new(bounded_record(path, maximum)?);
    let mut bytes = Vec::new();
    loop {
        if cancelled() { return None; }
        let chunk = match reader.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return None,
        };
        if chunk.is_empty() { break; }
        bytes.extend_from_slice(chunk);
        let length = chunk.len();
        reader.consume(length);
    }
    (!cancelled() && bytes.len() as u64 <= maximum).then_some(bytes)
}

fn record(file: &Path, maximum: usize) -> Value {
    read_record(file, maximum as u64).and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

fn age(now: u64, recorded: f64) -> f64 { (now as f64 - recorded).max(0.0) }
fn seconds(milliseconds: f64) -> f64 { (milliseconds / 1000.0).floor() }

fn readiness(origin: &str, status: &Value, heartbeat: Option<f64>, now: u64) -> Worker {
    let policy = policy();
    let heartbeat_age = heartbeat.map(|value| age(now, value));
    let record_age = status["updatedMs"].as_f64().filter(|value| value.is_finite()).map(|value| age(now, value));
    let record_updated_ms = (status["version"].as_f64() == Some(1.0) && status["origin"].as_str() == Some(origin))
        .then(|| status["updatedMs"].as_f64())
        .flatten()
        .filter(|value| value.fract() == 0.0 && (1.0..=9_007_199_254_740_991.0).contains(value))
        .map(|value| value as u64);
    let offline = policy["offlineMilliseconds"].as_f64().expect("offline age");
    let state = status["state"].as_str();
    let ready = status["ready"].as_bool();
    let beats = policy["silentBeatsMaximum"].as_f64().expect("silence beats");
    let beat = status["beatMilliseconds"].as_f64().filter(|value| value.is_finite() && *value > 0.0)
        .map_or_else(|| policy["statusHeartbeatMilliseconds"].as_f64().expect("status heartbeat"), |value| value.min(offline / beats));
    let owes_beat = ready == Some(false) && matches!(state, Some("running" | "waiting" | "backoff"))
        || ready == Some(true) && state == Some("ready") && status["refreshing"] == true;
    let liveness = match record_age {
        None => Liveness::Absent,
        Some(aged) if aged.min(heartbeat_age.unwrap_or(f64::INFINITY)) >= offline => Liveness::Offline,
        Some(aged) if owes_beat && (aged / beat).floor() >= beats => Liveness::Silent,
        Some(_) if ready == Some(true) => Liveness::Ready,
        Some(_) if owes_beat => Liveness::Working,
        Some(_) => Liveness::Idle,
    };
    let count = |key: &str| status[key].as_f64().filter(|value| value.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(value)).unwrap_or(0.0) as u64;
    let refusal = &status["refusal"];
    let refusal = [refusal["code"].as_str(), refusal["en"].as_str(), refusal["de"].as_str()];
    let refusal = match refusal {
        [Some(code), Some(en), Some(de)] => Some(Refusal { code: code.into(), en: en.into(), de: de.into() }),
        _ => None,
    };
    Worker {
        origin: origin.into(), platform: status["platform"].as_str().map(str::to_owned), liveness,
        recorded: record_age.and(state).map(str::to_owned), stage: status["stage"].as_str().map(str::to_owned),
        stage_index: count("stageIndex"), stage_count: count("stageCount"), attempts: count("attempts"),
        record_age_seconds: record_age.map(seconds), record_updated_ms, heartbeat_age_seconds: heartbeat_age.map(seconds), refusal,
        fault: status["fault"].as_str().filter(|text| !text.is_empty()).map(str::to_owned), recent: None,
        degraded: degraded(&status["degraded"]),
    }
}

fn degraded(record: &Value) -> Option<Degraded> {
    let stage = record["stage"].as_str()?;
    let known = SCHEMA["definitions"]["DegradedPolicy"]["const"]["capabilities"].as_array()?;
    let withheld = record["capabilitiesWithheld"].as_array()?.iter().filter_map(Value::as_str)
        .filter(|name| known.iter().any(|capability| capability == name))
        .map(str::to_owned).collect();
    Some(Degraded { stage: stage.to_owned(), capabilities_withheld: withheld })
}

fn recent(timings: &Value, stage: &str, now: u64) -> Option<Recent> {
    let hours = limit("recentHours");
    let since = now as f64 - hours as f64 * 3_600_000.0;
    let (mut ok, mut failed, mut stalled, mut timed_out, mut seconds) = (0, 0, 0, 0, 0.0);
    for run in timings["runs"].as_array().into_iter().flatten().filter(|row| row["stage"] == stage && row["endedMs"].as_f64().is_some_and(|end| end >= since)) {
        seconds += run["seconds"].as_f64().unwrap_or_default().max(0.0);
        match run["outcome"].as_str() {
            Some("ok") => ok += 1,
            Some("stalled") => stalled += 1,
            Some("stage-timeout") => timed_out += 1,
            _ => failed += 1,
        }
    }
    (ok + failed + stalled + timed_out > 0).then(|| Recent { hours, ok, failed, stalled, timed_out, seconds: seconds.round() })
}

/// 👁️ Reads the selected worker's current readiness and replica heartbeat.
pub fn observe(directory: &Path, name: &str, now: u64) -> Worker {
    let policy = policy();
    let status = record(&directory.join(policy["statusName"].as_str().expect("status name")), limit("maximumStatusBytes"));
    let heartbeat = policy["heartbeatNames"].as_array().expect("heartbeat files").iter().filter_map(Value::as_str)
        .filter_map(|file| std::fs::metadata(directory.join(file)).ok()?.modified().ok())
        .map(|time| time.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64).max();
    readiness(name, &status, heartbeat.map(|value| value as f64), now)
}

/// 🎯️ Checks the exact ordinary origin directory and its same-device readiness and heartbeat records.
pub fn observe_named(base: &Path, name: &str, now: u64) -> io::Result<Worker> {
    let absent = || readiness(name, &Value::Null, None, now);
    let convert = |error| io::Error::other(error);
    if !valid_origin(name) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid worker origin"));
    }
    match std::fs::symlink_metadata(base) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(absent()),
        Err(error) => return Err(error),
        Ok(_) => (),
    }
    let root = Workspace::new(base).map_err(convert)?;
    let identity = root.root_identity().map_err(convert)?;
    let unstopped = || false;
    let Some(directory) = root.entry_facts(name, &unstopped).map_err(convert)? else {return Ok(absent());};
    let original = directory.physical_identity();
    if !directory.directory || original.0 != identity.0 { return Err(io::Error::other("invalid worker directory")); }
    let paths = policy();
    let status_path = format!("{name}/{}", paths["statusName"].as_str().expect("status name"));
    let Some(status_stamp) = root.entry_facts(&status_path, &unstopped).map_err(convert)? else {return Ok(absent());};
    if status_stamp.directory || status_stamp.link_count() != 1 || status_stamp.physical_identity().0 != original.0 {
        return Err(io::Error::other("invalid worker readiness record"));
    }
    let mut bytes=Vec::new();
    if root.observe_entry_bytes(&status_path, limit("maximumStatusBytes") as u64, &status_stamp, &unstopped,
        &mut |chunk| bytes.extend_from_slice(chunk)).map_err(convert)?!=IndexedRead::Observed
    { return Err(io::Error::other("worker readiness changed while reading")); }
    let Ok(status) = serde_json::from_slice::<Value>(&bytes) else {return Ok(absent());};
    let platform = &SCHEMA["definitions"]["Status"]["properties"]["platform"]["enum"];
    if status["version"].as_f64() != Some(1.0) || status["origin"].as_str()!=Some(name)
        || !platform.as_array().expect("worker platforms").contains(&status["platform"])
        || status["ready"].as_bool().is_none()
    {return Ok(absent());}

    let mut heartbeat=None;
    for file in paths["heartbeatNames"].as_array().expect("heartbeat files").iter().filter_map(Value::as_str) {
        let path=format!("{name}/{file}");
        if let Some(facts)=root.entry_facts(&path,&unstopped).map_err(convert)? {
            if facts.directory || facts.link_count()!=1 || facts.physical_identity().0!=original.0 {
                return Err(io::Error::other("invalid worker heartbeat record"));
            }
            if let Some(modified)=facts.modified.and_then(|time|time.duration_since(UNIX_EPOCH).ok()) {
                heartbeat=Some(heartbeat.unwrap_or(0.0_f64).max(modified.as_millis() as f64));
            }
        }
    }
    let unchanged = root.entry_facts(name,&unstopped).map_err(convert)?
        .is_some_and(|entry| entry.directory && entry.physical_identity()==original)
        && root.entry_facts(&status_path,&unstopped).map_err(convert)?.as_ref()==Some(&status_stamp)
        && Workspace::new(base).and_then(|current|current.root_identity()).map_err(convert)?==identity;
    if !unchanged { return Err(io::Error::other("worker directory changed while reading")); }
    Ok(readiness(name,&status,heartbeat,now))
}

/// 📒️ Reads the selected stage's bounded published outcome journal.
pub fn recent_of(directory: &Path, stage: &str, now: u64) -> Option<Recent> {
    let name = policy()["timingsName"].as_str().expect("timings name");
    recent(&record(&directory.join(name), limit("maximumTimingsBytes")), stage, now)
}
