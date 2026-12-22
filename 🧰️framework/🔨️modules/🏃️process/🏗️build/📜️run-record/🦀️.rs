//! 📜️ Native run accounting backed by the common machine run-record contract.

pub use semio_framework_process_owned_child::tool_streams as tee;

use semio_framework_agent_sessions::{now, number, rows, text, Environment};
#[cfg(not(windows))]
use semio_framework_agent_sessions::atomic;
use semio_framework_physical_lock::{PhysicalLock, PhysicalLockMode};
use semio_framework_runtime_language as language_text;
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::fs::{self, File, OpenOptions};
use std::hash::BuildHasher;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdout};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;

/// 🖥️ Which standard streams of this process are terminals, so a supervised child keeps them instead of having them captured.
#[derive(Clone, Copy)]
pub struct Attached { pub stdin: bool, pub stdout: bool, pub stderr: bool }

static QUERY: AtomicBool = AtomicBool::new(false);

/// 🔍️ Declares this process a read-only query: it keeps no run record (CQRS query side).
pub fn declare_query() { QUERY.store(true, Ordering::Relaxed); }

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("run record schema"));
pub use machine_state::path as machine_path;

#[path = "🪦️warden-note/🦀️.rs"]
mod warden_note;

#[path = "🎚️capture/🦀️.rs"]
mod capture;

#[cfg(windows)]
#[allow(dead_code)]
#[path = "../../../📁️filesystem/🔐️private-directory/🪟️windows/🦀️.rs"]
mod private_windows;

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

fn moment(at: u64) -> String {
    let seconds = semio_framework_repo_metrics::format_rfc3339_utc((at / 1000) as i64);
    format!("{}.{:03}Z", seconds.trim_end_matches('Z'), at % 1000)
}

fn run_id(at: u64, pid: u32, random: &str) -> String {
    let time: String = moment(at).chars().filter(|character| character.is_ascii_digit() || matches!(character, 'T' | 'Z')).collect();
    format!("{time}-{pid}-{random}")
}

fn random(at: u64, pid: u32) -> String {
    let mut hash = RandomState::new().hash_one((at, pid));
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    (0..number(&policy()["randomCharacters"])).map(|_| {
        let value = digits[(hash % 36) as usize];
        hash /= 36;
        char::from(value)
    }).collect()
}

fn directory(root: &Path, env: Environment<'_>) -> Option<PathBuf> {
    let parts = || rows(&policy()["directory"]).iter().map(text);
    let routed = machine_path(root, parts(), env);
    let sealed = &policy()["sealedCheckout"];
    if !rows(&sealed["markers"]).iter().all(|name| fs::symlink_metadata(root.join(text(name))).is_ok_and(|value| value.is_file())) {
        return Some(routed);
    }
    let source = fs::canonicalize(root).ok()?;
    let parent = source.parent()?;
    let id = source.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    if parent.file_name().and_then(|name| name.to_str()) != sealed["directory"].as_str()
        || id.len() as u64 != number(&sealed["idCharacters"])
        || !id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Some(routed);
    }
    let enters_source = |path: &Path| path.ancestors().find_map(|ancestor| fs::canonicalize(ancestor).ok())
        .is_none_or(|ancestor| ancestor.starts_with(&source));
    if !enters_source(&routed) { return Some(routed); }
    let fallback = parent.parent()?.join(parts().collect::<PathBuf>());
    (!enters_source(&fallback)).then_some(fallback)
}

#[cfg(not(windows))]
fn private_file_mode() -> u32 {
    number(&policy()["privateStorage"]["fileMode"]) as u32
}

#[cfg(not(windows))]
fn create_run_directory(directory: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, number(&policy()["privateStorage"]["directoryMode"]) as u32);
    builder.create(directory)
}

#[cfg(not(windows))]
fn open_output(path: &Path, new: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create(!new).create_new(new);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, private_file_mode());
    options.open(path)
}

#[cfg(not(windows))]
fn write_record(directory: &Path, record: &Value) -> io::Result<()> {
    atomic(&directory.join(text(&policy()["recordFile"])), format!("{record}\n").as_bytes(), private_file_mode())
}

#[cfg(windows)]
fn write_record(directory: &Path, record: &Value) -> io::Result<()> {
    let owned = private_windows::Directory::open(directory)?;
    let name = text(&policy()["recordFile"]);
    let temporary = format!("{name}.{}.tmp", std::process::id());
    let mut file = owned.file(&temporary)?;
    let written = writeln!(file, "{record}");
    drop(file);
    let result = written.and_then(|_| owned.publish(&temporary, name, true));
    if result.is_err() { let _ = owned.remove(&temporary); }
    result
}

pub struct Run {
    directory: PathBuf,
    #[cfg(windows)]
    _directory_custody: private_windows::Directory,
    file: File,
    record: Value,
    bytes: u64,
    capture_loss: Option<capture::Loss>,
    settled: bool,
    signal: Option<i32>,
}

impl Run {
    pub fn inherited(env: Environment<'_>) -> bool {
        env(text(&policy()["environmentDirectory"])).is_some_and(|value| !value.is_empty())
    }

    pub fn start(root: &Path, args: &[String], env: Environment<'_>) -> Option<Self> {
        if args.first().is_none_or(|value| value.starts_with('-')) { return None; }
        Self::start_build(root, args, env)
    }

