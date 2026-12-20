//! 🩺️ Reads, then reports, the local graph service without starting or stopping it.

#[path = "🪪️identity/🦀️.rs"]
mod identity;

use super::transport::{self, Interrupt};
use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_run_record::Run;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, BufRead, Read, Write};
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

type Environment<'a> = version::Environment<'a>;
const LIBRARY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("resident schema"));
static PROCESS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/🔖️identity/🧬️schema/🔣️.json")).expect("process identity schema"));

pub(super) fn host_policy() -> &'static Value { &SCHEMA["definitions"]["HostPolicy"]["const"] }

pub(super) fn remaining(deadline: Instant, interrupt: &Interrupt) -> io::Result<Duration> {
    if interrupt.received() { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() { return Err(io::Error::from(io::ErrorKind::TimedOut)); }
    Ok(remaining)
}

#[derive(Clone, Copy)]
pub(super) enum StatusReply {
    MatchingRequest,
    First,
}

pub(super) fn read_reply(mut reader: impl BufRead, deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<Option<Value>> {
    let maximum = host_policy()["maximumFrameBytes"].as_u64().unwrap() as usize;
    let mut line = Vec::new();
    loop {
        remaining(deadline, interrupt)?;
        let bytes = match reader.fill_buf() {
            Ok([]) => return Ok(None),
            Ok(bytes) => bytes,
            Err(error) if matches!(error.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => continue,
            Err(_) => return Ok(None),
        };
        let newline = bytes.iter().position(|byte| *byte == b'\n');
        let count = newline.unwrap_or(bytes.len());
        if line.len() + count > maximum { return Ok(None); }
        line.extend_from_slice(&bytes[..count]);
        reader.consume(count + usize::from(newline.is_some()));
        if newline.is_none() || line.is_empty() { continue; }
        let Ok(frame) = serde_json::from_slice::<Value>(&line) else { return Ok(None); };
        if matches!(selection, StatusReply::First) && !frame.is_object() { return Ok(None); }
        if frame["t"] == "service-status" && (matches!(selection, StatusReply::First) || frame["id"] == 1) {
            remaining(deadline, interrupt)?;
            return Ok(Some(frame));
        }
        line.clear();
    }
}

fn text(language: &str, key: &str, fields: &[(&str, Value)]) -> String {
    let template = SCHEMA["definitions"]["Policy"]["const"]["messages"][language][key].as_str().unwrap_or(key);
    let mut output = String::new();
    let mut tail = template;
    while let Some((before, after)) = tail.split_once('{') {
        let Some((field, next)) = after.split_once('}') else { break; };
        output.push_str(before);
        match fields.iter().find(|(name, _)| *name == field).map(|(_, value)| value) {
            Some(Value::String(value)) => output.push_str(value),
            Some(Value::Number(value)) => output.push_str(value.to_string().trim_end_matches(".0")),
            Some(value) if !value.is_null() => output.push_str(&value.to_string()),
            _ => output.push('?'),
        }
        tail = next;
    }
    output.push_str(tail);
    output
}

fn title(value: &Value) -> String { value.as_str().unwrap_or_default().chars().take(12).collect() }
fn array_size(value: &Value) -> usize { value.as_array().map_or(0, Vec::len) }
fn nearest_seconds(value: &Value) -> Value { json!((value.as_f64().unwrap_or_default() / 1000.0).round() as u64) }

fn timestamp(value: &Value) -> String {
    let time = value.as_i64().unwrap_or_default();
    let date = semio_framework_repo_metrics::format_rfc3339_utc(time.div_euclid(1000));
    format!("{}.{:03}Z", date.trim_end_matches('Z'), time.rem_euclid(1000))
}

fn format_status(row: &Value, language: &str, others: &[Value]) -> Vec<String> {
    let say = |key: &str, fields: &[(&str, Value)]| text(language, key, fields);
    let mut lines = vec![say("host-started", &[("pid", row["pid"].clone()), ("workspaces", json!(array_size(&row["workspaces"]))), ("megabytes", row["rssMb"].clone())])];
    lines.extend(format_others(others, language));
    let identity = &row["identity"];
    if identity.is_object() {
        let state = identity["state"].as_str().filter(|value| !value.is_empty()).unwrap_or("(checkout)");
        lines.push(say("host-identity", &[("code", json!(title(&identity["implementation"]))), ("root", identity["root"].clone()), ("state", json!(state)),
            ("started", json!(timestamp(&row["startedAt"]))), ("inFlight", row["inFlight"].clone()), ("queued", row["queue"].clone()),
            ("endpoint", identity["endpoint"].clone()), ("log", identity["log"].clone())]));
    }
    let owner = &row["owner"];
    if let Some(route @ ("direct" | "launchd" | "foreground")) = owner["route"].as_str() {
        lines.push(say(&format!("host-owner-{route}"), &[("pid", owner["pid"].clone()), ("seconds", owner["idleSeconds"].clone())]));
    }
    let memory = &row["memory"];
    if memory.is_object() {
        lines.push(say("host-memory", &[("rss", memory["rssMb"].clone()), ("hwm", memory["hwmMb"].clone()), ("heap", memory["heapMb"].clone()),
            ("objects", memory["objectCount"].clone()), ("caches", json!(array_size(&memory["caches"])))]));
    }
    let plans = &row["plans"];
    if plans.is_object() {
        lines.push(say("host-plans", &[("total", plans["total"].clone()), ("hits", plans["hits"].clone()), ("computed", plans["computed"].clone()),
            ("seconds", nearest_seconds(&plans["lastMilliseconds"])), ("budget", plans["budgetRefusals"].clone()),
            ("reinferred", plans["load"]["ownersReinferred"].clone()), ("cutoff", plans["load"]["ownersCutOff"].clone()),
            ("files", plans["captureFiles"].clone()), ("probes", plans["captureProbes"].clone())]));
    }
    let reload = &row["reload"];
    if let Some(state @ ("pending" | "draining" | "blocked" | "failed")) = reload["state"].as_str() {
        let limit = if state == "draining" { "drainStallMilliseconds" } else { "maximumDeferralMilliseconds" };
        lines.push(say(&format!("host-reload-{state}"), &[("next", json!(title(&reload["next"]))), ("seconds", nearest_seconds(&host_policy()["reload"][limit])),
            ("reason", json!(reload["reason"].as_str().unwrap_or_default()))]));
    }
    lines
}

fn format_others(others: &[Value], language: &str) -> Vec<String> {
    others.iter().map(|row| {
        let key = if row["stopping"] == true { "host-other-stopping" }
            else if row["busy"].as_f64().is_some_and(|busy| busy > 0.0) { "host-other-busy" }
            else { "host-other-idle" };
        let state = text(language, key, &[("busy", row["busy"].clone())]);
        text(language, "host-other", &[("pid", row["pid"].clone()), ("code", json!(title(&row["implementation"]))), ("state", json!(state))])
    }).collect()
}

fn unavailable(implementation: &str, others: &[Value]) -> Value {
    let services: Vec<_> = others.iter().map(|row| json!({
        "pid": row["pid"], "implementation": row["implementation"].as_str().unwrap_or_default(),
        "busy": row["busy"].as_u64().unwrap_or_default(), "stopping": row["stopping"] == true
    })).collect();
    json!({"t":"host-unavailable","implementation":implementation,"otherServices":services})
}

fn listed(directory: &Path, root: &str, except: Option<u64>) -> Vec<Value> {
    let Ok(directory) = fs::read_dir(directory) else { return Vec::new(); };
    let tolerance = PROCESS["definitions"]["Policy"]["const"]["toleranceMilliseconds"].as_u64().unwrap();
    let mut rows = Vec::new();
    for entry in directory.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|name| name.strip_prefix("host-")?.strip_suffix(".json")) else { continue; };
        if !identity::digest(id, 12) || !entry.file_type().is_ok_and(|kind| kind.is_file()) { continue; }
        let mut bytes = Vec::new();
        const LIMIT: u64 = 65_536;
        if File::open(entry.path()).and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes)).is_err() || bytes.len() as u64 > LIMIT { continue; }
        let Ok(row) = serde_json::from_slice::<Value>(&bytes) else { continue; };
        let Some(pid) = row["pid"].as_u64().filter(|pid| *pid > 1 && except != Some(*pid)) else { continue; };
        if row["identity"]["root"] != root || !session_store::alive(pid) { continue; }
        if let Some(start) = row["startMs"].as_u64().filter(|start| *start > 0) {
            if session_store::usage::process_start(pid).is_some_and(|actual| actual.abs_diff(start) > tolerance) { continue; }
        }
        rows.push(row);
    }
    rows.sort_by(|left, right| right["startedAt"].as_u64().cmp(&left["startedAt"].as_u64()));
    rows
}

