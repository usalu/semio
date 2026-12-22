//! 🌱️ Client of the native capacity growth worker: books a supplementary `cargo-growth` reservation (priority batch) in the fair queue of the host capacity gate and holds it until released.
//! The worker is the `repo` binary itself (`--hold-capacity-growth-v1 <id> <extra> <floor>`), so the queue, the rows, the writer and the child custody stay the gate's own code.
//! @see ../🌱️growth-worker/🟦️.ts (`holdPhysicalGrowthV1`, the TypeScript twin and oracle)
//! @see ../🚪️selection/growth.rs (the worker this client starts)
//! @see ../🧬️schema/ledger.json (`GrowthReady`, `GrowthStop`)

use semio_framework_capacity_schema::DOCUMENT;
use serde_json::Value;
use std::hash::{BuildHasher, RandomState};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

static LEDGER: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/ledger.json")).expect("ledger contract"));
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// 📜️ A text of the host capacity protocol (`Protocol.const`), e.g. the names of its environment variables.
pub fn protocol(name: &str) -> &'static str { DOCUMENT["definitions"]["Protocol"]["const"][name].as_str().expect("capacity protocol text") }
fn limit(name: &str) -> u64 { DOCUMENT["definitions"]["Limits"]["const"][name].as_u64().expect("capacity limit") }
fn pause() -> Duration { Duration::from_millis(20) }

/// 🔤️ Whether a text is a capacity identifier (`Grant.id`): 8 to 32 letters, digits, `_` or `-`.
pub fn valid_id(text: &str) -> bool { (8..=32).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')) }

/// 🆔️ A fresh capacity identifier of 22 hex characters.
pub fn new_id() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let seed = (nanos, std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed));
    format!("{:016x}{:016x}", RandomState::new().hash_one(seed), RandomState::new().hash_one((seed, 1u8)))[..22].to_owned()
}

/// 🏷️ The label of a supplemental booking: `unit-growth`, or `unit-growth:<parent grant>` beside a valid parent.
pub fn label(parent: Option<&str>) -> String { parent.filter(|id| valid_id(id)).map_or_else(|| "unit-growth".into(), |id| format!("unit-growth:{id}")) }

/// 🗣️ Receives one line of the worker or of the client.
pub type Say = Arc<dyn Fn(&str) + Send + Sync>;
/// 🛑️ Whether the asker gave up.
pub type Stop = Arc<dyn Fn() -> bool + Send + Sync>;
/// 🚀️ Starts the worker with its operands (`--hold-capacity-growth-v1 <id> <extra> <floor> [<session> <weight>]`).
pub type Launch = Arc<dyn Fn(&[String]) -> std::io::Result<Child> + Send + Sync>;
/// 🔎️ Whether the ledger row of the worker `pid` proves a booking of `megabytes` under `id` and `label`.
pub type Attest = Arc<dyn Fn(&str, u32, u64, &str) -> bool + Send + Sync>;

/// 🙋️ One request of extra memory: the unit it is for, the extra and its least acceptable part, how long to wait, and the ways to say and to stop.
#[derive(Clone)]
pub struct Ask { pub unit: String, pub extra_megabytes: u64, pub floor_megabytes: Option<u64>, pub wait: Duration, pub cancelled: Stop, pub write: Say }

/// 🚫️ Why no booking was made: the asker gave up, the wait ended, or the parent rebuild capacity could not be verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal { Cancelled, Timeout, Authentication }

/// 💥️ How one attempt failed: a refusal, a worker that answered wrongly, or one that ended without a booking (to be started again).
#[derive(Debug, PartialEq, Eq)]
pub enum Failure { Refused(Refusal), Invalid(String), Exited(String) }

fn invalid_text() -> String { "Invalid native capacity growth response. / Ungültige Antwort zur nativen Wachstumskapazität.".into() }
fn exit_message(status: &str) -> String { format!("Native capacity growth worker exited ({status}). / Nativer Prozess für Wachstumskapazität wurde beendet ({status}).") }

enum Frame { Ready(String, u64), Invalid, Closed }

/// 🎟️ A held booking: it lasts until it is released or dropped; `revoked` tells when the gate or the worker took it back.
pub struct Held { pub megabytes: u64, stdin: Option<ChildStdin>, child: Option<Child>, ending: Arc<AtomicBool>, revoked: Option<Receiver<String>>, reap: Duration }

impl std::fmt::Debug for Held {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_struct("Held").field("megabytes", &self.megabytes).finish_non_exhaustive() }
}

