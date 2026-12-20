//! 🚀️ Admits an exact public serve launch to the native supervisor.

use super::{diagnostic, display_seconds, message, phase_name, print_json, result, show, version, TimedOut, NAME, POLICY};
use super::journal::{Phase, Record};
use super::native_supervisor::{self, Generation, Launch};
use semio_framework_repo_js_regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::Path;
use std::{fs, io, process::Child, sync::atomic::{AtomicU64, Ordering}};
use std::time::{Duration, Instant};

#[derive(Debug)]
struct Fault {
    key: &'static str,
    fields: Vec<(&'static str, String)>,
}

impl Fault {
    fn new(key: &'static str, fields: &[(&'static str, &str)]) -> Self {
        Self { key, fields: fields.iter().map(|(key, value)| (*key, (*value).to_owned())).collect() }
    }

    fn emit(&self, language: &str) -> std::io::Result<()> {
        let fields = self.fields.iter().map(|(key, value)| (*key, value.as_str())).collect::<Vec<_>>();
        diagnostic(&message(language, self.key, &fields))
    }
}

struct Start<'a> {
    name: String,
    target: &'a str,
    tool: Option<&'a str>,
    forwarded: &'a [String],
    json: bool,
    wait: bool,
    wait_seconds: f64,
    first_log: Duration,
    ready: Duration,
    pattern: Option<&'a str>,
}

/// 🧭️ Recognizes the exact public verb without consuming the launch's forwarded arguments.
pub(super) fn tail(mut args: &[String]) -> Option<&[String]> {
    let mut build = false;
    while let Some(word) = args.first() {
        let skip = if word == "build" && !build { build = true; 1 }
        else if word == "--language" && args.get(1).is_some_and(|value| !value.is_empty() && !value.starts_with('-')) { 2 }
        else if word.starts_with("--language=") && word.len() > "--language=".len() { 1 }
        else { break };
        args = &args[skip..];
    }
    let [owner, verb, rest @ ..] = args else { return None };
    (owner == "serve" && verb == "start").then_some(rest)
}

fn name(target: &str, requested: Option<&str>) -> Result<String, Fault> {
    let normalized = target.to_lowercase();
    let mut slug = String::new();
    let mut previous_separator = false;
    for character in normalized.chars() {
        let allowed = character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-');
        if allowed { slug.push(character); }
        else if !previous_separator { slug.push('-'); }
        previous_separator = !allowed;
    }
    let derived = slug.trim_start_matches(|character: char| !character.is_ascii_alphanumeric())
        .trim_end_matches('-').chars().take(64).collect::<String>();
    let given = requested.unwrap_or(&derived);
    if NAME.is_match(given) { Ok(given.to_owned()) }
    else { Err(Fault::new("name.invalid", &[("name", requested.unwrap_or(target))])) }
}

fn seconds(values: &BTreeMap<&str, &str>, flag: &str, default: &str) -> Result<f64, Fault> {
    let Some(value) = values.get(flag) else { return Ok(POLICY[default].as_f64().expect("serve duration policy")); };
    let text = value.trim();
    let lowered = text.to_ascii_lowercase();
    let radix = [("0x", 16), ("0o", 8), ("0b", 2)].into_iter().find(|(prefix, _)| lowered.starts_with(*prefix));
    let number = match radix {
        Some((_, radix)) => u64::from_str_radix(&text[2..], radix).ok().map(|parsed| parsed as f64),
        None => text.parse::<f64>().ok(),
    };
    number.filter(|value| value.is_finite() && *value > 0.0 && *value < (u64::MAX / 1000) as f64)
        .ok_or_else(|| Fault::new("option.number", &[("option", &format!("--{flag}")), ("value", value)]))
}

fn duration(seconds: f64) -> Duration {
    Duration::from_millis(((seconds * 1000.0) as u64).max(1))
}

