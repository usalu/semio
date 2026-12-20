//! 🚪️ Reads the status, list and readiness projections of the serve supervisor without starting a runtime.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_js_regex::Regex;
use semio_framework_runtime_language::render;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

#[path = "../🧮️core/🦀️.rs"]
mod journal;
use journal::{Phase, Record, POLICY, SCHEMA};

#[path = "🚦️arguments/🦀️.rs"]
mod arguments;
use arguments::{route, Request};

#[path = "📜️logs/🦀️.rs"]
mod logs;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "🛑️stop/🦀️.rs"]
mod stop;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "../🥾️supervisor/🦀️.rs"]
mod native_supervisor;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "🛑️stop/⌨️command/🦀️.rs"]
mod stop_command;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "🚀️start/🦀️.rs"]
mod start_command;


static LANGUAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../🔨️modules/⚙️runtime/🗣️language/🔣️.json")).expect("serve language protocol"));
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(policy_text("namePattern"), "u").expect("serve name pattern"));

fn policy_text(key: &str) -> &str {
    POLICY[key].as_str().expect("serve policy text")
}

fn message(language: &str, key: &str, fields: &[(&str, &str)]) -> String {
    let template = SCHEMA["definitions"]["Messages"]["const"]["messages"][key][language].as_str();
    render(template, key, fields)
}

fn summary(record: &Record, language: &str) -> String {
    let name = record.name();
    match record.phase() {
        Phase::Ready => match record.url() {
            Some(url) => message(language, "phase.ready", &[("name", name), ("url", url)]),
            None => message(language, "phase.ready.noaddress", &[("name", name)]),
        },
        Phase::Building => message(language, "phase.building", &[("name", name), ("bytes", &record.log_bytes().unwrap_or_default().to_string())]),
        Phase::Starting => message(language, "phase.starting", &[("name", name)]),
        Phase::Stopped => message(language, "phase.stopped", &[("name", name)]),
        Phase::Failed => {
            let code = record.exit_code().unwrap_or(-1).to_string();
            let reason = format!("reason.{}", record.failure().unwrap_or("exited"));
            let reason = message(language, &reason, &[("code", &code)]);
            let first = record.first_failure().map_or_else(String::new, |line| message(language, "first", &[("line", line)]));
            message(language, "phase.failed", &[("name", name), ("reason", &reason), ("first", &first)])
        }
    }
}

#[derive(Serialize)]
struct List {
    version: u8,
    serves: Vec<Record>,
}

fn read_all(root: &Path, now: u64, cancelled: &dyn Fn() -> bool) -> Option<List> {
    let mut serves = Vec::new();
    for entry in fs::read_dir(root).into_iter().flatten() {
        if cancelled() { return None; }
        let Ok(entry) = entry else { continue };
        let Ok(name) = entry.file_name().into_string() else { continue };
        if !NAME.is_match(&name) { continue; }
        if let Some(record) = journal::read(&entry.path(), now, session_store::alive) {
            serves.push((name, record));
        }
    }
    serves.sort_unstable_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    Some(List { version: 1, serves: serves.into_iter().map(|(_, record)| record).collect() })
}

fn result(line: &str) -> io::Result<()> {
    writeln!(io::stdout().lock(), "{line}")
}

fn diagnostic(line: &str) -> io::Result<()> {
    writeln!(io::stderr().lock(), "{line}")
}

fn unknown(name: &str, language: &str) -> io::Result<i32> {
    diagnostic(&message(language, "unknown", &[("name", name)]))?;
    Ok(POLICY["exit"]["usage"].as_i64().expect("serve usage exit") as i32)
}

fn print_json(value: &impl Serialize) -> io::Result<()> {
    result(&serde_json::to_string_pretty(value).expect("serve records are JSON"))
}

fn show(record: &Record, json: bool, language: &str) -> io::Result<()> {
    if json { print_json(record) } else { result(&summary(record, language)) }
}

fn status(directory: &Path, name: &str, now: u64, json: bool, language: &str) -> io::Result<i32> {
    let Some(record) = journal::read(directory, now, session_store::alive) else {
        return unknown(name, language);
    };
    show(&record, json, language)?;
    Ok(i32::from(record.phase() == Phase::Failed))
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Starting => "starting", Phase::Building => "building", Phase::Ready => "ready",
        Phase::Failed => "failed", Phase::Stopped => "stopped",
    }
}

