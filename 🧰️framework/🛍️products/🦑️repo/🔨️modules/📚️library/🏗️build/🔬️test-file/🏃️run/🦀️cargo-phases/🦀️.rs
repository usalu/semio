//! 🦀 Owns the admitted Cargo test-file preparation and execution windows.

use serde::Deserialize;
use serde_json::{value::RawValue, Value};
use std::{collections::BTreeMap, ffi::OsString, io, path::Path, process::Command, sync::{LazyLock, Mutex}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

#[path = "counts.rs"]
mod counts;

static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("authored Cargo test-file protocol"));

fn port() -> &'static Value { &SCHEMA["definitions"]["Port"]["const"] }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Preparation = 76,
    Execution = 77,
    Duplicate = 78,
    Invalid = 79,
    Unsuccessful = 80,
    Missing = 81,
}

impl Failure {
    fn message(self) -> &'static str {
        port()["phaseErrors"][(self as i32).to_string()].as_str().expect("authored Cargo phase failure")
    }
}

struct Phases {
    preparation: Duration,
    execution: Duration,
    ceiling: Duration,
    deadline: Duration,
    maximum: usize,
    started: bool,
    failed_build: bool,
    failure: Option<Failure>,
    pending: Vec<u8>,
    discarding: bool,
    counts: Option<counts::Counts>,
}

impl Phases {
    fn new(preparation: Duration, execution: Duration) -> Option<Self> {
        let ceiling = preparation.checked_mul(port()["preparationCeilingFactor"].as_u64()?.try_into().ok()?)?;
        let maximum = port()["maximumLineCharacters"].as_u64()?.try_into().ok()?;
        Some(Self { preparation, execution, ceiling, maximum, deadline: preparation, started: false,
            failed_build: false, failure: None, pending: Vec::new(), discarding: false, counts: None })
    }

    fn event(&mut self, elapsed: Duration, line: &[u8]) {
        if self.started && line.starts_with(b"test result: ") {
            counts::Counts::observe(&mut self.counts, line);
            return;
        }
        let text = String::from_utf8_lossy(line);
        if text.encode_utf16().take(self.maximum + 1).count() > self.maximum { return; }
        let Ok(value) = serde_json::from_str::<BTreeMap<String, &RawValue>>(text.trim_end()) else { return; };
        let reason = value.get("reason").and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
        match reason.as_deref() {
            Some("compiler-artifact") if !self.started && elapsed < self.deadline => {
                self.deadline = self.ceiling.min(elapsed + self.preparation);
            }
            Some("build-finished") if self.started => self.failure = Some(Failure::Duplicate),
            Some("build-finished") => match value.get("success").map(|raw| raw.get()) {
                Some("true" | "false") if elapsed >= self.deadline => self.failure = Some(Failure::Preparation),
                Some("true") => { self.started = true; self.deadline = elapsed + self.execution; }
                Some("false") => self.failed_build = true,
                _ => self.failure = Some(Failure::Invalid),
            },
            _ => {}
        }
    }

    fn write(&mut self, elapsed: Duration, bytes: &[u8]) {
        for piece in bytes.split_inclusive(|byte| *byte == b'\n') {
            if self.failure.is_some() { return; }
            if !self.discarding {
                if self.pending.len() + piece.len() <= self.maximum * 3 {
                    self.pending.extend_from_slice(piece);
                } else {
                    self.pending.clear();
                    self.discarding = true;
                }
            }
            if piece.ends_with(b"\n") {
                if !self.discarding {
                    let mut line = std::mem::take(&mut self.pending);
                    self.event(elapsed, &line);
                    line.clear();
                    self.pending = line;
                }
                self.discarding = false;
            }
        }
    }

    fn check(&mut self, elapsed: Duration) -> bool {
        if self.failure.is_none() && elapsed >= self.deadline {
            self.failure = Some(if self.started { Failure::Execution } else { Failure::Preparation });
        }
        self.failure.is_some()
    }

    fn verdict(&self) -> counts::Verdict {
        let mut counts = self.counts;
        if self.started && !self.discarding {
            counts::Counts::observe(&mut counts, &self.pending);
        }
        counts::Verdict { version: 1, counts }
    }

    fn finish(&mut self, elapsed: Duration, status: i32) -> i32 {
        if status == 0 && !self.check(elapsed) && !self.started {
            self.failure = Some(if self.failed_build { Failure::Unsuccessful } else { Failure::Missing });
        }
        if let Some(failure) = self.failure {
            eprintln!("{}", failure.message());
            return failure as i32;
        }
        if (75..=81).contains(&status) { 1 } else { status }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    version: u8,
    arguments: Vec<String>,
    preparation_ms: u64,
    execution_ms: u64,
    verdict: Option<String>,
}

impl Request {
    fn open(wire: &str) -> Option<Self> {
        let maximum = usize::try_from(port()["maximumRequestBytes"].as_u64()?).ok()?;
        if wire.len() > maximum { return None; }
        let request: Self = serde_json::from_str(wire).ok()?;
        let bounds = |key: &str, value: u64| -> Option<bool> {
            let policy = &SCHEMA["properties"][key];
            Some((policy["minimum"].as_u64()?..=policy["maximum"].as_u64()?).contains(&value))
        };
        let prefix = crate::direct_test_file::cargo_test_ingress_arguments().collect::<Vec<_>>();
        let args = request.arguments.iter().map(String::as_str).collect::<Vec<_>>();
        let cargo = args.get(prefix.len()..)?;
        let separator = cargo.iter().position(|word| *word == "--").unwrap_or(cargo.len());
        let selection = &cargo[..separator];
        let word = |value: &str| !value.is_empty() && !value.starts_with('-');
        let exact = match selection {
            ["test", "-p", package, "--lib", "--message-format=json-render-diagnostics"] => word(package),
            ["test", "-p", package, "--test", target, "--message-format=json-render-diagnostics"] => word(package) && word(target),
            ["test", "--manifest-path", manifest, "-p", package, "--lib", "--message-format=json-render-diagnostics"] => word(manifest) && word(package),
            ["test", "--manifest-path", manifest, "-p", package, "--test", target, "--message-format=json-render-diagnostics"] => word(manifest) && word(package) && word(target),
            _ => false,
        };
        (request.version == 1 && args.len() as u64 <= SCHEMA["properties"]["arguments"]["maxItems"].as_u64()?
            && args.starts_with(&prefix) && exact
            && bounds("preparationMs", request.preparation_ms)? && bounds("executionMs", request.execution_ms)?).then_some(request)
    }