impl Held {
    /// 📣️ The channel that yields why the booking was revoked; it ends silently on release.
    pub fn take_revoked(&mut self) -> Option<Receiver<String>> { self.revoked.take() }
    /// 🔓️ Gives the booking back: closes the worker input and lets it withdraw without blocking the caller.
    pub fn release(self) { drop(self); }
}

fn reap(mut child: Child, within: Duration) {
    let end = Instant::now() + within;
    while child.try_wait().ok().flatten().is_none() {
        if Instant::now() >= end { let _ = child.kill(); let _ = child.wait(); return; }
        std::thread::sleep(Duration::from_millis(10));
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.ending.store(true, Ordering::Release);
        drop(self.stdin.take());
        if let Some(child) = self.child.take() { let within = self.reap; let _ = std::thread::Builder::new().name("capacity-growth-reap".into()).spawn(move || reap(child, within)); }
    }
}

enum Line { Text(String), Overlong, End }

fn next_line(reader: &mut impl BufRead, maximum: u64) -> Line {
    let mut bytes = Vec::new();
    match reader.by_ref().take(maximum + 1).read_until(b'\n', &mut bytes) {
        Ok(0) | Err(_) => Line::End,
        Ok(_) if bytes.last() != Some(&b'\n') => if bytes.len() as u64 > maximum { Line::Overlong } else { Line::End },
        Ok(_) => String::from_utf8(bytes).map_or(Line::Overlong, |text| Line::Text(text.trim_end().to_owned())),
    }
}

fn exact(row: &Value, keys: [&str; 2]) -> bool { row.as_object().is_some_and(|object| object.len() == 2 && keys.iter().all(|key| object.contains_key(*key))) }

fn ready_frame(row: &Value) -> Option<(String, u64)> {
    let id = row["id"].as_str().filter(|id| valid_id(id))?;
    let maximum = LEDGER["definitions"]["GrowthReady"]["properties"]["megabytes"]["maximum"].as_u64()?;
    exact(row, ["id", "megabytes"]).then_some(())?;
    row["megabytes"].as_u64().filter(|megabytes| *megabytes <= maximum).map(|megabytes| (id.to_owned(), megabytes))
}

fn stop_frame(row: &Value, id: &str) -> Option<String> {
    let reasons = LEDGER["definitions"]["GrowthStop"]["properties"]["stop"]["enum"].as_array()?;
    let reason = row["stop"].as_str().filter(|reason| reasons.iter().any(|known| known == reason))?;
    (exact(row, ["id", "stop"]) && row["id"] == id).then(|| reason.to_owned())
}

fn read_stdout(output: impl Read, id: String, frames: Sender<Frame>, revoked: Sender<String>, ending: Arc<AtomicBool>) {
    let mut reader = BufReader::new(output);
    let (mut count, mut ready) = (0u8, false);
    loop {
        count += 1;
        let line = if count > 2 { Line::Overlong } else { next_line(&mut reader, 256) };
        match line {
            Line::Text(text) => {
                let row: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                if ready {
                    let _ = match stop_frame(&row, &id) { Some(reason) => revoked.send(format!("Native capacity growth stopped ({reason}). / Native Wachstumskapazität beendet ({reason}).")), None => revoked.send("Invalid native capacity growth response. / Ungültige Antwort zur nativen Wachstumskapazität.".into()) };
                    continue;
                }
                match ready_frame(&row) { Some((frame, megabytes)) => { ready = true; let _ = frames.send(Frame::Ready(frame, megabytes)); } None => { let _ = frames.send(Frame::Invalid); return; } }
            }
            Line::Overlong => { if ready { let _ = revoked.send("Invalid native capacity growth response. / Ungültige Antwort zur nativen Wachstumskapazität.".into()); } else { let _ = frames.send(Frame::Invalid); } return; }
            Line::End => {
                if !ready { let _ = frames.send(Frame::Closed); } else if !ending.load(Ordering::Acquire) { let _ = revoked.send("Native capacity growth worker exited. / Nativer Prozess für Wachstumskapazität wurde beendet.".into()); }
                return;
            }
        }
    }
}

/// 🌱️ How growth bookings are made: the worker to start, the proof of its booking, the parent grant it books beside and the pause between two attempts.
pub struct Client { launch: Launch, attest: Attest, parent: Option<String>, retry_pause: Duration, reap: Duration, session: Option<(String, u64)>, ledger: Option<PathBuf> }

