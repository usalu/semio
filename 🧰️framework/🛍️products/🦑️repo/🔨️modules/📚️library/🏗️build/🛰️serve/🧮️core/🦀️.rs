//! 🚦️ Replays the local serve journal into the authored supervisor record.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use semio_framework_filesystem_workspace::{ObservedDirectory, OpenedFile};
use std::io::{self, BufRead, BufReader, Read};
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

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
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
#[derive(Clone, Default, Serialize)]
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
    #[serde(skip)]
    exit_recorded: bool,
    stop_requested: bool,
    #[serde(skip_serializing_if="Option::is_none")]
    log_bytes: Option<u64>,
}

impl Record {
    pub(super) fn name(&self) -> &str { &self.name }
    pub(super) fn phase(&self) -> Phase { self.phase }
    pub(super) fn started_at_ms(&self) -> u64 { self.started_at_ms }
    pub(super) fn supervisor_pid(&self) -> Option<i64> { self.supervisor_pid }
    pub(super) fn child_pid(&self) -> Option<i64> { self.child_pid }
    pub(super) fn log_file(&self) -> Option<&str> { self.log_file.as_deref() }
    pub(super) fn url(&self) -> Option<&str> { self.url.as_deref() }
    pub(super) fn first_failure(&self) -> Option<&str> { self.first_failure.as_deref() }
    pub(super) fn failure(&self) -> Option<&str> { self.failure.as_deref() }
    pub(super) fn exit_code(&self) -> Option<i64> { self.exit_code }
    pub(super) fn exited(&self) -> bool { self.exit_recorded }
    pub(super) fn argv(&self) -> &[String] { &self.argv }
    pub(super) fn log_bytes(&self) -> Option<u64> { self.log_bytes }
    pub(super) fn measure_log(&mut self, length: u64) { self.log_bytes = Some(length); }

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

impl Record {
    fn apply(&mut self, event: &Event) {
        match event.kind {
            EventKind::Started if self.version == 0 => {
                self.version = 1;
                self.name = event.name.clone().unwrap_or_default();
                self.argv = event.argv.clone().unwrap_or_default();
                self.started_at_ms = event.at_ms;
                self.supervisor_pid = event.supervisor_pid;
                self.log_file = event.log_file.clone();
            }
            EventKind::Spawned => self.child_pid = event.child_pid,
            EventKind::Output if self.phase == Phase::Starting => self.phase = Phase::Building,
            EventKind::Ready if !self.phase.terminal() && self.phase != Phase::Ready => {
                self.phase = Phase::Ready;
                self.url = event.url.clone();
                self.ready_at_ms = Some(event.at_ms);
            }
            EventKind::FailureLine => self.capture_failure(event.line.as_deref()),
            EventKind::StopRequested => self.stop_requested = true,
            EventKind::Failed if !self.phase.terminal() => {
                self.fail(event.reason.as_deref().unwrap_or("exited"), event.at_ms);
                self.capture_failure(event.line.as_deref());
            }
            EventKind::Exited => {
                self.exit_recorded = true;
                self.ended_at_ms.get_or_insert(event.at_ms);
                self.exit_code = self.exit_code.or(event.code);
                if !self.phase.terminal() {
                    if self.stop_requested {
                        self.phase = Phase::Stopped;
                    } else {
                        self.phase = Phase::Failed;
                        self.failure = Some("exited".into());
                        self.capture_failure(event.line.as_deref());
                    }
                }
            }
            _ => {}
        }
    }

    fn finish(mut self, facts: Facts, stale_ms: u64) -> Option<Self> {
        if self.version == 0 { return None; }
        self.heartbeat_at_ms = facts.heartbeat_at_ms;
        let last = facts.heartbeat_at_ms.unwrap_or(self.started_at_ms);
        if !self.phase.terminal() && (!facts.supervisor_alive || facts.now_ms.saturating_sub(last) > stale_ms) {
            if self.stop_requested {
                self.phase = Phase::Stopped;
                self.ended_at_ms = Some(facts.now_ms);
            } else {
                self.fail("supervisor-lost", facts.now_ms);
            }
        }
        Some(self)
    }

