//! 🚦️ Replays the local serve journal into the authored supervisor record.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

pub(super) static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("serve schema"));
pub(super) static POLICY: LazyLock<&Value> = LazyLock::new(|| &SCHEMA["definitions"]["Policy"]["const"]);

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum EventKind {
    Started,
    Spawned,
    Output,
    Ready,
    FailureLine,
    Failed,
    StopRequested,
    Exited,
    #[serde(other)]
    Other,
}

/// 📜️ One durable event, with unrelated event kinds ignored.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Event {
    kind: EventKind,
    at_ms: u64,
    name: Option<String>,
    argv: Option<Vec<String>>,
    supervisor_pid: Option<i64>,
    child_pid: Option<i64>,
    log_file: Option<String>,
    url: Option<String>,
    line: Option<String>,
    reason: Option<String>,
    code: Option<i64>,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Phase {
    #[default]
    Starting,
    Building,
    Ready,
    Failed,
    Stopped,
}

impl Phase {
    fn terminal(self) -> bool {
        matches!(self, Self::Failed | Self::Stopped)
    }
}

/// 📋️ The machine-facing record shared by status, wait and list.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Record {
    version: u8,
    name: String,
    phase: Phase,
    argv: Vec<String>,
    started_at_ms: u64,
    supervisor_pid: Option<i64>,
    child_pid: Option<i64>,
    log_file: Option<String>,
    url: Option<String>,
    first_failure: Option<String>,
    failure: Option<String>,
    heartbeat_at_ms: Option<u64>,
    ready_at_ms: Option<u64>,
    ended_at_ms: Option<u64>,
    exit_code: Option<i64>,
    stop_requested: bool,
    #[serde(skip_serializing_if="Option::is_none")]
    log_bytes: Option<u64>,
}

impl Record {
    pub(super) fn name(&self) -> &str { &self.name }
    pub(super) fn phase(&self) -> Phase { self.phase }
    #[cfg(test)]
    pub(super) fn started_at_ms(&self) -> u64 { self.started_at_ms }
    #[cfg(test)]
    pub(super) fn supervisor_pid(&self) -> Option<i64> { self.supervisor_pid }
    #[cfg(test)]
    pub(super) fn child_pid(&self) -> Option<i64> { self.child_pid }
    pub(super) fn log_file(&self) -> Option<&str> { self.log_file.as_deref() }
    pub(super) fn url(&self) -> Option<&str> { self.url.as_deref() }
    pub(super) fn first_failure(&self) -> Option<&str> { self.first_failure.as_deref() }
    pub(super) fn failure(&self) -> Option<&str> { self.failure.as_deref() }
    pub(super) fn exit_code(&self) -> Option<i64> { self.exit_code }
    pub(super) fn log_bytes(&self) -> Option<u64> { self.log_bytes }

    fn capture_failure(&mut self, line: Option<&str>) {
        if self.first_failure.is_none() {
            self.first_failure = line.filter(|line| !line.is_empty()).map(str::to_owned);
        }
    }

    fn fail(&mut self, reason: &str, at_ms: u64) {
        self.phase = Phase::Failed;
        self.failure = Some(reason.into());
        self.ended_at_ms = Some(at_ms);
    }
}

/// 💓️ The live observations used to interpret a journal that has no terminal event.
pub(super) struct Facts {
    pub now_ms: u64,
    pub heartbeat_at_ms: Option<u64>,
    pub supervisor_alive: bool,
}