fn parse(args: &[String]) -> Result<Start<'_>, Fault> {
    let mut values = BTreeMap::new();
    let mut flags = BTreeSet::new();
    let mut words = Vec::new();
    let mut forwarded = &args[args.len()..];
    let mut at = 0;
    while let Some(word) = args.get(at) {
        at += 1;
        if word == "--" { forwarded = &args[at..]; break; }
        let Some(option) = word.strip_prefix("--") else {
            words.push(word.as_str());
            continue;
        };
        let (key, inline) = option.split_once('=').map_or((option, None), |(key, value)| (key, Some(value)));
        let allowed = |list: &str| POLICY[list].as_array().expect("serve start options").iter().any(|entry| entry.as_str() == Some(key));
        if allowed("startValued") || key == "language" {
            let from_next = inline.is_none();
            let value = inline.or_else(|| args.get(at).map(String::as_str)).filter(|value| !value.is_empty())
                .ok_or_else(|| Fault::new("option.value", &[("option", &format!("--{key}"))]))?;
            if from_next { at += 1; }
            values.insert(key, value);
        } else if allowed("startPlain") && inline.is_none() {
            flags.insert(key);
        } else {
            return Err(Fault::new("option.unknown", &[("option", word)]));
        }
    }
    let target = match words.as_slice() {
        [one] => *one,
        [] => return Err(Fault::new("target.required", &[])),
        _ => return Err(Fault::new("usage", &[])),
    };
    let name = name(target, values.get("name").copied())?;
    let pattern = values.get("ready-pattern").copied();
    if let Some(value) = pattern {
        Regex::new(value, "u").map_err(|_| Fault::new("option.pattern", &[("value", value)]))?;
    }
    let first_log = seconds(&values, "first-log-timeout", "firstLogSeconds")?;
    let wait_seconds = seconds(&values, "timeout", "readySeconds")?;
    let ready = POLICY["readySeconds"].as_f64().expect("serve ready duration").max(first_log);
    Ok(Start {
        name, target, tool: values.get("tool").copied(), forwarded, json: flags.contains("json"),
        wait: flags.contains("wait-ready"), wait_seconds, first_log: duration(first_log), ready: duration(ready), pattern,
    })
}

impl Start<'_> {
    fn run_arguments(&self, workspace: &Path) -> Vec<OsString> {
        let mut args = vec![OsString::from("--repo"), workspace.as_os_str().to_owned(), "run".into(), self.target.into()];
        if let Some(tool) = self.tool { args.push(format!("--tool={tool}").into()); }
        args.push("--output=stream".into());
        if !self.forwarded.is_empty() {
            args.push("--".into());
            args.extend(self.forwarded.iter().map(OsString::from));
        }
        args
    }
}


fn exit(kind: &str) -> i32 {
    POLICY["exit"][kind].as_i64().expect("serve exit policy") as i32
}

fn complaint(language: &str, key: &str, fields: &[(&str, &str)], code: &str) -> io::Result<i32> {
    diagnostic(&message(language, key, fields))?;
    Ok(exit(code))
}

fn unproven(language: &str, name: &str) -> io::Result<i32> {
    complaint(language, "start.unproven", &[("name", name)], "failed")
}

fn conflict(language: &str, name: &str, record: &Record) -> io::Result<i32> {
    complaint(language, "conflict", &[("name", name), ("command", &record.argv().join(" "))], "usage")
}

fn matches_argv(record: &Record, expected: &[&str]) -> bool {
    record.argv().iter().map(String::as_str).eq(expected.iter().copied())
}

fn terminal(record: &Record) -> bool {
    matches!(record.phase(), Phase::Failed | Phase::Stopped)
}

enum Slot {
    Free,
    Opening,
    Owned(Generation),
}

#[derive(Debug, Eq, PartialEq)]
enum Occupied { Reuse, Conflict, Retire, Wait }

fn occupied(terminal: bool, retireable: bool, same: bool) -> Occupied {
    match (terminal, retireable, same) {
        (false, _, true) => Occupied::Reuse,
        (false, _, false) => Occupied::Conflict,
        (true, true, _) => Occupied::Retire,
        (true, false, _) => Occupied::Wait,
    }
}


fn slot(directory: &Path) -> io::Result<Slot> {
    match fs::symlink_metadata(directory) {
        Ok(info) if info.is_dir() => match native_supervisor::observe_generation(directory) {
            Ok(generation) => Ok(Slot::Owned(generation)),
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::WouldBlock) => Ok(Slot::Opening),
            Err(error) => Err(error),
        },
        Ok(_) => Err(io::ErrorKind::PermissionDenied.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Slot::Free),
        Err(error) => Err(error),
    }
}