    /// 🏁️ Records a build command already selected by the native entrypoint, preserving leading options.
    pub fn start_build(root: &Path, args: &[String], env: Environment<'_>) -> Option<Self> {
        let policy = policy();
        if args.is_empty()
            || QUERY.load(Ordering::Relaxed)
            || Self::inherited(env)
            || args.iter().take_while(|value| *value != "--").any(|value| matches!(value.as_str(), "--help" | "-h" | "--version")) {
            return None;
        }
        let at = now();
        let pid = std::process::id();
        let id = run_id(at, pid, &random(at, pid));
        let parent = directory(root, env)?;
        fs::create_dir_all(&parent).ok()?;
        reap_abandoned(&parent, false);
        let directory = parent.join(&id);
        #[cfg(not(windows))]
        create_run_directory(&directory).ok()?;
        #[cfg(windows)]
        let _directory_custody = private_windows::Directory::create_at(&directory).ok()?;
        #[cfg(windows)]
        let file = _directory_custody.create_append(text(&policy["outputFile"])).ok()?;
        #[cfg(not(windows))]
        let file = open_output(&directory.join(text(&policy["outputFile"])), true).ok()?;
        let mut command = format!("repo {}", args.join(" "));
        let mut limit = command.len().min(number(&policy["maximumCommandCharacters"]) as usize);
        while !command.is_char_boundary(limit) { limit -= 1; }
        command.truncate(limit);
        let mut record = json!({"version":policy["version"],"id":id,"command":command,"pid":pid,"startedAtMs":at,"state":"running"});
        if let Some(ticket) = env("SEMIO_TICKET_FOLDER").filter(|value| !value.is_empty()) {
            let folder = Path::new(&ticket).join(text(&policy["ticketDirectory"]));
            fs::create_dir_all(&folder).ok()?;
            let mut reference = OpenOptions::new().append(true).create(true).open(folder.join(text(&policy["ticketReferenceFile"]))).ok()?;
            let _ = reference.write_all(format!("{}\n", json!({"id":id,"path":directory,"at":moment(at)})).as_bytes());
            record["ticket"] = json!(ticket);
        }
        write_record(&directory, &record).ok()?;
        let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"]["run.started"];
        let path = directory.to_string_lossy();
        let line = ["en","de"].map(|language| text(&messages[language]).replace("{id}", &id).replace("{path}", &path)).join(" / ");
        let _ = writeln!(io::stderr().lock(), "{line}");
        Some(Self {
            directory, file, record, bytes: 0, capture_loss: None, settled: false, signal: None,
            #[cfg(windows)]
            _directory_custody,
        })
    }

    /// 🛤️ Gives the implementation the current record identity and output directory.
    pub fn command_environment(&self, command: &mut std::process::Command) {
        command.env(text(&policy()["environmentId"]), text(&self.record["id"]))
            .env(text(&policy()["environmentDirectory"]), &self.directory);
    }

    pub fn copy(&mut self, bytes: &[u8]) { self.copy_chunk(bytes); }

    fn copy_chunk(&mut self, bytes: &[u8]) -> Option<capture::Loss> {
        if self.capture_loss.is_some() { return self.capture_loss; }
        self.bytes = self.bytes.saturating_add(bytes.len() as u64);
        if self.bytes > number(&policy()["maximumOutputBytes"]) {
            self.capture_loss = Some(capture::Loss::Limit);
            let _ = self.file.write_all(text(&policy()["truncatedLine"]).as_bytes());
        } else if self.file.write_all(bytes).is_err() {
            self.capture_loss = Some(capture::Loss::Write);
        }
        self.capture_loss
    }

    /// 🛡️ Runs a child to its end under this record: a stream that is a terminal stays inherited (progress UIs and interactive verbs keep it), every other stream is copied into the run log while it is forwarded, and the record closes with the child's exit code. See [`Attached`] and [`Run::supervise_attached`].
    #[cfg(unix)]
    pub fn supervise(self, command: &mut std::process::Command) -> io::Result<i32> {
        use io::IsTerminal;
        let attached = Attached { stdin: io::stdin().is_terminal(), stdout: io::stdout().is_terminal(), stderr: io::stderr().is_terminal() };
        let interrupt = semio_framework_repo_cli_launcher_context::PreparationInterrupt::new();
        self.supervise_attached(command, attached, &|| interrupt.as_ref().and_then(|observed| observed.signal()))
    }