fn grant_path(directory: &Path, id: &str) -> Option<PathBuf> { Some(directory.join(LEDGER["const"]["grantsDirectory"].as_str()?).join(format!("{id}.json"))) }

fn read_grant_row(directory: &Path, id: &str) -> Option<Value> {
    let path = grant_path(directory, id)?;
    let maximum = DOCUMENT["definitions"]["Protocol"]["const"]["maximumFileBytes"].as_u64()?;
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(maximum + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= maximum).then(|| serde_json::from_slice(&bytes).ok()).flatten()
}

/// 🔎️ The proof the ledger gives: the grant row of the worker with this id exists, was written by that worker and books exactly this operation, label and memory.
pub fn ledger_attest(directory: PathBuf) -> Attest {
    Arc::new(move |id, pid, megabytes, label| read_grant_row(&directory, id).is_some_and(|row| row["id"] == id && row["pid"] == pid && row["operation"] == "cargo-growth" && row["label"] == label && row["reservedMegabytes"] == megabytes))
}

/// 🚀️ Starts the registered `repo` executable as the growth worker with the ledger `directory` in its environment.
pub fn launch_worker(executable: PathBuf, directory: PathBuf, environment: Vec<(String, String)>, removed: Vec<String>) -> Launch {
    Arc::new(move |operands| {
        let mut command = Command::new(&executable);
        command.args(operands).env(protocol("directoryEnvironment"), &directory).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        for name in &removed { command.env_remove(name); }
        for (name, value) in &environment { command.env(name, value); }
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; command.creation_flags(0x0800_0000); }
        command.spawn()
    })
}

impl Client {
    /// 🆕 A client over a launch and an attestation; `parent` is the grant of the invoking build, `retry_pause` the pause between attempts.
    pub fn new(launch: Launch, attest: Attest, parent: Option<String>, retry_pause: Duration) -> Self {
        Self { launch, attest, parent: parent.filter(|id| valid_id(id)), retry_pause, reap: Duration::from_millis(limit("commandTimeoutMilliseconds")), session: None, ledger: None }
    }

    /// 🧭️ Books beside the session of the asker in the fair queue.
    pub fn with_session(mut self, address: String, weight: u64) -> Self { self.session = Some((address, weight)); self }

    /// 🕳️ Reads the ledger `directory` after a failed worker: once the parent grant has no row there, no further worker can book beside it.
    pub fn with_parent_ledger(mut self, directory: PathBuf) -> Self { self.ledger = Some(directory); self }

    fn lost_parent(&self) -> Option<&str> {
        let parent = self.parent.as_deref()?;
        let row = grant_path(self.ledger.as_deref()?, parent)?;
        matches!(std::fs::metadata(row), Err(error) if error.kind() == std::io::ErrorKind::NotFound).then_some(parent)
    }