fn wait(
    directory: &Path, start: &Start<'_>, mut generation: Generation, language: &str, cancelled: &impl Fn() -> bool,
) -> io::Result<i32> {
    let identity = generation.identity.clone();
    let began = Instant::now();
    let tick = Duration::from_millis(POLICY["pollMilliseconds"].as_u64().expect("serve wait interval"));
    let mut previous = None;
    loop {
        if cancelled() { return Ok(exit("interrupted")); }
        let record = &generation.record;
        let phase = record.phase();
        if previous != Some(phase) {
            diagnostic(&message(language, "wait.progress", &[("name", &start.name), ("phase", phase_name(phase))]))?;
            previous = Some(phase);
        }
        if phase == Phase::Ready || terminal(record) {
            show(record, start.json, language)?;
            return Ok(exit(if phase == Phase::Ready { "ready" } else { "failed" }));
        }
        let remaining = start.wait_seconds - began.elapsed().as_secs_f64();
        if remaining <= 0.0 {
            if start.json { print_json(&TimedOut { record: Some(record), timeout: true })?; }
            else {
                result(&message(language, "wait.timeout", &[("name", &start.name),
                    ("seconds", &display_seconds(start.wait_seconds)), ("phase", phase_name(phase))]))?;
            }
            return Ok(exit("timeout"));
        }
        std::thread::sleep(tick.min(Duration::from_secs_f64(remaining.min(tick.as_secs_f64()))));
        generation = match native_supervisor::observe_generation(directory) {
            Ok(current) if current.identity == identity => current,
            _ => return unproven(language, &start.name),
        };
    }
}

fn show_started(
    directory: &Path, start: &Start<'_>, generation: Generation, reused: bool,
    language: &str, cancelled: &impl Fn() -> bool,
) -> io::Result<i32> {
    if reused {
        diagnostic(&message(language, "reused", &[("name", &start.name), ("phase", phase_name(generation.record.phase()))]))?;
    }
    if start.wait { return wait(directory, start, generation, language, cancelled); }
    let record = &generation.record;
    if start.json || reused || terminal(record) { show(record, start.json, language)?; }
    else {
        let pid = record.supervisor_pid().unwrap_or_default().to_string();
        result(&message(language, "started", &[("name", &start.name), ("pid", &pid)]))?;
    }
    Ok(exit(if record.phase() == Phase::Failed { "failed" } else { "ready" }))
}

fn wait_for_launch(
    directory: &Path, start: &Start<'_>, mut worker: Child, expected: &[&str], until: Instant,
    language: &str, cancelled: &impl Fn() -> bool,
) -> io::Result<i32> {
    let tick = Duration::from_millis(POLICY["startPollMilliseconds"].as_u64().expect("serve start interval"));
    loop {
        if cancelled() { return Ok(exit("interrupted")); }
        let free = match slot(directory) {
            Ok(Slot::Owned(current)) => {
                let ours = current.record.supervisor_pid() == Some(i64::from(worker.id()));
                if ours || !terminal(&current.record) {
                    if !matches_argv(&current.record, expected) { return conflict(language, &start.name, &current.record); }
                    return show_started(directory, start, current, !ours, language, cancelled);
                }
                false
            }
            Ok(Slot::Free) => true,
            Ok(Slot::Opening) => false,
            Err(_) => return unproven(language, &start.name),
        };
        if worker.try_wait()?.is_some() {
            if let Some(record) = super::journal::read(directory, 0, |_| true)
                .filter(|record| record.supervisor_pid() == Some(i64::from(worker.id()))
                    && terminal(record) && matches_argv(record, expected)) {
                show(&record, start.json, language)?;
                return Ok(exit("failed"));
            }
            if free { return unproven(language, &start.name); }
        }
        let Some(left) = until.checked_duration_since(Instant::now()) else { return unproven(language, &start.name); };
        std::thread::sleep(tick.min(left));
    }
}

static RETIREMENT: AtomicU64 = AtomicU64::new(0);