    /// 🛡️ [`Run::supervise`] with the terminal facts and the signal source passed in, the test seam. A signal is forwarded to the child (to its process group when it has its own) and the record closes as `cancelled`; a terminal Ctrl+C already reaches the child through the shared foreground group and is not sent twice.
    #[cfg(unix)]
    pub fn supervise_attached(self, command: &mut std::process::Command, attached: Attached, signal: &dyn Fn() -> Option<i32>) -> io::Result<i32> {
        use std::os::unix::process::{CommandExt, ExitStatusExt};
        use std::process::Stdio;
        unsafe extern "C" { fn kill(process: i32, number: i32) -> i32; }
        let own_group = !(attached.stdin || attached.stdout || attached.stderr);
        if !attached.stdout { command.stdout(Stdio::piped()); }
        if !attached.stderr { command.stderr(Stdio::piped()); }
        if own_group { command.process_group(0); }
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => { self.finish(2); return Err(error); }
        };
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let (mut record, (status, signalled, cancelled)) = self.capture_pipes(stdout, stderr, (attached.stdout, attached.stderr), || {
            let pid = child.id() as i32;
            let mut cancelled = false;
            let (status, signalled, waited) = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break (status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or(0)), status.signal(), true),
                    Ok(None) => {}
                    Err(_) => break (2, None, false),
                }
                if let Some(number) = signal().filter(|_| !cancelled) {
                    cancelled = true;
                    if own_group || number != 2 { unsafe { kill(if own_group { -pid } else { pid }, number); } }
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            };
            ((status, signalled, cancelled), waited)
        });
        record.signal = signalled;
        if cancelled { record.settle(status, "cancelled"); } else { record.finish(status); }
        Ok(status)
    }

    /// 🎚️ Forwards two installed child pipes and settles their observed capture with the caller's wait result.
    pub fn finish_piped(
        self, stdout: ChildStdout, stderr: ChildStderr, wait: impl FnOnce() -> (i32, bool),
    ) -> i32 {
        let (record, status) = self.capture_pipes(Some(stdout), Some(stderr), (false, false), wait);
        record.finish(status);
        status
    }

    fn capture_pipes<T>(
        mut self, stdout: Option<ChildStdout>, stderr: Option<ChildStderr>, inherited: (bool, bool),
        wait: impl FnOnce() -> (T, bool),
    ) -> (Self, T) {
        let route = |pipe: bool, attached: bool| match (pipe, attached) {
            (true, _) => "supervisor-pipe",
            (false, true) => "inherited",
            (false, false) => "unknown",
        };
        let (out_route, err_route) = (route(stdout.is_some(), inherited.0), route(stderr.is_some(), inherited.1));
        self.record["capture"] = json!({
            "stdout": capture::stream(out_route, None, None),
            "stderr": capture::stream(err_route, None, None),
        });
        let _ = write_record(&self.directory, &self.record);
        let record = std::sync::Mutex::new(self);
        let exited = AtomicBool::new(false);
        let copy = |bytes: &[u8]| record.lock().unwrap_or_else(std::sync::PoisonError::into_inner).copy_chunk(bytes);
        let (mut output, mut errors) = (None, None);
        let (status, waited) = std::thread::scope(|scope| {
            if let Some(stdout) = stdout { scope.spawn(|| output = Some(capture::relay(stdout, io::stdout(), &exited, copy))); }
            if let Some(stderr) = stderr { scope.spawn(|| errors = Some(capture::relay(stderr, io::stderr(), &exited, copy))); }
            let (status, waited) = wait();
            exited.store(true, Ordering::Release);
            (status, waited)
        });
        let mut record = record.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
        let observed = |route, relay| match relay {
            Some((end, loss)) => capture::stream(route, Some(if waited { end } else { "wait-error" }), loss),
            None => capture::stream(route, None, None),
        };
        record.record["capture"] = json!({"stdout": observed(out_route, output), "stderr": observed(err_route, errors)});
        (record, status)
    }

    /// 🏁️ Closes the record: `finished` for exit code 0, `failed` otherwise.
    pub fn finish(self, code: i32) { self.settle(code, if code == 0 { "finished" } else { "failed" }); }

    fn settle(self, code: i32, state: &str) {
        let host = warden_note::host_directory(&|name| std::env::var(name).ok());
        self.settle_in(code, state, &host);
    }

    /// 🪦️ Closes the record: its state, exit code, duration, the signal that ended the child, the result lines of the output and, for a failure, the first failing task with its first error line (printed in both languages); when the warden cancelled a process below this run (code not 0), the terminator is recorded and the note printed in both languages.
    fn settle_in(mut self, code: i32, state: &str, host: &Path) {
        let finished = now();
        self.record["state"] = json!(state);
        capture::settle_pending(&mut self.record, "unsettled");
        self.record["finishedAtMs"] = json!(finished);
        self.record["durationMs"] = json!(finished.saturating_sub(number(&self.record["startedAtMs"])));
        self.record["exitCode"] = json!(code);
        if let Some(signal) = self.signal.or_else(|| (129..160).contains(&code).then(|| code - 128)) { self.record["signal"] = json!(signal); }
        let output = self.directory.join(text(&policy()["outputFile"]));
        self.record["result"] = json!(result_lines(&output));
        let failure = if code == 0 { None } else { first_failure(&head_lines(&output)) };
        if let Some(failure) = &failure {
            self.record["firstFailure"] = failure.clone();
            let line = failure_text(failure);
            let _ = writeln!(io::stderr().lock(), "{line}");
            let _ = writeln!(self.file, "{line}");
        }
        let death = if code == 0 { None } else { warden_note::terminator(host, std::process::id(), number(&self.record["startedAtMs"])) };
        if let Some((terminator, words)) = &death {
            self.record["terminator"] = terminator.clone();
            let note = warden_note::note(text(&self.record["id"]), terminator, words);
            let _ = writeln!(io::stderr().lock(), "{note}");
            let _ = writeln!(self.file, "{note}");
        }
        let _ = write_record(&self.directory, &self.record);
        self.settled = true;
        let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"]["run.finished"];
        let (id, path) = (text(&self.record["id"]), self.directory.to_string_lossy());
        let line = ["en","de"].map(|language| text(&messages[language]).replace("{id}", id).replace("{code}", &code.to_string()).replace("{path}", &path)).join(" / ");
        let _ = writeln!(io::stderr().lock(), "{line}");
    }
}

impl Drop for Run {
    /// 🪦️ A run dropped without a settlement (a panic, an early return, a launcher that unwinds) is closed as failed with exit code 2 instead of staying `running`.
    fn drop(&mut self) {
        if self.settled { return; }
        let finished = now();
        self.record["state"] = json!("failed");
        capture::settle_pending(&mut self.record, "unsettled");
        self.record["finishedAtMs"] = json!(finished);
        self.record["durationMs"] = json!(finished.saturating_sub(number(&self.record["startedAtMs"])));
        self.record["exitCode"] = json!(2);
        self.record["result"] = json!(result_lines(&self.directory.join(text(&policy()["outputFile"]))));
        let _ = write_record(&self.directory, &self.record);
    }
}

fn failure() -> &'static Value { &SCHEMA["definitions"]["Failure"]["const"] }

fn matches(line: &str, pattern: &Value) -> bool {
    if pattern["starts"].as_str().is_some_and(|start| !line.starts_with(start)) { return false; }
    let mut at = 0;
    for fragment in rows(&pattern["contains"]) {
        let Some(found) = line[at..].find(text(fragment)) else { return false; };
        at += found + text(fragment).len();
    }
    !rows(&pattern["excludes"]).iter().any(|fragment| line.contains(text(fragment)))
}

fn capture(line: &str, task: &Value) -> Option<String> {
    let after = text(&task["after"]);
    let rest = &line[line.find(after)? + after.len()..];
    let rest = task["until"].as_str().and_then(|until| rest.find(until).map(|end| &rest[..end])).unwrap_or(rest).trim();
    (!rest.is_empty()).then(|| rest.to_owned())
}

/// 🔎️ The first failure of the lines of a run: the earliest line a declared pattern matches (a panic carries the message of its next line), its kind and the first failing task found by the declared task patterns (on the line, after it or before it); `None` without a failure.
pub fn first_failure(lines: &[String]) -> Option<Value> {
    let policy = failure();
    let (index, pattern) = lines.iter().enumerate().find_map(|(index, line)| rows(&policy["patterns"]).iter().find(|pattern| matches(line, pattern)).map(|pattern| (index, pattern)))?;
    let follow = if pattern["followLine"] == true { lines.get(index + 1).map(|next| format!(" {}", next.trim())).unwrap_or_default() } else { String::new() };
    let line: String = format!("{}{follow}", lines[index].trim()).chars().take(number(&policy["lineCharacters"]) as usize).collect();
    let kind = text(&pattern["kind"]);
    for task in rows(&policy["tasks"]).iter().filter(|task| rows(&task["kinds"]).iter().any(|row| text(row) == kind)) {
        let order: Vec<usize> = match text(&task["scope"]) {
            "same" => vec![index],
            "after" => (index..lines.len()).collect(),
            _ => (0..=index).rev().collect(),
        };
        if let Some(name) = order.into_iter().filter(|at| matches(&lines[*at], task)).find_map(|at| capture(&lines[at], task)) {
            return Some(json!({"kind":kind,"task":name,"line":line}));
        }
    }
    Some(json!({"kind":kind,"line":line}))
}

