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

#[cfg(test)]
#[path = "🛑️stop/🦀️.rs"]
mod stop;

#[cfg(test)]
#[path = "../🥾️supervisor/🦀️.rs"]
mod native_supervisor;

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

enum Request<'a> { List, Status(&'a str), Wait(&'a str, f64), Logs(&'a str, usize, bool) }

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
    let mut directories = fs::read_dir(root).into_iter().flatten().flatten()
        .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.path())))
        .collect::<Vec<_>>();
    directories.sort_unstable_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    let mut serves = Vec::new();
    for (_, directory) in directories {
        if cancelled() { return None; }
        if let Some(record) = journal::read(&directory, now, session_store::alive) {
            serves.push(record);
        }
    }
    Some(List { version: 1, serves })
}

fn result(line: &str) -> io::Result<()> {
    writeln!(io::stdout().lock(), "{line}")
}

fn diagnostic(line: &str) -> io::Result<()> {
    writeln!(io::stderr().lock(), "{line}")
}

fn print_json(value: &impl Serialize) -> io::Result<()> {
    result(&serde_json::to_string_pretty(value).expect("serve records are JSON"))
}

fn show(record: &Record, json: bool, language: &str) -> io::Result<()> {
    if json { print_json(record) } else { result(&summary(record, language)) }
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
    loop {
        let record = journal::read(directory, session_store::now(), session_store::alive);
        if let Some(record) = &record {
            if shown != Some(record.phase()) {
                shown = Some(record.phase());
                diagnostic(&message(language, "wait.progress", &[("name", name), ("phase", phase_name(record.phase()))]))?;
            }
            if matches!(record.phase(), Phase::Ready | Phase::Failed | Phase::Stopped) {
                show(record, json, language)?;
                return Ok(i32::from(record.phase() != Phase::Ready));
            }
        } else if !directory.exists() {
            diagnostic(&message(language, "unknown", &[("name", name)]))?;
            return Ok(1);
        }
        if cancellation.as_ref().is_some_and(|check| check()) { return Ok(130); }
        if start.elapsed().as_secs_f64() >= seconds {
            if json { print_json(&TimedOut { record: record.as_ref(), timeout: true })?; }
            else {
                let phase = record.as_ref().map_or(Phase::Starting, |record| record.phase());
                result(&message(language, "wait.timeout", &[("name", name), ("seconds", &display_seconds(seconds)), ("phase", phase_name(phase))]))?;
            }
            return Ok(3);
        }
        std::thread::sleep(poll);
    }
}

/// 🚦️ Dispatches the native read-only serve routes for an admitted local checkout.
pub fn try_run(args: &[String]) -> Option<i32> {
    let (request, json) = request(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let messages = &SCHEMA["definitions"]["Messages"]["const"];
    let language = version::language(&LANGUAGE, messages["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let directory = POLICY["directory"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    let base = machine_state::path(root, directory, &env);
    if let Request::Wait(name, seconds) = request {
        return Some(wait(&base.join(name), name, seconds, json, language).unwrap_or(1));
    }
    if let Request::Logs(name, count, follow) = request {
        return Some(logs::run(&base.join(name), name, count, follow, language).unwrap_or(1));
    }
    let now = session_store::now();
    if let Request::Status(name) = request {
        let record = journal::read(&base.join(name), now, session_store::alive)?;
        return Some(show(&record, json, language).map_or(1, |_| i32::from(record.phase() == Phase::Failed)));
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