    pub(super) fn observe(self, now_ms: u64, heartbeat: impl FnOnce() -> Option<u64>, alive: impl FnOnce(u64) -> bool) -> Option<Self> {
        if self.version == 0 { return None; }
        let heartbeat_at_ms = heartbeat();
        let supervisor_alive = self.supervisor_pid.and_then(|pid| u64::try_from(pid).ok())
            .filter(|pid| *pid > 0).is_some_and(alive);
        let stale = POLICY["staleHeartbeatMilliseconds"].as_u64().expect("serve heartbeat limit");
        self.finish(Facts { now_ms, heartbeat_at_ms, supervisor_alive }, stale)
    }
}

/// 🧮️ Applies the serve journal in order and resolves lost supervision from the observed heartbeat.
#[cfg(test)]
pub(super) fn fold(events: &[Event], facts: Facts, stale_ms: u64) -> Option<Record> {
    let mut record = Record::default();
    for event in events { record.apply(event); }
    record.finish(facts, stale_ms)
}

/// 📖️ Reads one local journal and heartbeat without mutating the supervisor or its log.
pub(super) fn read(directory: &Path, now_ms: u64, alive: impl FnOnce(u64) -> bool) -> Option<Record> {
    read_held(&ObservedDirectory::open(directory).ok()?, directory, now_ms, alive)
}

/// 🧷️ Reports the originally observed generation while its public name can change.
pub(super) fn read_held(held: &ObservedDirectory, directory: &Path, now_ms: u64,
    alive: impl FnOnce(u64) -> bool) -> Option<Record> {
    let mut record = observe(held, now_ms, alive)?;
    describe(held, directory, &mut record);
    Some(record)
}

/// 📊️ Adds generation-local log measurements and a path when the public name still agrees.
pub(super) fn describe(held: &ObservedDirectory, directory: &Path, record: &mut Record) {
    let log_file = POLICY["logFile"].as_str().expect("serve log filename");
    record.measure_log(held.open_file(log_file).ok().flatten().and_then(|file| file.byte_len().ok()).unwrap_or_default());
    if record.log_file().is_some() {
        let named = ObservedDirectory::open(directory).ok().and_then(|opened| opened.identity().ok());
        let is_named = held.identity().is_ok_and(|identity| named == Some(identity));
        record.log_file = is_named.then(|| directory.join(log_file)).and_then(|path| path.to_str().map(str::to_owned));
    }
}

/// 📎️ Projects the journal and heartbeat under one originally observed generation.
pub(super) fn observe(held: &ObservedDirectory, now_ms: u64, alive: impl FnOnce(u64) -> bool) -> Option<Record> {
    let source = held.open_file(POLICY["journalFile"].as_str().expect("serve journal filename")).ok()??;
    read_journal(source).ok()?.observe(now_ms, || heartbeat(held), alive)
}

fn heartbeat(held: &ObservedDirectory) -> Option<u64> {
    let source = held.open_file(POLICY["heartbeatFile"].as_str().expect("serve heartbeat filename")).ok()??;
    bounded_heartbeat(source)
}

fn journal_limit() -> u64 {
    POLICY["maximumJournalBytes"].as_u64().expect("serve journal limit")
}

#[derive(Default)]
struct EventReader {
    bytes: u64,
    partial: Vec<u8>,
}

impl EventReader {
    fn consume(&mut self, stream: impl BufRead, maximum: u64, complete_only: bool,
        cancelled: &dyn Fn() -> bool, mut visit: impl FnMut(&[u8])) -> io::Result<()> {
        let remaining = maximum.checked_sub(self.bytes).ok_or(io::ErrorKind::InvalidData)?;
        let mut stream = stream.take(remaining.saturating_add(1));
        loop {
            if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
            let bytes = match stream.fill_buf() {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => result?,
            };
            if bytes.is_empty() {
                if !complete_only && !self.partial.is_empty() {
                    visit(&self.partial);
                    self.partial.clear();
                }
                return Ok(());
            }
            let newline = bytes.iter().position(|byte| *byte == b'\n');
            let count = newline.map_or(bytes.len(), |index| index + 1);
            self.bytes += count as u64;
            if self.bytes > maximum { return Err(io::ErrorKind::InvalidData.into()); }
            self.partial.extend_from_slice(&bytes[..count]);
            stream.consume(count);
            if newline.is_some() {
                visit(&self.partial);
                self.partial.clear();
            }
        }
    }
}

fn apply_line(record: &mut Record, wire: &[u8]) {
    if let Ok(event) = serde_json::from_slice(wire) { record.apply(&event); }
}

fn scan(reader: impl Read, maximum: u64) -> io::Result<Record> {
    let mut record = Record::default();
    let bounded = BufReader::new(reader.take(maximum.saturating_add(1)));
    EventReader::default().consume(bounded, maximum, false, &|| false, |line| apply_line(&mut record, line))?;
    Ok(record)
}

/// 📜️ Folds a bounded stream of local events before any liveness observation.
pub(super) fn read_journal(reader: impl Read) -> io::Result<Record> {
    scan(reader, journal_limit())
}

struct GrowingJournal {
    source: BufReader<io::Take<OpenedFile>>,
    reader: EventReader,
    record: Record,
}

/// 🧷️ Follows an append-only journal and its heartbeat under one physical generation.
pub(super) struct Watch {
    held: ObservedDirectory,
    journal: Option<GrowingJournal>,
}

impl Watch {
    pub(super) fn new(held: ObservedDirectory) -> Self {
        Self { held, journal: None }
    }