/// 🗣️ The bilingual line naming the first failure of a run.
pub fn failure_text(failure: &Value) -> String {
    let kinds = &self::failure()["kinds"][text(&failure["kind"])];
    let key = if failure["task"].is_string() { "run.first-failure" } else { "run.first-failure-untasked" };
    let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"][key];
    let kind_key = format!("run.failure-kind.{}", text(&failure["kind"]));
    ["en","de"].map(|language| {
        let kind = kinds[language].as_str().map_or_else(|| { language_text::report("unknown-key", &kind_key); language_text::fallback(&kind_key, &[]) }, str::to_owned);
        language_text::render(messages[language].as_str(), key, &[("kind", kind.as_str()), ("task", text(&failure["task"])), ("line", text(&failure["line"]))])
    }).join(" / ")
}

fn read_lines(file: &Path, tail: bool, bytes: u64) -> Vec<String> {
    let Ok(mut handle) = File::open(file) else { return Vec::new(); };
    let size = handle.metadata().map(|meta| meta.len()).unwrap_or(0);
    let length = size.min(bytes);
    if handle.seek(SeekFrom::Start(if tail { size - length } else { 0 })).is_err() { return Vec::new(); }
    let mut buffer = Vec::new();
    if handle.take(length).read_to_end(&mut buffer).is_err() { return Vec::new(); }
    let mut lines: Vec<String> = String::from_utf8_lossy(&buffer).split('\n').map(str::to_owned).collect();
    if tail && size > length && !lines.is_empty() { lines.remove(0); }
    lines
}

fn head_lines(output: &Path) -> Vec<String> { read_lines(output, false, number(&policy()["failureScanBytes"])) }

/// 🧺 Retains only the authored failure-scan prefix of a forwarded output stream.
pub fn retain_failure_prefix(output: &mut Vec<u8>, bytes: &[u8]) {
    let limit = number(&policy()["failureScanBytes"]) as usize;
    output.extend_from_slice(&bytes[..bytes.len().min(limit.saturating_sub(output.len()))]);
}


/// 🧾️ The last non-empty lines of a run output, each cut to the declared characters.
pub fn result_lines(output: &Path) -> Vec<String> {
    let policy = policy();
    let lines: Vec<String> = read_lines(output, true, number(&policy["tailReadBytes"])).into_iter().map(|line| line.trim_end().to_owned()).filter(|line| !line.is_empty()).collect();
    let keep = number(&policy["resultLines"]) as usize;
    lines[lines.len().saturating_sub(keep)..].iter().map(|line| line.chars().take(number(&policy["resultLineCharacters"]) as usize).collect()).collect()
}

/// 🗣️ The line of the bilingual run catalog, empty for an undeclared key.
pub fn message(key: &str, language: &str) -> &'static str { text(&SCHEMA["definitions"]["Messages"]["const"]["messages"][key][language]) }

/// ⏱️ When this machine booted, zero when the platform cannot tell.
pub fn boot_at_ms() -> u64 { process_identity::boot_epoch().unwrap_or(0) }

/// 👁️ What a process table says about the owner pid of a run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seen { Gone, Unknown, Born(u64) }

/// 👁️ The live process table: gone, born at a time or unreadable.
pub fn seen(pid: u64) -> Seen {
    if process_identity::process_is_absent(pid) { return Seen::Gone; }
    process_identity::process_start(pid).map_or(Seen::Unknown, Seen::Born)
}

/// 🪦️ Why a running record has no owner any more (`owner-gone`, `pid-reused`, `boot-changed`), `None` for a settled record and for an owner that lives or cannot be told. The process start time, not the pid alone, names the owner.
pub fn abandon_reason(record: &Value, seen: &dyn Fn(u64) -> Seen, boot_at_ms: u64) -> Option<&'static str> {
    if record["state"] != "running" { return None; }
    let pid = record["pid"].as_u64().filter(|pid| *pid >= 1)?;
    let limit = number(&record["startedAtMs"]) + number(&policy()["ownerToleranceMilliseconds"]);
    if boot_at_ms > limit { return Some("boot-changed"); }
    match seen(pid) {
        Seen::Gone => Some("owner-gone"),
        Seen::Born(start) if start > limit => Some("pid-reused"),
        _ => None,
    }
}

fn read_record(directory: &Path) -> Option<Value> {
    let name = text(&policy()["recordFile"]);
    #[cfg(windows)]
    let record = serde_json::from_reader(private_windows::Directory::open(directory).ok()?.open_read(name).ok()?).ok();
    #[cfg(not(windows))]
    let record = serde_json::from_slice(&fs::read(directory.join(name)).ok()?).ok();
    record
}

/// 🔎️ The id of the run a process opened: the first record of `pid` that does not start before the process did, so the run of an earlier owner of a reused pid is never taken.
pub fn run_of_process(root: &Path, pid: u32, started_ms: u64, env: Environment<'_>) -> Option<String> {
    run_of_process_in(&directory(root, env)?, pid, started_ms)
}

fn run_of_process_in(runs: &Path, pid: u32, started_ms: u64) -> Option<String> {
    let tolerance = number(&policy()["ownerToleranceMilliseconds"]);
    let marker = format!("-{pid}-");
    fs::read_dir(runs).ok()?.flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(|name| name.contains(&marker)))
        .filter_map(|entry| read_record(&entry.path()))
        .filter(|record| record["pid"].as_u64() == Some(u64::from(pid)) && number(&record["startedAtMs"]).saturating_add(tolerance) >= started_ms)
        .min_by_key(|record| number(&record["startedAtMs"]))
        .and_then(|record| record["id"].as_str().map(str::to_owned))
}

fn is_run_id(id: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let mut parts = id.split('-');
    let time = parts.next().and_then(|part| part.strip_suffix('Z')).and_then(|part| part.split_once('T'));
    time.is_some_and(|(day, clock)| day.len() == 8 && clock.len() == 9 && digits(day) && digits(clock))
        && parts.next().is_some_and(|pid| pid.len() <= 10 && digits(pid) && !pid.starts_with('0'))
        && parts.next().is_some_and(|random| random.len() as u64 == number(&policy()["randomCharacters"]) && random.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()))
        && parts.next().is_none()
}