fn arguments(args: &[String]) -> Option<bool> {
    let mut position = 0;
    let mut json = false;
    let mut args = args.iter().map(String::as_str);
    while let Some(word) = args.next() {
        if word == "--language" { if !matches!(args.next(), Some("en" | "de")) { return None; } }
        else if matches!(word, "--language=en" | "--language=de") {}
        else if position == 3 && matches!(word, "--output=json" | "--json") { json = true; }
        else if ["service", "host", "status"].get(position) == Some(&word) { position += 1; }
        else { return None; }
    }
    (position == 3).then_some(json)
}

fn status_wire(implementation: &str) -> String {
    let hello = json!({"t":"hello","v":1,"client":{"name":"repo","pid":std::process::id(),"lane":"status"},"languages":["en"],"implementation":implementation});
    format!("{hello}\n{{\"t\":\"host-status\",\"id\":1}}\n")
}

/// 🩺️ Handles the established status command once its checkout and implementation are proven.
pub fn try_run(args: &[String]) -> Option<i32> {
    let output_json = arguments(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = session_store::physical(version::paired_root(&start).ok()??);
    let checkout = identity::checkout(&start)?;
    let implementation = identity::implementation(&root, &env)?;
    let runtime = identity::runtime(&implementation, &checkout, &env)?;
    let registry = version::registry(&root).ok()?;
    let protocol = version::language_protocol(&root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let timeout = Duration::from_millis(host_policy()["statusReplyMilliseconds"].as_u64()?);
    let interrupt = Interrupt::listen().ok()?;
    let ask = status_wire(&implementation);
    let status = transport::host_status(&runtime.endpoint, ask.as_bytes(), Instant::now() + timeout, &interrupt, StatusReply::MatchingRequest);
    let (code, stderr, lines) = match status {
        Err(error) if error.kind() == io::ErrorKind::Interrupted => (130, false, Vec::new()),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => (1, true, vec![text(language, "host-status-timeout", &[])]),
        Err(error) if !matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) => return None,
        result => {
            let reply = result.ok().flatten().filter(|row| row["implementation"] == implementation && row["pid"].as_u64().is_some() && row["workspaces"].is_array());
            if output_json {
                if let Some(row) = &reply { return record(&root, args, &env, 0, false, vec![serde_json::to_string_pretty(row).ok()?]); }
            }
            let others = listed(&runtime.directory, root.to_str()?, reply.as_ref().and_then(|row| row["pid"].as_u64()));
            if output_json {
                return record(&root, args, &env, i32::from(others.is_empty()), false,
                    vec![serde_json::to_string_pretty(&unavailable(&implementation, &others)).ok()?]);
            }
            match reply {
                Some(row) => (0, false, format_status(&row, language, &others)),
                None if !others.is_empty() => (0, false, format_others(&others, language)),
                None => (1, false, vec![text(language, "host-down", &[])]),
            }
        }
    };
    record(&root, args, &env, code, stderr, lines)
}

fn record(root: &Path, args: &[String], env: Environment<'_>, code: i32, stderr: bool, lines: Vec<String>) -> Option<i32> {
    let mut record = Run::start(root, args, env);
    let mut output: Box<dyn Write> = if stderr { Box::new(io::stderr().lock()) } else { Box::new(io::stdout().lock()) };
    let mut exit = code;
    for line in lines {
        let bytes = format!("{line}\n");
        if let Some(record) = &mut record { record.copy(bytes.as_bytes()); }
        if output.write_all(bytes.as_bytes()).is_err() { exit = 1; break; }
    }
    if let Some(record) = record { record.finish(exit); }
    Some(exit)
}

#[cfg(test)]
#[path = "../../🧪️tests/🩺️status-native/🦀️.rs"]
mod tests;
