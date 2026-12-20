//! 🚪️ Reads the status, list and readiness projections of the serve supervisor without starting a runtime.

use super::{session_store, version};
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

enum Request<'a> { List, Status(&'a str), Wait(&'a str, f64), Logs(&'a str, usize, bool), Stop(&'a str, f64) }

fn request(args: &[String]) -> Option<(Request<'_>, bool)> {
    let mut args = args.iter().map(String::as_str);
    let mut words = Vec::new();
    let mut json = false;
    let mut timeout = None;
    let mut tail = None;
    let mut follow = false;
    while let Some(word) = args.next() {
        let (flag, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        match flag {
            "--json" if value.is_none() => json = true,
            "--timeout" => timeout = Some(value.or_else(|| args.next())?.trim().parse::<f64>().ok()?),
            "--tail" => tail = Some(value.or_else(|| args.next())?.trim().parse::<f64>().ok()?),
            "--follow" if value.is_none() => follow = true,
            "--language" => { value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?; }
            _ if !word.starts_with('-') => words.push(word),
            _ => return None,
        }
    }
    let words = words.strip_prefix(&["build"]).unwrap_or(&words);
    match words {
        ["serve", "list" | "status"] if timeout.is_none() && tail.is_none() && !follow => Some((Request::List, json)),
        ["serve", "status", name] if timeout.is_none() && tail.is_none() && !follow && NAME.is_match(name) => Some((Request::Status(name), json)),
        ["serve", "wait", name] if tail.is_none() && !follow && NAME.is_match(name) => {
            let seconds = timeout.unwrap_or_else(|| POLICY["readySeconds"].as_f64().expect("serve ready deadline"));
            (seconds.is_finite() && seconds > 0.0).then_some((Request::Wait(name, seconds), json))
        }
        ["serve", "stop", name] if tail.is_none() && !follow && NAME.is_match(name) => {
            let seconds = timeout.unwrap_or_else(|| POLICY["stopSeconds"].as_f64().expect("serve stop deadline"));
            (seconds.is_finite() && seconds > 0.0).then_some((Request::Stop(name, seconds), json))
        }
        ["serve", "logs", name] if timeout.is_none() && NAME.is_match(name) => {
            let count = tail.unwrap_or_else(|| POLICY["defaultTail"].as_f64().expect("serve default tail"));
            (count.is_finite() && count > 0.0).then_some((Request::Logs(name, count.floor() as usize, follow), json))
        }
        _ => None,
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

fn wait(directory: &Path, name: &str, seconds: f64, json: bool, language: &str) -> io::Result<i32> {
    let cancellation = version::observe_cancellation();
    let start = Instant::now();
    let poll = Duration::from_millis(POLICY["pollMilliseconds"].as_u64().expect("serve poll interval"));
    let mut shown = None;
    let mut held = None;
    loop {
        if cancellation.as_ref().is_some_and(|check| check()) { return Ok(130); }
        if held.is_none() {
            held = semio_framework_filesystem_workspace::ObservedDirectory::open(directory).ok();
            if held.is_none() && !directory.exists() { return unknown(name, language); }
        }
        let mut record = held.as_ref().and_then(|held| journal::observe(held, session_store::now(), session_store::alive));
        if let (Some(held), Some(record)) = (held.as_ref(), record.as_mut()) {
            if shown != Some(record.phase()) {
                shown = Some(record.phase());
                diagnostic(&message(language, "wait.progress", &[("name", name), ("phase", phase_name(record.phase()))]))?;
            }
            if matches!(record.phase(), Phase::Ready | Phase::Failed | Phase::Stopped) {
                journal::describe(held, directory, record);
                show(record, json, language)?;
                return Ok(i32::from(record.phase() != Phase::Ready));
            }
        }
        let remaining = seconds - start.elapsed().as_secs_f64();
        if remaining <= 0.0 {
            if let (Some(held), Some(record)) = (held.as_ref(), record.as_mut()) {
                journal::describe(held, directory, record);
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
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let launch = start_command::tail(args);
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    let launch: Option<&[String]> = None;
    let request = request(args);
    if request.is_none() && launch.is_none() { return None; }
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let messages = &SCHEMA["definitions"]["Messages"]["const"];
    let language = version::language(&LANGUAGE, messages["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let directory = POLICY["directory"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    let base = machine_state::path(root.clone(), directory, &env);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let Some(launch) = launch { return Some(start_command::run(&root, &base, launch, language).unwrap_or(1)); }
    let (request, json) = request?;
    if let Request::Stop(name, seconds) = request {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        return stop_command::try_run(&base.join(name), name, seconds, json, language).map(|result| result.unwrap_or(1));
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        { let _ = (name, seconds); return None; }
    }
    if let Request::Wait(name, seconds) = request {
        return Some(wait(&base.join(name), name, seconds, json, language).unwrap_or(1));
    }
    if let Request::Logs(name, count, follow) = request {
        return Some(logs::run(&base.join(name), name, count, follow, language).unwrap_or(1));
    }
    let now = session_store::now();
    if let Request::Status(name) = request {
        return Some(status(&base.join(name), name, now, json, language).unwrap_or(1));
    }
    let cancelled = version::observe_cancellation();
    let cancelled = || cancelled.as_ref().is_some_and(|check| check());
    let Some(list) = read_all(&base, now, &cancelled) else { return Some(130) };
    if cancelled() { return Some(130); }
    let output = if json { print_json(&list) }
    else if list.serves.is_empty() { result(&message(language, "list.empty", &[])) }
    else { list.serves.iter().try_for_each(|record| show(record, false, language)) };
    Some(i32::from(output.is_err()))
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
            let (query, json) = request(&args).expect("native query route");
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