    fn admitted(&self, original: &Value, root: &Path) -> bool {
        if original["version"] != 1 || original["policy"]["owner"] != "test-file" { return false; }
        let Some(deadline) = original.get("deadlineEpochMilliseconds") else { return false; };
        let live = deadline.as_u64().map_or_else(
            || deadline.is_null() && original["policy"]["maximumElapsedMilliseconds"] == 0,
            |limit| SystemTime::now().duration_since(UNIX_EPOCH).is_ok_and(|now| now.as_millis() < u128::from(limit)),
        );
        let caller = &original["capabilities"];
        live && caller["workspaceRoot"].as_str().and_then(|path| Path::new(path).canonicalize().ok()).as_deref() == Some(root)
            && caller["launches"].as_array().is_some_and(|launches| launches.iter().any(|launch| {
                launch.as_array().is_some_and(|words| words.first().is_some_and(|word| word == "repo")
                    && words[1..].iter().map(Value::as_str).eq(self.arguments.iter().map(|word| Some(word.as_str()))))
            }))
    }
}

/// 🧷 Binds the Cargo phase worker to the same executable that admitted the test-file process.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(port()["environment"].as_str().expect("authored Cargo worker binding"), executable);
    command.env(counts::port()["environment"].as_str().expect("authored Cargo verdict binding"), executable);
}

/// 🧹 Removes both native Cargo bindings when a launcher does not authorize them.
pub fn clear_binding(command: &mut Command) {
    command.env_remove(port()["environment"].as_str().expect("authored Cargo worker binding"));
    command.env_remove(counts::port()["environment"].as_str().expect("authored Cargo verdict binding"));
}

/// 🔑 Consumes only a private Cargo phase worker invocation.
pub fn selects(arguments: &[OsString]) -> bool {
    matches!(arguments, [word] if word == port()["argument"].as_str().expect("authored Cargo worker argument"))
}

/// 🎛 Runs the exact admitted Cargo selection and relays its observed stdout for the report owner.
pub fn run(
    confirm_root: impl FnOnce(&Path) -> bool,
    cancelled: &(dyn Fn() -> bool + Sync),
    drive: impl FnOnce(Command, &(dyn Fn() -> bool + Sync), &(dyn Fn(&[u8]) + Sync)) -> io::Result<i32>,
) -> i32 {
    let attempt = || -> Option<i32> {
        let executor = std::env::current_exe().ok()?.canonicalize().ok()?;
        let binding = std::env::var_os(port()["environment"].as_str()?)?;
        if Path::new(&binding).canonicalize().ok()? != executor { return None; }
        let root = std::env::current_dir().ok()?.canonicalize().ok()?;
        if !confirm_root(&root) { return None; }
        let name = port()["request"].as_str()?;
        let request = Request::open(&std::env::var(name).ok()?)?;
        let original = std::env::var("SEMIO_SCRIPT_PROCESS_INVOCATION").ok()?;
        if original.len() > 1024 * 1024 || !request.admitted(&serde_json::from_str(&original).ok()?, &root) { return None; }
        if cancelled() { return Some(130); }
        let verdict = match request.verdict.as_deref() {
            Some(path) => Some(counts::open_verdict(Path::new(path))?),
            None => None,
        };
        let mut command = Command::new(executor);
        command.args(request.arguments).current_dir(root).env_remove(name);
        let phase = Mutex::new(Phases::new(Duration::from_millis(request.preparation_ms), Duration::from_millis(request.execution_ms))?);
        let began = Instant::now();
        let check = || cancelled() || phase.lock().expect("Cargo phase lock").check(began.elapsed());
        let observe = |bytes: &[u8]| phase.lock().expect("Cargo phase lock").write(began.elapsed(), bytes);
        let profile = std::env::var("SEMIO_REPO_PROFILE").as_deref() == Ok("1");
        if profile { eprintln!("test-file.native-cargo.served"); }
        let status = drive(command, &check, &observe).unwrap_or_else(|error| {
            eprintln!("Cannot run Cargo test-file: {error}");
            1
        });
        if cancelled() { return Some(130); }
        let mut phase = phase.into_inner().expect("Cargo phase lock");
        if let Some(file) = verdict {
            if let Err(error) = serde_json::to_writer(file, &phase.verdict()) {
                eprintln!("Cannot publish Cargo test-file verdict: {error}");
                return Some(1);
            }
            if profile { eprintln!("test-file.native-cargo.verdict"); }
        }
        Some(phase.finish(began.elapsed(), status))
    };
    attempt().unwrap_or_else(|| port()["unavailable"].as_i64().expect("authored Cargo worker refusal") as i32)
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