/// 🚦️ Reuses or safely replaces a proven generation, then grants the exact native launch.
pub(super) fn run(workspace: &Path, root: &Path, args: &[String], language: &str) -> io::Result<i32> {
    let start = match parse(args) {
        Ok(start) => start,
        Err(fault) => { fault.emit(language)?; return Ok(exit("usage")); }
    };
    let Some(cancelled) = version::observe_cancellation() else { return unproven(language, &start.name); };
    if cancelled() { return Ok(exit("interrupted")); }
    if native_supervisor::prepare_root(root).is_err() { return unproven(language, &start.name); }
    let program = std::env::current_exe()?;
    let run_arguments = start.run_arguments(workspace);
    let Some(expected) = std::iter::once(program.as_os_str()).chain(run_arguments.iter().map(OsString::as_os_str))
        .map(std::ffi::OsStr::to_str).collect::<Option<Vec<_>>>() else {
        return unproven(language, &start.name);
    };
    let directory = root.join(&start.name);
    let until = Instant::now() + Duration::from_millis(POLICY["startAckMilliseconds"].as_u64().expect("serve start deadline"));
    let tick = Duration::from_millis(POLICY["startPollMilliseconds"].as_u64().expect("serve start interval"));
    loop {
        if cancelled() { return Ok(exit("interrupted")); }
        let Some(left) = until.checked_duration_since(Instant::now()) else { return unproven(language, &start.name); };
        match slot(&directory) {
            Ok(Slot::Free) => {
                let launch = Launch { name: &start.name, directory: &directory, working: workspace, program: &program,
                    words: &run_arguments, first_log: start.first_log, ready: start.ready, pattern: start.pattern };
                return match native_supervisor::launch_current(launch, left, &cancelled) {
                    Ok(worker) => wait_for_launch(&directory, &start, worker, &expected, until, language, &cancelled),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(exit("interrupted")),
                    Err(_) => unproven(language, &start.name),
                };
            }
            Ok(Slot::Owned(current)) => match occupied(terminal(&current.record), current.retireable, matches_argv(&current.record, &expected)) {
                Occupied::Reuse => return show_started(&directory, &start, current, true, language, &cancelled),
                Occupied::Conflict => return conflict(language, &start.name, &current.record),
                Occupied::Retire => {
                    let serial = RETIREMENT.fetch_add(1, Ordering::Relaxed);
                    let destination = format!(".retired-{}-{}-{serial}", std::process::id(), super::session_store::now());
                    if !cancelled() && native_supervisor::retire_generation(&directory, &destination, &current.identity).is_ok() { continue; }
                }
                Occupied::Wait => {}
            },
            Ok(Slot::Opening) => {}
            Err(_) => return unproven(language, &start.name),
        }
        std::thread::sleep(tick.min(left));
    }
}

#[cfg(test)]
#[test]
fn the_native_start_plan_keeps_the_shared_argument_and_deadline_contract() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/start-command.json")).unwrap();
    let arguments = |case: &serde_json::Value| case["arguments"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    for case in vectors["cases"].as_array().unwrap() {
        let args = arguments(case);
        let start = parse(&args).unwrap();
        let actual: Vec<_> = start.run_arguments(Path::new("<root>")).into_iter().map(|arg| arg.into_string().unwrap()).collect();
        assert_eq!(serde_json::json!({
            "name": start.name, "argumentsOfRun": actual, "firstLogMs": start.first_log.as_millis(),
            "readyMs": start.ready.as_millis(), "pattern": start.pattern,
        }), serde_json::json!({
            "name": case["name"], "argumentsOfRun": case["argumentsOfRun"], "firstLogMs": case["firstLogMs"],
            "readyMs": case["readyMs"], "pattern": case["pattern"],
        }));
    }
    for case in vectors["refusals"].as_array().unwrap() {
        let arguments = arguments(case);
        assert_eq!(parse(&arguments).err().unwrap().key, case["key"].as_str().unwrap());
    }
    for case in vectors["occupancy"].as_array().unwrap() {
        let flag = |name| case[name].as_bool().unwrap();
        let decision = occupied(flag("terminal"), flag("retireable"), flag("same"));
        let name = match decision {
            Occupied::Reuse => "reuse", Occupied::Conflict => "conflict",
            Occupied::Retire => "retire", Occupied::Wait => "wait",
        };
        assert_eq!(name, case["action"].as_str().unwrap());
    }
}