    pub(super) fn held(&self) -> &ObservedDirectory { &self.held }

    pub(super) fn observe(&mut self, now_ms: u64, alive: impl FnOnce(u64) -> bool,
        cancelled: &dyn Fn() -> bool) -> io::Result<Option<Record>> {
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        if self.journal.is_none() {
            let name = POLICY["journalFile"].as_str().expect("serve journal filename");
            let Some(source) = self.held.open_file(name).map_err(io::Error::other)? else { return Ok(None); };
            let source = BufReader::new(source.take(journal_limit() + 1));
            self.journal = Some(GrowingJournal { source, reader: EventReader::default(), record: Record::default() });
        }
        let GrowingJournal { source, reader, record } = self.journal.as_mut().expect("opened serve journal");
        let length = source.get_ref().get_ref().byte_len()?;
        let limit = journal_limit();
        if length < reader.bytes || length > limit {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Serve journal length is outside the append-only extent"));
        }
        if length != reader.bytes {
            reader.consume(source, limit, true, cancelled, |line| apply_line(record, line))?;
        }
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        Ok(record.clone().observe(now_ms, || heartbeat(&self.held), alive))
    }
}

pub(super) const HEARTBEAT_MAXIMUM_BYTES: u64 = 64;

/// 🕰️ Decodes the supervisor's bounded heartbeat stamp.
pub(super) fn parse_heartbeat(bytes: &[u8]) -> Option<u64> {
    if bytes.len() as u64 > HEARTBEAT_MAXIMUM_BYTES { return None; }
    std::str::from_utf8(bytes).ok()?.trim().parse::<u64>().ok().filter(|value| *value > 0)
}

fn bounded_heartbeat(file: impl Read) -> Option<u64> {
    let mut bytes = Vec::new();
    file.take(HEARTBEAT_MAXIMUM_BYTES + 1).read_to_end(&mut bytes).ok()?;
    parse_heartbeat(&bytes)
}

#[cfg(test)]
#[path = "../🧪️tests/🚦️journal/🦀️.rs"]
mod tests;