/// 🧮️ Applies the serve journal in order and resolves lost supervision from the observed heartbeat.
pub(super) fn fold(events: &[Event], facts: Facts, stale_ms: u64) -> Option<Record> {
    let started = events.iter().find(|event| event.kind == EventKind::Started)?;
    let mut record = Record {
        version: 1,
        name: started.name.clone().unwrap_or_default(),
        argv: started.argv.clone().unwrap_or_default(),
        started_at_ms: started.at_ms,
        supervisor_pid: started.supervisor_pid,
        log_file: started.log_file.clone(),
        heartbeat_at_ms: facts.heartbeat_at_ms,
        ..Record::default()
    };
    for event in events {
        match event.kind {
            EventKind::Spawned => record.child_pid = event.child_pid,
            EventKind::Output if record.phase == Phase::Starting => record.phase = Phase::Building,
            EventKind::Ready if !record.phase.terminal() && record.phase != Phase::Ready => {
                record.phase = Phase::Ready;
                record.url = event.url.clone();
                record.ready_at_ms = Some(event.at_ms);
            }
            EventKind::FailureLine => record.capture_failure(event.line.as_deref()),
            EventKind::StopRequested => record.stop_requested = true,
            EventKind::Failed if !record.phase.terminal() => {
                record.fail(event.reason.as_deref().unwrap_or("exited"), event.at_ms);
                record.capture_failure(event.line.as_deref());
            }
            EventKind::Exited => {
                record.ended_at_ms.get_or_insert(event.at_ms);
                record.exit_code = record.exit_code.or(event.code);
                if !record.phase.terminal() {
                    if record.stop_requested {
                        record.phase = Phase::Stopped;
                    } else {
                        record.phase = Phase::Failed;
                        record.failure = Some("exited".into());
                        record.capture_failure(event.line.as_deref());
                    }
                }
            }
            _ => {}
        }
    }
    let last = facts.heartbeat_at_ms.unwrap_or(started.at_ms);
    if !record.phase.terminal() && (!facts.supervisor_alive || facts.now_ms.saturating_sub(last) > stale_ms) {
        if record.stop_requested {
            record.phase = Phase::Stopped;
            record.ended_at_ms = Some(facts.now_ms);
        } else {
            record.fail("supervisor-lost", facts.now_ms);
        }
    }
    Some(record)
}

/// 📖️ Reads one local journal and heartbeat without mutating the supervisor or its log.
pub(super) fn read(directory: &Path, now_ms: u64, alive: impl FnOnce(u64) -> bool) -> Option<Record> {
    let path = |key| directory.join(POLICY[key].as_str().expect("serve policy file"));
    let maximum = POLICY["maximumJournalBytes"].as_u64().expect("serve journal limit");
    let mut bytes = Vec::new();
    File::open(path("journalFile")).ok()?.take(maximum + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > maximum { return None; }
    let mut record = project(&bytes, now_ms, || bounded_heartbeat(&path("heartbeatFile")), alive)?;
    record.log_bytes = Some(record.log_file.as_deref().and_then(|path| fs::metadata(path).ok()).map_or(0, |info| info.len()));
    Some(record)
}

/// 🧮️ Projects bounded journal bytes and the corresponding supervisor observation.
pub(super) fn project(
    bytes: &[u8], now_ms: u64, heartbeat: impl FnOnce() -> Option<u64>, alive: impl FnOnce(u64) -> bool,
) -> Option<Record> {
    let events: Vec<Event> = bytes.split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice(line).ok()).collect();
    let started = events.iter().find(|event| event.kind == EventKind::Started)?;
    let heartbeat_at_ms = heartbeat();
    let supervisor_alive = started.supervisor_pid.and_then(|pid| u64::try_from(pid).ok())
        .filter(|pid| *pid > 0).is_some_and(alive);
    let stale = POLICY["staleHeartbeatMilliseconds"].as_u64().expect("serve heartbeat limit");
    fold(&events, Facts { now_ms, heartbeat_at_ms, supervisor_alive }, stale)
}

pub(super) const HEARTBEAT_MAXIMUM_BYTES: u64 = 64;

/// 🕰️ Decodes the supervisor's bounded heartbeat stamp.
pub(super) fn parse_heartbeat(bytes: &[u8]) -> Option<u64> {
    if bytes.len() as u64 > HEARTBEAT_MAXIMUM_BYTES { return None; }
    std::str::from_utf8(bytes).ok()?.trim().parse::<u64>().ok().filter(|value| *value > 0)
}

fn bounded_heartbeat(path: &Path) -> Option<u64> {
    let mut bytes = Vec::new();
    File::open(path).ok()?.take(HEARTBEAT_MAXIMUM_BYTES + 1).read_to_end(&mut bytes).ok()?;
    parse_heartbeat(&bytes)
}

#[cfg(test)]
#[path = "../🧪️tests/🚦️journal/🦀️.rs"]
mod tests;