/// 📖️ The record of one run of this machine by its exact id; `None` when the id has another shape or no record of this version exists.
pub fn read(root: &Path, id: &str, env: Environment<'_>) -> Option<Value> {
    if !is_run_id(id) { return None; }
    read_record(&directory(root, env)?.join(id)).filter(|record| record["version"] == policy()["version"] && record["id"] == id)
}

/// 🔍️ What a machine can prove about the end of a run without changing its record: `finished`, `lost` or `unverified`.
pub fn outcome(record: &Value, seen: &dyn Fn(u64) -> Seen, boot_at_ms: u64) -> &'static str {
    if record["state"] != "running" { "finished" } else if abandon_reason(record, seen, boot_at_ms).is_some() { "lost" } else { "unverified" }
}

/// 🪦️ Finalizes the record of a run folder whose owner is gone as `abandoned` (duration, reason, last output lines, first failure) and appends the bilingual line to its output; answers the record, `None` when nothing changed.
pub fn abandon_directory(directory: &Path, seen: &dyn Fn(u64) -> Seen, boot_at_ms: u64, finished: u64) -> Option<Value> {
    let name = text(&policy()["recordFile"]);
    #[cfg(windows)]
    let owned = private_windows::Directory::open(directory).ok()?;
    #[cfg(windows)]
    let mut record: Value = serde_json::from_reader(owned.open_read(name).ok()?).ok()?;
    #[cfg(not(windows))]
    let mut record: Value = serde_json::from_slice(&fs::read(directory.join(name)).ok()?).ok()?;
    let reason = abandon_reason(&record, seen, boot_at_ms)?;
    let output = directory.join(text(&policy()["outputFile"]));
    record["state"] = json!("abandoned");
    capture::settle_pending(&mut record, "abandoned");
    record["finishedAtMs"] = json!(finished);
    record["durationMs"] = json!(finished.saturating_sub(number(&record["startedAtMs"])));
    record["reason"] = json!(reason);
    record["result"] = json!(result_lines(&output));
    if let Some(failure) = first_failure(&head_lines(&output)) { record["firstFailure"] = failure; }
    write_record(directory, &record).ok()?;
    let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"];
    let seconds = (number(&record["durationMs"]) as f64 / 1000.0).round().to_string();
    let path = directory.to_string_lossy();
    let reason_key = format!("run.abandoned.{reason}");
    let pid = number(&record["pid"]).to_string();
    let line = ["en","de"].map(|language| {
        let reason_text = language_text::render(messages[reason_key.as_str()][language].as_str(), &reason_key, &[]);
        language_text::render(messages["run.abandoned"][language].as_str(), "run.abandoned", &[("id", text(&record["id"])), ("pid", pid.as_str()), ("reason", reason_text.as_str()), ("seconds", seconds.as_str()), ("path", path.as_ref())])
    }).join(" / ");
    #[cfg(windows)]
    let log = owned.open_append(text(&policy()["outputFile"]));
    #[cfg(not(windows))]
    let log = open_output(&output, false);
    if let Ok(mut file) = log { let _ = writeln!(file, "\n{line}"); }
    Some(record)
}

/// 🧹️ Finalizes every run of a runs folder whose owner is gone as `abandoned`, newest first, throttled by the declared interval through the mtime of a marker file unless `force`; answers the abandoned run ids. A concurrent caller leaves the sweep to its current owner.
pub fn reap_abandoned(runs: &Path, force: bool) -> Vec<String> {
    reap_with(runs, force, &seen, now(), process_identity::boot_epoch().unwrap_or(0))
}

/// 🧹️ [`reap_abandoned`] with the process table, the clock and the boot time passed in, the test seam.
pub fn reap_with(runs: &Path, force: bool, seen: &dyn Fn(u64) -> Seen, at: u64, boot_at_ms: u64) -> Vec<String> {
    let policy = policy();
    let marker = runs.join(text(&policy["reapMarkerFile"]));
    let recent = || !force && fs::metadata(&marker).and_then(|meta| meta.modified()).map(milliseconds_of)
        .is_ok_and(|touched| at.saturating_sub(touched) < number(&policy["reapIntervalMilliseconds"]));
    if recent() { return Vec::new(); }
    let Ok(path) = std::path::absolute(runs.join(text(&policy["reapLockFile"]))) else { return Vec::new(); };
    let Ok(lock) = PhysicalLock::open(&path) else { return Vec::new(); };
    if !lock.try_take(PhysicalLockMode::Exclusive).unwrap_or(false) || recent() { return Vec::new(); }
    let Ok(entries) = fs::read_dir(runs) else { return Vec::new(); };
    let mut names: Vec<String> = entries.filter_map(Result::ok).filter(|entry| entry.path().is_dir()).filter_map(|entry| entry.file_name().into_string().ok()).collect();
    names.sort();
    names.reverse();
    let abandoned = names.into_iter().filter(|name| abandon_directory(&runs.join(name), seen, boot_at_ms, at).is_some()).collect();
    if lock.verify().is_ok() { let _ = fs::write(&marker, b""); }
    abandoned
}

fn milliseconds_of(time: std::time::SystemTime) -> u64 { semio_framework_agent_sessions::milliseconds(time) }

#[cfg(test)]
#[path = "🧪️tests/🔎️process-lookup/🦀️.rs"]
mod process_lookup_tests;

