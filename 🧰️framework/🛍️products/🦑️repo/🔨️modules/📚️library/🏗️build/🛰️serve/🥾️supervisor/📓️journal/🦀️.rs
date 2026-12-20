//! 📓️ Publishes one private native supervisor journal and custody receipt.

use super::{Receipt, Streams, NAME, run};
use super::super::journal::POLICY;
use semio_framework_process_identity::observe;
use semio_framework_process_owned_child::{Observed, Stop};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{atomic::{AtomicBool, Ordering}, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[path = "📡️monitor/🦀️.rs"]
mod monitor;
use monitor::{Capture, State};
pub(in super::super) use monitor::Monitoring;

#[path = "🔐️directory/🦀️.rs"]
mod directory;
use directory::Directory;
#[cfg(test)]
pub(super) use directory::fixture_directory;

#[path = "🛑️intent/🦀️.rs"]
mod intent;
pub(in super::super) use intent::request as request_stop;

#[path = "📤️adoption/🦀️.rs"]
mod adoption;
pub(in super::super) use adoption::{observe_generation, prepare_root, retire_generation, Generation};

fn custody_file() -> &'static str { POLICY["stopCustodyFile"].as_str().expect("serve custody filename") }

fn now() -> io::Result<u64> {
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_err(io::Error::other)?;
    u64::try_from(at.as_millis()).map_err(io::Error::other)
}

struct Journal {
    directory: Directory,
    file: File,
    log: PathBuf,
    log_file: File,
    started: bool,
    stopped: bool,
    next_beat: Instant,
    next_stop: Instant,
    custody_digest: Option<String>,
}

impl Journal {
    fn create(directory: &Path) -> io::Result<Self> {
        let parent = directory.parent().ok_or_else(|| io::Error::other("Private serve parent required"))?;
        let leaf = directory.file_name().and_then(std::ffi::OsStr::to_str)
            .ok_or_else(|| io::Error::other("Physical serve directory name required"))?;
        let owned = Directory::open(parent)?.create(leaf)?;
        let log_name = POLICY["logFile"].as_str().expect("serve log filename");
        let log = directory.join(log_name);
        let log_file = owned.file(log_name)?;
        log_file.sync_all()?;
        let file = owned.file(POLICY["journalFile"].as_str().expect("serve journal filename"))?;
        owned.sync()?;
        Ok(Self { directory: owned, file, log, log_file, started: false, stopped: false, next_beat: Instant::now(), next_stop: Instant::now(), custody_digest: None })
    }

    fn emit(&mut self, event: &Value) -> io::Result<()> {
        serde_json::to_writer(&mut self.file, event)?;
        self.file.write_all(b"\n")?;
        self.file.sync_all()
    }

    fn start(&mut self, name: &str, argv: &[String], at: u64, supervisor_pid: u32) -> io::Result<()> {
        if self.started { return Ok(()); }
        self.emit(&json!({"kind":"started","atMs":at,"name":name,"argv":argv,"supervisorPid":supervisor_pid,"logFile":self.log}))?;
        self.started = true;
        Ok(())
    }

    fn heartbeat(&mut self, force: bool) -> io::Result<()> {
        let current = Instant::now();
        if !force && current < self.next_beat { return Ok(()); }
        let staged = ".heartbeat-stage";
        let target = POLICY["heartbeatFile"].as_str().unwrap();
        let result = (|| {
            let mut file = self.directory.file(staged)?;
            write!(file, "{}", now()?)?;
            drop(file);
            self.directory.publish(staged, target, true)
        })();
        if result.is_err() { let _ = self.directory.remove(staged); }
        self.next_beat = current + Duration::from_millis(POLICY["heartbeatMilliseconds"].as_u64().unwrap());
        result
    }

    fn stop_requested(&mut self) -> io::Result<()> {
        if !self.stopped {
            self.emit(&json!({"kind":"stop-requested","atMs":now()?}))?;
            self.stopped = true;
        }
        Ok(())
    }

    fn stop_intent(&mut self) -> Option<Stop> {
        let digest = self.custody_digest.as_deref()?;
        let current = Instant::now();
        if current < self.next_stop { return None; }
        self.next_stop = current + Duration::from_millis(POLICY["pollMilliseconds"].as_u64().unwrap());
        intent::requested(&self.directory, digest).then_some(Stop::Terminate)
    }

    fn publish_custody(&mut self, receipt: &Receipt) -> io::Result<()> {
        let staged = ".custody-stage";
        let mut file = self.directory.file(staged)?;
        let result = (|| {
            let mut bytes = serde_json::to_vec(receipt)?;
            bytes.push(b'\n');
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            self.directory.publish(staged, custody_file(), false)?;
            self.directory.sync()?;
            self.custody_digest = Some(semio_framework_hash::sha256_hex(&bytes));
            Ok(())
        })();
        if result.is_err() { let _ = self.directory.remove(staged); }
        result
    }
}

/// 🧷️ Records one private launch; the original process owner retains and reaps its child.
pub(in super::super) fn run_journaled(
    directory: &Path, name: &str, mut command: Command, stop: &impl Fn() -> Option<Stop>,
    monitoring: Option<Monitoring<'_>>, attach: impl FnOnce(Streams) -> io::Result<()>,
) -> io::Result<Observed<ExitStatus>> {
    if !NAME.is_match(name) { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Valid serve name required")); }
    let argv: Vec<String> = std::iter::once(command.get_program()).chain(command.get_args())
        .map(|part| part.to_str().map(str::to_owned))
        .collect::<Option<_>>().ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"Unicode serve arguments required"))?;
    let supervisor = observe(u64::from(std::process::id())).ok_or_else(||io::Error::other("Live native supervisor required"))?;
    let mut journal = Journal::create(directory)?;
    journal.heartbeat(true)?;
    let capture = monitoring.map(Capture::new);
    if capture.is_some() {
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
            .env(POLICY["supervisorEnvironment"].as_str().unwrap(), "1");
    }
    let state = Mutex::new(State { journal, capture, error: None });
    let exited = AtomicBool::new(false);
    let expired = std::cell::Cell::new(false);
    let check = || {
        let requested = stop();
        let mut state = state.lock().unwrap();
        let State { journal, capture, error } = &mut *state;
        if error.is_some() || expired.get() { return Some(Stop::Terminate); }
        let requested = requested.or_else(|| journal.stop_intent());
        let update = (|| {
            journal.heartbeat(false)?;
            if requested.is_some() && journal.started {
                if let Some(capture) = capture.as_mut() { capture.settle(); }
                journal.stop_requested()?;
            }
            if requested.is_none() && journal.started && !journal.stopped {
                if let Some(capture) = capture { expired.set(capture.tick(journal)?); }
            }
            Ok::<_, io::Error>(())
        })();
        if let Err(failure) = update {
            *error = Some(failure);
            return Some(Stop::Terminate);
        }
        if expired.get() { Some(Stop::Terminate) } else { requested }
    };
    let settled = std::thread::scope(|scope| {
        let settled = run(name, command, &check, |receipt, mut streams| {
            let (at, supervisor_pid, child_pid) = receipt.journal_births();
            let child_pid = child_pid.ok_or_else(|| io::Error::other("Live native child required"))?;
            let stdout;
            let stderr;
            {
                let mut state = state.lock().unwrap();
                state.journal.start(name, &argv, at, supervisor_pid)?;
                state.journal.emit(&json!({"kind":"spawned","atMs":now()?,"childPid":child_pid}))?;
                if let Some(capture) = state.capture.as_mut() {
                    capture.started = Instant::now();
                    stdout = streams.stdout.take();
                    stderr = streams.stderr.take();
                } else {
                    stdout = None;
                    stderr = None;
                }
            }
            attach(streams)?;
            state.lock().unwrap().journal.publish_custody(&receipt)?;
            if let Some(pipe) = stdout {
                let (state, exited) = (&state, &exited);
                scope.spawn(move || monitor::pump(pipe, state, exited));
            }
            if let Some(pipe) = stderr {
                let (state, exited) = (&state, &exited);
                scope.spawn(move || monitor::pump(pipe, state, exited));
            }
            Ok(())
        });
        exited.store(true, Ordering::Release);
        settled
    });
    let State { mut journal, capture, error } = state.into_inner().unwrap();
    let owned_child_seen = journal.started;
    journal.start(name, &argv, supervisor.now_ms, std::process::id())?;
    if matches!(&settled, Ok(Observed::BeforeStart(_))) {
        journal.publish_custody(&Receipt::before_start(name, supervisor))?;
    }
    if let Some(error) = &error {
        journal.emit(&json!({"kind":"failed","atMs":now()?,"reason":"log-unwritable","line":error.to_string()}))?;
    }
    match &settled {
        Err(settle_error) if error.is_none() => {
            let reason = if owned_child_seen { "exited" } else { "spawn-error" };
            journal.emit(&json!({"kind":"failed","atMs":now()?,"reason":reason,"line":settle_error.to_string()}))?;
        }
        Err(_) => (),
        Ok(outcome) => {
            let cancelled = matches!(outcome, Observed::BeforeStart(_) | Observed::Reaped { reason: Some(_), .. });
            if cancelled && error.is_none() && !expired.get() { journal.stop_requested()?; }
            let code = match outcome { Observed::Reaped { observation, .. } => observation.code(), Observed::BeforeStart(_) => None };
            let line = capture.as_ref().map(Capture::last).unwrap_or_default();
            journal.emit(&json!({"kind":"exited","atMs":now()?,"code":code,"line":line}))?;
        }
    }
    journal.log_file.sync_all()?;
    journal.heartbeat(true)?;
    if let Some(error) = error { Err(error) } else { settled }
}