fn display_seconds(seconds: f64) -> String {
    if seconds < 1e-6 { format!("{seconds:e}") }
    else if seconds >= 1e21 { format!("{seconds:e}").replace('e', "e+") }
    else { seconds.to_string() }
}

#[derive(Serialize)]
struct TimedOut<'a> {
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    record: Option<&'a Record>,
    timeout: bool,
}

fn journal_unavailable(name: &str, language: &str) -> io::Result<i32> {
    diagnostic(&message(language, "journal.unavailable", &[("name", name)]))?;
    Ok(POLICY["exit"]["failed"].as_i64().expect("serve failure exit") as i32)
}

fn wait(directory: &Path, name: &str, seconds: f64, json: bool, language: &str) -> io::Result<i32> {
    let cancellation = version::observe_cancellation();
    let cancelled = || cancellation.as_ref().is_some_and(|check| check());
    let start = Instant::now();
    let poll = Duration::from_millis(POLICY["pollMilliseconds"].as_u64().expect("serve poll interval"));
    let mut shown = None;
    let mut watch = None;
    loop {
        if cancelled() { return Ok(130); }
        if watch.is_none() {
            watch = semio_framework_filesystem_workspace::ObservedDirectory::open(directory).ok().map(journal::Watch::new);
            if watch.is_none() && !directory.exists() { return unknown(name, language); }
        }
        let mut record = match watch.as_mut() {
            Some(watch) => match watch.observe(session_store::now(), session_store::alive, &cancelled) {
                Ok(record) => record,
                Err(error) if error.kind() == io::ErrorKind::Interrupted && cancelled() => return Ok(130),
                Err(_) => return journal_unavailable(name, language),
            },
            None => None,
        };
        if let (Some(watch), Some(record)) = (watch.as_ref(), record.as_mut()) {
            if shown != Some(record.phase()) {
                shown = Some(record.phase());
                diagnostic(&message(language, "wait.progress", &[("name", name), ("phase", phase_name(record.phase()))]))?;
            }
            if matches!(record.phase(), Phase::Ready | Phase::Failed | Phase::Stopped) {
                journal::describe(watch.held(), directory, record);
                show(record, json, language)?;
                return Ok(i32::from(record.phase() != Phase::Ready));
            }
        }
        let remaining = seconds - start.elapsed().as_secs_f64();
        if remaining <= 0.0 {
            if let (Some(watch), Some(record)) = (watch.as_ref(), record.as_mut()) {
                journal::describe(watch.held(), directory, record);
            }
            if json { print_json(&TimedOut { record: record.as_ref(), timeout: true })?; }
            else {
                let phase = record.as_ref().map_or(Phase::Starting, |record| record.phase());
                result(&message(language, "wait.timeout", &[("name", name), ("seconds", &display_seconds(seconds)), ("phase", phase_name(phase))]))?;
            }
            return Ok(3);
        }
        std::thread::sleep(Duration::from_secs_f64(remaining.min(poll.as_secs_f64())));
    }
}

/// 🧷️ Dispatches the exact internal worker; native custody still requires the live inherited adoption.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub fn try_run_supervisor_worker(arguments: &[std::ffi::OsString]) -> Option<i32> {
    if !native_supervisor::is_worker(arguments) { return None; }
    let Some(cancelled) = version::observe_cancellation() else { return Some(2) };
    native_supervisor::try_run_worker(arguments, &|| cancelled().then_some(semio_framework_process_owned_child::Stop::Interrupt))
        .map(|outcome| outcome.unwrap_or(1))
}