    /// 🌱️ One attempt: starts a worker for `id`, waits at most `wait` for its booking and verifies it against the ledger.
    pub fn hold(&self, ask: &Ask, id: &str, wait: Duration) -> Result<Held, Failure> {
        if (ask.cancelled)() { return Err(Failure::Refused(Refusal::Cancelled)); }
        if wait.is_zero() { return Err(Failure::Refused(Refusal::Timeout)); }
        if !valid_id(id) { return Err(Failure::Invalid(invalid_text())); }
        let floor = ask.floor_megabytes.filter(|floor| *floor < ask.extra_megabytes).unwrap_or(0);
        let mut operands = vec![LEDGER["const"]["holdGrowthWorker"].as_str().expect("growth worker").to_owned(), id.to_owned(), ask.extra_megabytes.to_string(), floor.to_string()];
        if let Some((address, weight)) = &self.session { operands.extend([address.clone(), weight.to_string()]); }
        let mut child = (self.launch)(&operands).map_err(|error| Failure::Invalid(error.to_string()))?;
        let (mut stdin, stdout, stderr) = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (frames, ready) = mpsc::channel();
        let (revoke, revoked) = mpsc::channel();
        let ending = Arc::new(AtomicBool::new(false));
        if let Some(output) = stdout { let (id, ending) = (id.to_owned(), ending.clone()); std::thread::spawn(move || read_stdout(output, id, frames, revoke, ending)); }
        if let Some(errors) = stderr { let write = ask.write.clone(); std::thread::spawn(move || for line in BufReader::new(errors).lines().map_while(Result::ok) { write(&line); }); }
        let end = Instant::now() + wait;
        let (mut stop, mut failed, mut finished) = (None::<Refusal>, false, None::<Instant>);
        let outcome = |stop: Option<Refusal>, failed: bool, text: String| stop.map_or_else(|| if failed { Failure::Invalid(text.clone()) } else { Failure::Exited(text.clone()) }, Failure::Refused);
        loop {
            if finished.is_none() {
                let reason = if (ask.cancelled)() { Some(Refusal::Cancelled) } else if Instant::now() >= end { Some(Refusal::Timeout) } else { None };
                if let Some(reason) = reason { stop = Some(reason); finished = Some(Instant::now()); ending.store(true, Ordering::Release); drop(stdin.take()); }
            }
            let (mut bad, mut closed) = (false, false);
            match ready.recv_timeout(pause()) {
                Ok(Frame::Ready(booked, megabytes)) if finished.is_none() => {
                    let least = if floor == 0 { ask.extra_megabytes } else { floor };
                    if booked == id && megabytes <= ask.extra_megabytes && megabytes >= least && (self.attest)(id, child.id(), megabytes, &label(self.parent.as_deref())) {
                        return Ok(Held { megabytes, stdin, child: Some(child), ending, revoked: Some(revoked), reap: self.reap });
                    }
                    bad = true;
                }
                Ok(Frame::Invalid) if finished.is_none() => bad = true,
                Ok(Frame::Closed) if finished.is_none() => { bad = true; closed = true; }
                Ok(Frame::Closed) | Err(RecvTimeoutError::Disconnected) => {
                    if let Ok(Some(status)) = child.try_wait() { return Err(outcome(stop, failed, if failed { invalid_text() } else { exit_message(&status.to_string()) })); }
                    std::thread::sleep(Duration::from_millis(10));
                }
                _ => {}
            }
            if bad { failed = !closed; finished = Some(Instant::now()); ending.store(true, Ordering::Release); drop(stdin.take()); }
            if finished.is_some_and(|at| at.elapsed() >= self.reap) { let _ = child.kill(); }
            if finished.is_some() { if let Ok(Some(status)) = child.try_wait() { return Err(outcome(stop, failed, if failed { invalid_text() } else { exit_message(&status.to_string()) })); } }
        }
    }

    /// 🌱️ Books `ask.extra_megabytes` for at most `ask.wait`, trying again after `retry_pause` while the worker fails to book; a worker that answers wrongly beside a parent grant, or ends after that grant left the ledger, reads as an unverifiable parent and is not retried.
    pub fn acquire(&self, ask: &Ask) -> Result<Held, Refusal> {
        let end = Instant::now() + ask.wait;
        (ask.write)(&format!("[capacity] growth request {unit}: {extra} MB / [capacity] Wachstumsanfrage {unit}: {extra} MB", unit = ask.unit, extra = ask.extra_megabytes));
        loop {
            if (ask.cancelled)() { return Err(Refusal::Cancelled); }
            let remaining = end.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return Err(Refusal::Timeout); }
            match self.hold(ask, &new_id(), remaining) {
                Ok(held) => return Ok(held),
                Err(Failure::Refused(refusal)) => return Err(refusal),
                Err(Failure::Exited(text)) => {
                    (ask.write)(&text);
                    if let Some(parent) = self.lost_parent() {
                        (ask.write)(&format!("[capacity] unit {unit} cannot grow: its parent grant {parent} is no longer in the ledger, so no further attempt can succeed / [capacity] Einheit {unit} kann nicht wachsen: ihre übergeordnete Zusage {parent} steht nicht mehr im Register, ein weiterer Versuch kann nicht gelingen", unit = ask.unit));
                        return Err(Refusal::Authentication);
                    }
                    let until = Instant::now() + self.retry_pause.min(end.saturating_duration_since(Instant::now()));
                    while Instant::now() < until && !(ask.cancelled)() { std::thread::sleep(pause()); }
                }
                Err(Failure::Invalid(text)) => {
                    (ask.write)(&text);
                    if self.parent.is_some() { (ask.write)(&format!("[capacity] unit {unit} cannot acquire authenticated parent rebuild capacity / [capacity] Einheit {unit} kann keine authentifizierte Kapazität des übergeordneten Neuaufbaus erhalten", unit = ask.unit)); return Err(Refusal::Authentication); }
                    let until = Instant::now() + self.retry_pause.min(end.saturating_duration_since(Instant::now()));
                    while Instant::now() < until && !(ask.cancelled)() { std::thread::sleep(pause()); }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