#[cfg(test)]
#[path = "🧪️tests/reap-concurrency.rs"]
mod reap_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_ids_match_shared_native_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in rows(&fixture["ids"]) {
            assert_eq!(run_id(number(&row["atMs"]), number(&row["pid"]) as u32, text(&row["random"])), text(&row["id"]));
        }
    }

    #[test]
    fn run_locations_match_shared_checkout_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let base = std::env::temp_dir().join(format!("rr-{}-{}", std::process::id(), now()));
        for (index, row) in rows(&fixture["routing"]).iter().enumerate() {
            let area = base.join(index.to_string());
            fs::create_dir_all(&area).unwrap();
            let area = fs::canonicalize(area).unwrap();
            let root = area.join(text(&row["root"]));
            fs::create_dir_all(&root).unwrap();
            let sealed = row["markers"] == true;
            if sealed {
                for marker in rows(&policy()["sealedCheckout"]["markers"]) {
                    fs::write(root.join(text(marker)), "sealed").unwrap();
                }
            }
            let state = row["state"].as_str().map(|value| if value == "relative" { value.into() }
                else { area.join(value).to_string_lossy().into_owned() });
            let env = |name: &str| if name == "SEMIO_MACHINE_STATE_DIRECTORY" { state.clone() } else { None };
            let expected = match row["expectedWhenDeclarationExceedsBudget"].as_str() {
                Some(fallback) if machine_state::declared(&env).is_none() => {
                    let short = if cfg!(windows) { "C:\\run-record-fixture" } else { "/run-record-fixture" };
                    let declared = |name: &str| (name == "SEMIO_MACHINE_STATE_DIRECTORY").then(|| short.to_owned());
                    assert_eq!(directory(&root, &declared), Some(Path::new(short).join("f/runs")));
                    fallback
                }
                _ => text(&row["expected"]),
            };
            let run = Run::start_build(&root, &["tools".into(), "verify".into(), "rust".into()], &env).unwrap();
            assert_eq!(run.directory.parent(), Some(area.join(expected).as_path()), "{row}");
            run.finish(0);
            if sealed { assert_eq!(fs::read_dir(root).unwrap().count(), 2, "{row}"); }
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn new_run_and_each_record_publication_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let expected = &fixture["privateStorage"];
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("rr-private-{}-{}", std::process::id(), now()));
        let run = Run::start(&root, &["tools".into()], &|_| None).unwrap();
        let directory = run.directory.clone();
        let mode = |path: &Path| u64::from(fs::metadata(path).unwrap().permissions().mode() & 0o777);
        let verify = || {
            assert_eq!(mode(&directory), number(&expected["directoryMode"]));
            for name in rows(&expected["files"]) {
                assert_eq!(mode(&directory.join(text(name))), number(&expected["fileMode"]));
            }
        };
        verify();
        run.finish(0);
        verify();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn record_owns_output_references_and_settlement() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("nr-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let ticket = root.join("ticket").to_string_lossy().into_owned();
        let env = |name: &str| (name == "SEMIO_TICKET_FOLDER").then(|| ticket.clone());
        let args = ["session".into(), "list".into(), "--json".into()];
        let mut run = Run::start(&root, &args, &env).unwrap();
        let directory = run.directory.clone();
        #[cfg(windows)]
        let verify_acl = || {
            let owned = private_windows::Directory::open(&directory).unwrap();
            owned.open_read(text(&policy()["recordFile"])).unwrap();
            owned.open_read(text(&policy()["outputFile"])).unwrap();
        };
        #[cfg(windows)]
        verify_acl();
        run.copy(b"{\"version\":1}\n");
        let record = directory.join("run.json");
        let started: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        assert_eq!(started["command"], "repo session list --json");
        assert_eq!(started["state"], "running");
        run.finish(0);
        let finished: Value = serde_json::from_slice(&fs::read(record).unwrap()).unwrap();
        assert_eq!(finished["state"], "finished");
        assert_eq!(finished["exitCode"], 0);
        #[cfg(windows)]
        verify_acl();
        assert_eq!(fs::read(directory.join("output.log")).unwrap(), b"{\"version\":1}\n");
        let reference: Value = serde_json::from_slice(&fs::read(Path::new(&ticket).join("🗑️generated/run-references.jsonl")).unwrap()).unwrap();
        assert_eq!(reference["id"], finished["id"]);
        assert_eq!(reference["path"], directory.to_string_lossy().as_ref());
        assert!(Run::start(&root, &args, &|name| (name == "SEMIO_RUN_DIRECTORY").then(|| "parent".into())).is_none());
        let build = ["--tool=semio".into(), "run-many".into(), "--dry-run".into()];
        assert!(Run::start(&root, &build, &env).is_none());
        let build = Run::start_build(&root, &build, &env).unwrap();
        assert_eq!(build.record["command"], "repo --tool=semio run-many --dry-run");
        build.finish(0);

    }

    #[test]
    fn a_warden_cancel_below_the_run_is_noted_in_both_languages_and_recorded() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("wn-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let host = root.join("host");
        fs::create_dir_all(host.join("warden/cancelled")).unwrap();
        let run = Run::start_build(&root, &["cargo".into(), "test".into()], &|_| None).unwrap();
        let directory = run.directory.clone();
        let at = now();
        let cancel = |pid: u64, ancestors: Vec<u64>, id: &str| fs::write(host.join(format!("warden/cancelled/{id}.json")),
            json!({"version":1,"pid":pid,"kind":"cargo","owner":"cargo test -p dag","megabytes":7112,"atMs":at,"reason":"danger","ancestors":ancestors,"grantMegabytes":6144}).to_string()).unwrap();
        cancel(41, vec![42, 1], "41.other");
        cancel(7, vec![u64::from(std::process::id()), 1], "7.mine");
        fs::write(host.join("warden/alarms.jsonl"), format!("{}\n", json!({"id":"7.mine","reason":"danger","trigger":"compressed-ceiling","text":{"en":"compressed memory reached its danger ceiling","de":"komprimierter Speicher erreichte seine Gefahrengrenze"}}))).unwrap();
        run.settle_in(143, "failed", &host);
        let record: Value = serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap();
        assert_eq!(record["terminator"], json!({"by":"warden","alarm":"7.mine","pid":7,"kind":"cargo","owner":"cargo test -p dag","megabytes":7112,"grantMegabytes":6144,"reason":"danger","trigger":"compressed-ceiling","atMs":at}));
        let log = String::from_utf8(fs::read(directory.join("output.log")).unwrap()).unwrap();
        for part in ["cargo process 7 (cargo test -p dag)", "7112 MB of its 6144 MB grant", "compressed-ceiling", "danger ceiling", "Prozess 7", "7112 MB seiner 6144 MB Zusage", "Gefahrengrenze"] {
            assert!(log.contains(part), "{part}: {log:?}");
        }
        assert!(!log.contains("41.other"));
        let quiet = Run::start_build(&root, &["cargo".into(), "test".into()], &|_| None).unwrap();
        let quiet_directory = quiet.directory.clone();
        quiet.settle_in(0, "finished", &host);
        let record: Value = serde_json::from_slice(&fs::read(quiet_directory.join("run.json")).unwrap()).unwrap();
        assert!(record.get("terminator").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_child_leaves_a_failed_record_and_its_output_in_the_log() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("sv-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let env = |_: &str| None;
        for (script, code, state) in [("echo out-line; echo err-line >&2; exit 3", 3, "failed"), ("echo fine", 0, "finished")] {
            let run = Run::start_build(&root, &["dependencies".into(), "ensure".into()], &env).unwrap();
            let directory = run.directory.clone();
            let mut command = std::process::Command::new("sh");
            command.args(["-c", script]);
            assert_eq!(run.supervise_attached(&mut command, Attached { stdin: false, stdout: false, stderr: false }, &|| None).unwrap(), code);
            let record: Value = serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap();
            assert_eq!((record["state"].as_str(), record["exitCode"].as_i64()), (Some(state), Some(i64::from(code))));
            let log = String::from_utf8(fs::read(directory.join("output.log")).unwrap()).unwrap();
            assert!(!log.is_empty() && log.contains(if code == 0 { "fine" } else { "out-line" }), "{log:?}");
            if code != 0 { assert!(log.contains("err-line"), "{log:?}"); }
        }
        let run = Run::start_build(&root, &["dependencies".into(), "ensure".into()], &env).unwrap();
        let directory = run.directory.clone();
        assert!(run.supervise_attached(&mut std::process::Command::new("/nonexistent/semio-child"), Attached { stdin: false, stdout: false, stderr: false }, &|| None).is_err());
        let record: Value = serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap();
        assert_eq!((record["state"].as_str(), record["exitCode"].as_i64()), (Some("failed"), Some(2)));
    }

    #[cfg(unix)]
    #[test]
    fn a_terminal_stream_stays_inherited_and_a_signal_cancels_the_record() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("sc-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let env = |_: &str| None;
        let args = ["dependencies".into(), "ensure".into()];
        let read = |directory: &Path| -> (Value, String) {
            (serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap(), String::from_utf8(fs::read(directory.join("output.log")).unwrap()).unwrap())
        };

        let run = Run::start_build(&root, &args, &env).unwrap();
        let directory = run.directory.clone();
        let mut command = std::process::Command::new("sh");
        let forwarded = root.join("forwarded");
        command.args(["-c", "echo to-terminal; echo to-log >&2; exit 4"]).stdout(File::create(&forwarded).unwrap());
        let terminal_output = Attached { stdin: true, stdout: true, stderr: false };
        assert_eq!(run.supervise_attached(&mut command, terminal_output, &|| None).unwrap(), 4);
        let (record, log) = read(&directory);
        assert_eq!((record["state"].as_str(), record["exitCode"].as_i64()), (Some("failed"), Some(4)));
        assert_eq!(log, "to-log\n");
        assert_eq!(fs::read_to_string(forwarded).unwrap(), "to-terminal\n");
        assert_eq!(record["capture"]["stdout"], json!({"route":"inherited","completeness":"partial","reason":"inherited"}));
        assert_eq!(record["capture"]["stderr"]["route"], "supervisor-pipe");

        let run = Run::start_build(&root, &args, &env).unwrap();
        let directory = run.directory.clone();
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "echo started; exec sleep 30"]);
        let begun = std::time::Instant::now();
        let code = run.supervise_attached(&mut command, Attached { stdin: false, stdout: false, stderr: false }, &|| Some(15)).unwrap();
        assert!(begun.elapsed() < std::time::Duration::from_secs(20));
        assert_eq!(code, 143);
        let (record, log) = read(&directory);
        assert_eq!((record["state"].as_str(), record["exitCode"].as_i64()), (Some("cancelled"), Some(143)));
        assert!(log.contains("started") || log.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_full_run_log_marks_only_the_stream_with_lost_bytes() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("capture-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let mut run = Run::start_build(&root, &["tools".into()], &|_| None).unwrap();
        let directory = run.directory.clone();
        run.bytes = number(&policy()["maximumOutputBytes"]);
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "echo ignored; echo also-ignored"]);
        assert_eq!(run.supervise_attached(&mut command, Attached { stdin: false, stdout: false, stderr: false }, &|| None).unwrap(), 0);
        let record: Value = serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap();
        assert_eq!(record["capture"]["stdout"], json!({"route":"supervisor-pipe","completeness":"partial","reason":"limit"}));
        assert!(record["capture"]["stderr"].get("reason") != Some(&json!("limit")));
        assert_eq!(fs::read_to_string(directory.join("output.log")).unwrap(), text(&policy()["truncatedLine"]));
    }

    #[test]
    fn preinstalled_child_pipes_keep_their_bytes_and_record_wait_evidence() {
        use std::process::{Command, Stdio};
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("piped-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        for waited in [true, false] {
            let run = Run::start_build(&root, &["tools".into()], &|_| None).unwrap();
            let directory = run.directory.clone();
            let read_record = || -> Value { serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap() };
            #[cfg(unix)]
            let mut command = {
                let mut command = Command::new("sh");
                command.args(["-c", "echo owned-out; echo owned-err >&2"]);
                command
            };
            #[cfg(windows)]
            let mut command = {
                let mut command = Command::new("cmd.exe");
                command.args(["/d", "/c", "(echo owned-out)&(echo owned-err>&2)"]);
                command
            };
            let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            let stdout = child.stdout.take().unwrap();
            let stderr = child.stderr.take().unwrap();
            let pending = json!({"route":"supervisor-pipe","completeness":"pending"});
            let code = run.finish_piped(stdout, stderr, || {
                let current = read_record();
                assert_eq!(current["state"], "running");
                assert_eq!(current["capture"], json!({"stdout": pending, "stderr": pending}));
                (child.wait().unwrap().code().unwrap(), waited)
            });
            assert_eq!(code, 0);
            let final_record = read_record();
            assert_eq!(final_record["state"], "finished");
            for name in ["stdout", "stderr"] {
                let stream = &final_record["capture"][name];
                assert_eq!(stream["route"], "supervisor-pipe");
                if waited {
                    assert_ne!(stream["completeness"], "pending");
                } else {
                    assert_eq!(stream, &json!({"route":"supervisor-pipe","completeness":"unknown","reason":"wait-error"}));
                }
            }
            let text = fs::read_to_string(directory.join("output.log")).unwrap();
            let mut lines: Vec<_> = text.lines().collect();
            lines.sort_unstable();
            assert_eq!(lines, ["owned-err", "owned-out"]);
        }
    }

    fn birth(value: &Value) -> Seen {
        match value.as_str() { Some("gone") => Seen::Gone, Some(_) => Seen::Unknown, None => Seen::Born(number(value)) }
    }

    #[test]
    fn forwarded_failure_capture_uses_the_run_record_prefix_limit() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/failure-prefix.json")).unwrap();
        let limit = number(&policy()["failureScanBytes"]) as usize;
        let last = text(&fixture["lastRetained"]).as_bytes();
        let filler = text(&fixture["filler"]).as_bytes()[0];
        let chunk = [filler; 8192];
        let before = limit - last.len();
        let mut output = Vec::new();
        for _ in 0..before / chunk.len() {
            retain_failure_prefix(&mut output, &chunk);
        }
        retain_failure_prefix(&mut output, &chunk[..before % chunk.len()]);
        let final_chunk = [last,text(&fixture["discarded"]).as_bytes()].concat();
        retain_failure_prefix(&mut output, &final_chunk);
        retain_failure_prefix(&mut output, text(&fixture["discarded"]).as_bytes());
        assert_eq!(output.len(), limit);
        assert!(output.ends_with(text(&fixture["expectedSuffix"]).as_bytes()));
    }

    #[test]
    fn first_failures_match_shared_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in rows(&fixture["failures"]) {
            let lines: Vec<String> = rows(&row["lines"]).iter().map(|line| text(line).to_owned()).collect();
            let found = first_failure(&lines).unwrap_or(Value::Null);
            assert_eq!(found, row["expected"], "{}", text(&row["name"]));
        }
        let line = failure_text(&json!({"kind":"cargo","task":"semio-a","line":"x"}));
        assert_eq!(line, "First failure (rustc) in semio-a: x / Erster Fehler (rustc) in semio-a: x");
    }

    #[test]
    fn abandon_reasons_match_shared_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in rows(&fixture["abandons"]) {
            let seen = birth(&row["birth"]);
            let reason = abandon_reason(&row["record"], &|_| seen, number(&row["bootAtMs"]));
            assert_eq!(reason, row["reason"].as_str(), "{}", text(&row["name"]));
        }
    }

    #[test]
    fn a_stale_running_record_is_finalized_as_abandoned_with_its_output_tail_and_a_live_one_is_not() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let runs = output.join(format!("ab-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(runs.clone());
        let started = now().saturating_sub(60_000);
        let make = |name: &str, pid: u64, log: &str| {
            let directory = runs.join(name);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("output.log"), log).unwrap();
            fs::write(directory.join("run.json"), json!({"version":1,"id":name,"command":"repo cache gc --idle","pid":pid,"startedAtMs":started,"state":"running"}).to_string()).unwrap();
            directory
        };
        let dead = make("20261206T124303378Z-4001-aaaaaa", 4001, "scanning\nerror[E0308]: mismatched types\nerror: could not compile `gc` (lib)\n");
        let alive = make("20261206T124303378Z-4002-bbbbbb", 4002, "");
        let reused = make("20261206T124303378Z-4003-cccccc", 4003, "");
        let table = |pid: u64| match pid { 4001 => Seen::Gone, 4002 => Seen::Born(started), _ => Seen::Born(started + 600_000) };
        let reaped = reap_with(&runs, true, &table, now(), 0);
        assert_eq!(reaped, ["20261206T124303378Z-4003-cccccc", "20261206T124303378Z-4001-aaaaaa"]);
        let record = |directory: &Path| -> Value { serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap() };
        let found = record(&dead);
        assert_eq!((found["state"].as_str(), found["reason"].as_str()), (Some("abandoned"), Some("owner-gone")));
        assert!(number(&found["durationMs"]) >= 60_000);
        assert_eq!(found["firstFailure"], json!({"kind":"cargo","task":"gc","line":"error[E0308]: mismatched types"}));
        assert!(rows(&found["result"]).iter().any(|line| text(line).contains("could not compile")));
        assert!(fs::read_to_string(dead.join("output.log")).unwrap().contains("Lauf 20261206T124303378Z-4001-aaaaaa ist verwaist"));
        assert_eq!(record(&reused)["reason"], "pid-reused");
        assert_eq!(record(&alive)["state"], "running");
        assert!(reap_with(&runs, false, &table, now(), 0).is_empty());
        assert!(abandon_directory(&dead, &table, 0, now()).is_none());
    }

    #[test]
    fn a_dropped_run_never_stays_running() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("dr-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let run = Run::start_build(&root, &["cache".into(), "gc".into(), "--idle".into()], &|_| None).unwrap();
        let directory = run.directory.clone();
        drop(run);
        let record: Value = serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap();
        assert_eq!((record["state"].as_str(), record["exitCode"].as_i64()), (Some("failed"), Some(2)));
        assert!(record["durationMs"].is_u64());
    }

    #[cfg(unix)]
    #[test]
    fn a_child_killed_by_a_signal_finalizes_its_record_with_signal_duration_result_and_first_failure() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("sk-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let run = Run::start_build(&root, &["cache".into(), "gc".into(), "--idle".into()], &|_| None).unwrap();
        let directory = run.directory.clone();
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "echo working; echo \"thread 'gc::idle' (1) panicked at a.rs:1:1:\" >&2; echo boom >&2; kill -9 $$"]);
        assert_eq!(run.supervise_attached(&mut command, Attached { stdin: false, stdout: false, stderr: false }, &|| None).unwrap(), 137);
        let record: Value = serde_json::from_slice(&fs::read(directory.join("run.json")).unwrap()).unwrap();
        assert_eq!((record["state"].as_str(), record["exitCode"].as_i64(), record["signal"].as_i64()), (Some("failed"), Some(137), Some(9)));
        assert!(record["durationMs"].is_u64() && record["finishedAtMs"].is_u64());
        assert!(rows(&record["result"]).iter().any(|line| text(line) == "working"));
        assert_eq!(record["firstFailure"], json!({"kind":"panic","task":"gc::idle","line":"thread 'gc::idle' (1) panicked at a.rs:1:1: boom"}));
        let log = fs::read_to_string(directory.join("output.log")).unwrap();
        assert!(log.contains("First failure (panic) in gc::idle") && log.contains("Erster Fehler (Panik) in gc::idle"), "{log:?}");
    }
}