/// 🚦️ Dispatches the native serve lifecycle for an admitted local checkout.
pub fn try_run(args: &[String]) -> Option<i32> {
    let request = route(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let usage = POLICY["exit"]["usage"].as_i64().expect("serve usage exit") as i32;
    let offered = SCHEMA["definitions"]["Messages"]["const"]["languages"].as_array().expect("serve languages");
    let language = match version::language(&LANGUAGE, offered, args, &env, version::system_languages) {
        Ok(language) => language,
        Err(error) => return Some(diagnostic(&error).map_or(1, |_| usage)),
    };
    let (request, json) = match request {
        Ok(request) => request,
        Err(fault) => return Some(fault.emit(language).map_or(1, |_| usage)),
    };
    let start = version::start_directory(&env).ok();
    let Some(root) = start.as_deref().and_then(|start| version::paired_root(start).ok().flatten()) else {
        return Some(diagnostic(&message(language, "workspace.required", &[])).map_or(1, |_| usage));
    };
    let directory = POLICY["directory"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    let base = machine_state::path(root, directory, &env);
    let outcome = match request {
        Request::Start(launch) => {
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            { start_command::run(root, &base, launch, language) }
            #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
            { let _ = launch; diagnostic(&message(language, "platform.unsupported", &[])).map(|_| 1) }
        }
        Request::Stop(name, seconds) => {
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            { stop_command::run(&base.join(name), name, seconds, json, language) }
            #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
            { let _ = (name, seconds); diagnostic(&message(language, "platform.unsupported", &[])).map(|_| 1) }
        }
        Request::Wait(name, seconds) => wait(&base.join(name), name, seconds, json, language),
        Request::Logs(name, count, follow) => logs::run(&base.join(name), name, count, follow, language),
        Request::Status(name) => status(&base.join(name), name, session_store::now(), json, language),
        Request::List => {
            let cancelled = version::observe_cancellation();
            let cancelled = || cancelled.as_ref().is_some_and(|check| check());
            let Some(list) = read_all(&base, session_store::now(), &cancelled) else { return Some(130) };
            if cancelled() { return Some(130); }
            let output = if json { print_json(&list) }
            else if list.serves.is_empty() { result(&message(language, "list.empty", &[])) }
            else { list.serves.iter().try_for_each(|record| show(record, false, language)) };
            output.map(|_| 0)
        }
    };
    Some(outcome.unwrap_or(1))
}

#[cfg(test)]
#[test]
fn unknown_serve_routes_keep_the_native_usage_exit() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/unknown-views.json")).unwrap();
    let name = fixture["name"].as_str().unwrap();
    let directory = std::env::temp_dir().join(format!("semio-serve-{}-{}", std::process::id(), session_store::now())).join(name);
    assert!(!directory.exists());
    let expected = fixture["exit"].as_i64().unwrap() as i32;
    for language in ["en", "de"] {
        assert_eq!(message(language, "unknown", &[("name", name)]), fixture["messages"][language].as_str().unwrap());
        for row in fixture["args"].as_array().unwrap() {
            let words = row.as_array().unwrap();
            let mut args = vec!["serve".to_owned(), words[0].as_str().unwrap().to_owned(), name.to_owned()];
            args.extend(words[1..].iter().map(|word| word.as_str().unwrap().to_owned()));
            let (query, json) = route(&args).expect("native query route").expect("valid query");
            let exit = match query {
                Request::Status(name) => status(&directory, name, 0, json, language),
                Request::Wait(name, seconds) => wait(&directory, name, seconds, json, language),
                Request::Logs(name, count, follow) => logs::run(&directory, name, count, follow, language),
                _ => panic!("unexpected native query route"),
            };
            assert_eq!(exit.unwrap(), expected);
        }
    }
}

#[cfg(test)]
#[test]
fn serve_list_filters_retired_generations_and_checks_cancellation() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/root-retirement.json")).unwrap();
    let journal_fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/journal-read.json")).unwrap();
    let started = journal_fixture["journal"].as_array().unwrap().iter().find(|row| row["kind"] == "started").unwrap();
    let root = Scratch(std::env::temp_dir().join(format!("semio-serve-list-{}-{}", std::process::id(), session_store::now())));
    fs::create_dir(&root.0).unwrap();
    for row in fixture["list"]["directories"].as_array().unwrap() {
        let name = row.as_str().unwrap();
        let directory = root.0.join(name);
        fs::create_dir(&directory).unwrap();
        let mut event = started.clone();
        event["name"] = Value::String(name.into());
        fs::write(directory.join(policy_text("journalFile")), event.to_string()).unwrap();
    }
    let list = read_all(&root.0, 0, &|| false).unwrap();
    let visible = serde_json::json!(list.serves.iter().map(Record::name).collect::<Vec<_>>());
    assert_eq!(visible, fixture["list"]["visible"]);
    assert!(read_all(&root.0, 0, &|| true).is_none());
}
