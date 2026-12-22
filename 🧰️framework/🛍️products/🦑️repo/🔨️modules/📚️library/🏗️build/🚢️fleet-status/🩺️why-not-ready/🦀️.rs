//! 🩺 Reads the first blocker of a fleet worker with the authored bilingual policy.

use super::readers::native::format_template;
use semio_framework_repo_js_regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, UNIX_EPOCH};

static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("fleet blocker policy"));
static READINESS_SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json"))
        .expect("fleet readiness policy")
});
static ROLES_SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🧬️schema/🔣️.json"))
        .expect("build agent role-state schema")
});
static DISK_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(text(&SCHEMA["policy"]["diskPattern"]), "iu").expect("fleet blocker disk pattern")
});
pub(super) const LANGUAGES: [&str; 2] = ["en", "de"];
const MAXIMUM_RECORD_BYTES: u64 = 1024 * 1024;
static OFFLOAD_SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(
    include_str!("../../🌐️remote-execution/🚀️offload/🧬️schema/🔣️.json")
).expect("fleet offload policy"));

pub(super) fn scheduler_timeout() -> Duration {
    Duration::from_millis(OFFLOAD_SCHEMA["policy"]["limits"]["fleetStatusMilliseconds"].as_u64().expect("bounded scheduler observation"))
}

#[derive(Serialize)]
pub(super) struct Blocker {
    origin: String,
    pub(super) kind: &'static str,
    en: String,
    de: String,
    observation: Observation,
    binary: Binary,
    #[serde(rename = "lastCause", skip_serializing_if = "Option::is_none")]
    last_cause: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    serving: Option<Value>,
}

#[derive(Serialize)]
struct Binary { state: &'static str, generation: Option<String>, expected: Option<String> }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Observation {
    at_ms: u64,
    record_updated_ms: Option<u64>,
    heartbeat_updated_ms: Option<u64>,
    freshness: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    scheduler: Option<SchedulerObservation>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SchedulerObservation { at_ms: u64, state: &'static str }

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}

fn clipped(value: &str) -> &str {
    let maximum = SCHEMA["policy"]["maximumDetailCharacters"].as_u64().unwrap_or(160) as usize;
    let mut width = 0;
    for (offset, character) in value.char_indices() {
        width += character.len_utf16();
        if width > maximum {
            return &value[..offset];
        }
    }
    value
}

fn generation_of(value: &Value) -> Option<String> {
    value.as_str().filter(|text| text.len() == 64 && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))).map(str::to_owned)
}

fn binary(evidence: &Value) -> Binary {
    let generation = generation_of(&evidence["ready"]["generation"]);
    let expected = generation_of(&evidence["expectedGeneration"]);
    let state = match (&generation, &expected) {
        (_, None) => "unknown",
        (None, _) => "unreported",
        (Some(own), Some(server)) if own == server => "current",
        _ => "behind",
    };
    Binary { state, generation, expected }
}

fn has_choice(key: &str, value: &Value) -> bool {
    SCHEMA["policy"][key].as_array().is_some_and(|choices| choices.contains(value))
}

fn timestamp(value: &Value) -> Option<u64> {
    value.as_f64()
        .filter(|value| value.fract() == 0.0 && (1.0..=9_007_199_254_740_991.0).contains(value))
        .map(|value| value as u64)
}

fn safe_integer(value: &Value) -> Option<i64> {
    value.as_f64()
        .filter(|value| value.fract() == 0.0 && (-9_007_199_254_740_991.0..=9_007_199_254_740_991.0).contains(value))
        .map(|value| value as i64)
}

/// 🔬️ The cause of the newest timed run of each stage of a `ready-timings.json` document, the twin of `fleetLastCausesV1`: a run whose cause has `kind`, `summary`, `en` and `de` texts keeps it, any other newest run clears its stage.
fn last_causes(timings: &Value) -> Value {
    let mut newest: Vec<(&str, &Value)> = Vec::new();
    for run in timings["runs"].as_array().into_iter().flatten() {
        let Some(stage) = run["stage"].as_str() else { continue };
        match newest.iter_mut().find(|(name, _)| *name == stage) {
            Some(slot) => slot.1 = run,
            None => newest.push((stage, run)),
        }
    }
    let text = |value: &Value| value.as_str().map_or(Value::Null, |text| json!(text));
    Value::Object(newest.into_iter().filter_map(|(stage, run)| {
        let cause = &run["cause"];
        ["kind", "summary", "en", "de"].iter().all(|key| cause[*key].is_string()).then(|| (stage.to_owned(), json!({
            "endedMs": timestamp(&run["endedMs"]),
            "cause": {
                "kind": cause["kind"], "firstError": text(&cause["firstError"]), "exitCode": safe_integer(&cause["exitCode"]),
                "signal": text(&cause["signal"]), "stoppedBy": text(&cause["stoppedBy"]), "summary": cause["summary"], "en": cause["en"], "de": cause["de"],
            },
        })))
    }).collect())
}

/// 🎭️ The readiness role of a role-state record of the build agent, the twin of `fleetReadyRoleV1`: null unless the record is version 1 and decided the role with a time, and an `off` role names a known switch.
fn ready_role(record: &Value) -> Value {
    let role = &record["roles"]["ready"];
    let Some(at) = timestamp(&role["atMs"]).filter(|_| record["version"] == 1) else { return Value::Null };
    let known = ROLES_SCHEMA["definitions"]["Switch"]["enum"].as_array().is_some_and(|switches| role["switch"].is_string() && switches.contains(&role["switch"]));
    match role["state"].as_str() {
        Some("off") if known => json!({"state": "off", "switch": role["switch"], "atMs": at}),
        Some(state @ ("started" | "failed")) => json!({"state": state, "switch": null, "atMs": at}),
        _ => Value::Null,
    }
}

/// 🔌️ The switch that keeps the readiness role off, unless a readiness record was written after that decision.
fn roles_off(evidence: &Value) -> Option<&str> {
    let role = &evidence["readyRole"];
    let at = timestamp(&role["atMs"])?;
    (role["state"] == "off" && timestamp(&evidence["ready"]["updatedMs"]).is_none_or(|updated| updated < at)).then(|| role["switch"].as_str()).flatten()
}

fn offline_window() -> u64 {
    READINESS_SCHEMA["definitions"]["Policy"]["const"]["offlineMilliseconds"].as_u64().expect("readiness offline window")
}

fn observation(evidence: &Value, now: u64) -> Observation {
    let ready = &evidence["ready"];
    let record_updated_ms = timestamp(&ready["updatedMs"]);
    let heartbeat_updated_ms = timestamp(&evidence["heartbeatUpdatedMs"]);
    let maximum_age = offline_window();
    let freshness = match record_updated_ms {
        _ if ready.is_null() => "absent",
        None => "unknown",
        Some(updated) if updated > now => "future",
        Some(updated) if now - updated >= maximum_age => "stale",
        Some(_) => "fresh",
    };
    Observation { at_ms: now, record_updated_ms, heartbeat_updated_ms, freshness, scheduler: None }
}

fn decide(evidence: &Value, observation: &Observation) -> (&'static str, String) {
    let retired = &evidence["retired"];
    let ready = &evidence["ready"];
    let memory = &evidence["memory"];
    let fault = ready["fault"].as_str().or_else(|| ready["lastFault"].as_str()).unwrap_or_default();
    if retired["retired"] == true {
        ("retired", String::new())
    } else if retired["probationUntilMs"].as_u64().is_some_and(|until| until > observation.at_ms) {
        ("probation", String::new())
    } else if evidence["credential"] != true {
        ("credential", "@detail-registration".into())
    } else if let Some(switch) = roles_off(evidence) {
        ("roles-off", switch.to_owned())
    } else if ready.is_null() {
        ("no-record", String::new())
    } else if observation.freshness != "fresh" {
        let cause = if observation.freshness != "stale" { observation.freshness } else if evidence["syncHeld"] == true { "sync-held" } else if observation.heartbeat_updated_ms.is_some_and(|beat| observation.at_ms.saturating_sub(beat) < offline_window()) { "loop-stopped" } else { "machine-silent" };
        ("unverified-record", format!("@detail-record-{cause}"))
    } else if ready["consentBlocked"] == true {
        ("credential", "@detail-consent".into())
    } else if !text(&ready["refusal"]).is_empty() && !(has_choice("retryRefusalCodes", &ready["refusal"]) && !fault.is_empty()) {
        ("refusal", clipped(text(&ready["refusal"])).into())
    } else if ready["fallback"].is_object() {
        ("sealed-fallback", clipped(text(&ready["fallback"]["reason"])).into())
    } else if ready["ready"] == true {
        if evidence["serving"]["serves"] == false { ("not-serving", "@detail-serving".into()) }
        else if !ready["degraded"].is_null() { ("degraded", clipped(text(&ready["degraded"]["fault"])).into()) }
        else if ready["validatedSetup"] == false { ("unverified-record", "@detail-record-invalid".into()) }
        else if binary(evidence).state == "behind" { ("binary-behind", String::new()) }
        else { ("ready", if evidence["serving"]["reason"] == "previous" { "@detail-serving".into() } else { String::new() }) }
    } else if DISK_PATTERN.is_match(fault) {
        ("disk", clipped(fault).into())
    } else if (memory["hold"] == true && has_choice("memoryLevels", &memory["level"]))
        || has_choice("memoryCodes", &ready["lastCode"])
        || has_choice("memoryCodes", &ready["reasonCode"])
    {
        let detail = if !fault.is_empty() || memory.is_null() {
            clipped(fault).into()
        } else {
            format!("{}, {} MB free", text(&memory["level"]), display_number(&memory["availableMegabytes"]))
        };
        ("memory", detail)
    } else {
        ("stage", clipped(fault).into())
    }
}

fn display_number(value: &Value) -> String {
    if let Some(number) = value.as_i64() {
        number.to_string()
    } else {
        value.as_f64().unwrap_or(0.0).to_string()
    }
}

fn blocker(origin: &str, now: u64, evidence: &Value) -> Blocker {
    let observation = observation(evidence, now);
    let (kind, detail) = decide(evidence, &observation);
    let ready = &evidence["ready"];
    let degraded = &ready["degraded"];
    let plain = format!("{kind}-plain");
    let key = if (kind == "stage" || kind == "degraded") && detail.is_empty() { plain.as_str() } else if kind == "ready" && !detail.is_empty() { "ready-previous" } else if kind == "stage" && text(&ready["fault"]).is_empty() { "stage-previous" } else { kind };
    let withheld = degraded["withheld"].as_array().map(|list| list.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    let stage = clipped(if kind == "degraded" { text(&degraded["stage"]) } else { text(&ready["stage"]) });
    let minutes = evidence["retired"]["probationUntilMs"].as_u64().unwrap_or(0).saturating_sub(now).div_ceil(60_000).to_string();
    let index = ready["stageIndex"].as_i64().unwrap_or(0).to_string();
    let count = if ready["stageCount"].is_null() { String::new() } else { display_number(&ready["stageCount"]) };
    let binary = binary(evidence);
    let short = |value: &Option<String>| value.as_deref().map(|text| text[..12].to_owned()).unwrap_or_default();
    let (generation, expected) = (short(&binary.generation), short(&binary.expected));
    let since = |from: Option<u64>| from.map(|from| (now.saturating_sub(from) / 60_000).to_string()).unwrap_or_default();
    let (age, beat) = (since(observation.record_updated_ms), since(observation.heartbeat_updated_ms));
    let cause_policy = &SCHEMA["policy"]["cause"];
    let cause_stage = cause_policy["kinds"].as_array().is_some_and(|kinds| kinds.iter().any(|item| item == kind))
        .then(|| if kind == "degraded" { degraded["stage"].as_str() } else { ready["stage"].as_str() }).flatten();
    let last = cause_stage.and_then(|name| Some((name, evidence["lastCauses"].get(name).filter(|row| row.is_object())?)));
    let maximum_cause = cause_policy["maximumCharacters"].as_u64().expect("cause bound") as usize;
    let silent = since(observation.record_updated_ms.max(observation.heartbeat_updated_ms));
    let [en, de] = LANGUAGES.map(|language| {
        let messages = &SCHEMA["messages"][language];
        let detail = detail.strip_prefix('@').map(|key| format_template(text(&messages[key]), &[("age", age.as_str()), ("beat", beat.as_str()), ("silent", silent.as_str()), ("serving", text(&evidence["serving"][language]))])).unwrap_or_else(|| detail.clone());
        let sentence = format_template(text(&messages[key]), &[
            ("origin", origin),
            ("detail", detail.as_str()),
            ("minutes", &minutes),
            ("stage", stage),
            ("withheld", clipped(&withheld)),
            ("index", &index),
            ("count", &count),
            ("generation", &generation),
            ("expected", &expected),
        ]);
        let Some((name, row)) = last else { return sentence };
        let cause: String = text(&row["cause"][language]).chars().take(maximum_cause).collect();
        format_template(text(&messages["last-cause"]), &[("text", sentence.strip_suffix('.').unwrap_or(&sentence)), ("stage", name), ("cause", &cause)])
    });
    let serving = evidence["serving"].is_object().then(|| evidence["serving"].clone());
    let last_cause = last.map(|(name, row)| json!({"stage": name, "endedMs": row["endedMs"], "cause": row["cause"]}));
    Blocker { origin: origin.into(), kind, en, de, observation, binary, last_cause, serving }
}

pub(super) fn observe_scheduler(workers: &mut [Blocker], read: impl FnOnce() -> Result<Value, &'static str>, now: impl FnOnce() -> u64) {
    if !workers.iter().any(|worker| worker.kind == "ready") { return; }
    let roster = read();
    let at_ms = now();
    for worker in workers.iter_mut().filter(|worker| worker.kind == "ready") {
        let state = roster.as_ref().map_err(|error| *error)
            .and_then(|rows| semio_framework_repo_dashboard_fleet::remote_placement::scheduler_registration(&worker.origin, rows))
            .err().unwrap_or("registered");
        worker.kind = match state {
            "registered" => "ready",
            "missing" => "scheduler-missing",
            "ambiguous" => "scheduler-ambiguous",
            "invalid" => "scheduler-invalid",
            "invalid-platform" => "scheduler-invalid-platform",
            _ => "scheduler-unavailable",
        };
        let previous = state == "registered" && worker.serving.as_ref().is_some_and(|serving| serving["reason"] == "previous");
        let key = if previous { "scheduler-registered-previous".to_owned() } else { format!("scheduler-{state}") };
        let [en, de] = LANGUAGES.map(|language| format_template(text(&SCHEMA["messages"][language][key.as_str()]), &[
            ("origin", &worker.origin), ("detail", worker.serving.as_ref().map_or("", |serving| text(&serving[language]))),
        ]));
        worker.en = en;
        worker.de = de;
        worker.observation.scheduler = Some(SchedulerObservation { at_ms, state });
    }
}

fn exit_code(workers: &[Blocker]) -> i32 {
    if workers.iter().any(|worker| matches!(worker.kind, "scheduler-invalid" | "scheduler-unavailable")) { 2 }
    else { i32::from(workers.iter().any(|worker| worker.kind != "ready")) }
}

pub(super) fn record(path: &Path) -> Value {
    bounded_record(path, MAXIMUM_RECORD_BYTES)
}

fn bounded_record(path: &Path, maximum: u64) -> Value {
    if !fs::metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() <= maximum) {
        return Value::Null;
    }
    let Ok(file) = File::open(path) else { return Value::Null };
    let mut bytes = Vec::new();
    if file.take(maximum + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > maximum {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

fn evidence(directory: &Path) -> Value {
    let retired = record(&directory.join("retired.json"));
    let definitions = &READINESS_SCHEMA["definitions"];
    let policy = &definitions["Policy"]["const"];
    let status_name = policy["statusName"].as_str().expect("readiness record name");
    let maximum_status = definitions["WorkerReadPolicy"]["const"]["maximumStatusBytes"].as_u64().expect("readiness record budget");
    let ready = bounded_record(&directory.join(status_name), maximum_status);
    let memory = record(&directory.join("memory.json"));
    let roles = &ROLES_SCHEMA["definitions"]["Policy"]["const"];
    let ready_role = ready_role(&bounded_record(&directory.join(roles["storeName"].as_str().expect("role-state record name")), roles["maximumBytes"].as_u64().expect("role-state record budget")));
    let timings = bounded_record(&directory.join(policy["timingsName"].as_str().expect("timings name")), definitions["WorkerReadPolicy"]["const"]["maximumTimingsBytes"].as_u64().expect("timings budget"));
    let heartbeat: Option<u64> = policy["heartbeatNames"].as_array().expect("replica heartbeat names")
        .iter().filter_map(Value::as_str)
        .filter_map(|file| {
            let modified = fs::metadata(directory.join(file)).ok()?.modified().ok()?;
            modified.duration_since(UNIX_EPOCH).ok()?.as_millis().try_into().ok()
        }).max();
    let retirement = (!retired.is_null()).then(|| json!({
        "retired": retired["retired"], "probationUntilMs": retired["probation"]["untilMs"],
    }));
    let readiness = ready.is_object().then(|| json!({
        "updatedMs": ready["updatedMs"], "ready": ready["ready"], "stage": ready["stage"], "stageIndex": ready["stageIndex"].as_i64().unwrap_or(0),
        "stageCount": ready["stageCount"].as_i64().unwrap_or(0), "refusal": ready["refusal"]["code"],
        "reasonCode": ready["reason"]["code"], "fault": ready["fault"],
        "lastFault": ready["lastFailure"]["fault"], "lastCode": ready["lastFailure"]["code"],
        "consentBlocked": !ready["consentBlocked"].is_null() && ready["consentBlocked"] != false,
        "generation": ready["generation"],
        "fallback": ready["fallback"]["reason"].as_str().map(|reason| json!({"reason": reason, "digest": ready["fallback"]["digest"]})),
        "degraded": ready["degraded"]["stage"].as_str().map(|stage| json!({
            "stage": stage, "withheld": ready["degraded"]["capabilitiesWithheld"], "fault": ready["degraded"]["fault"],
        })),
    }));
    let memory = (!memory.is_null()).then(|| json!({
        "hold": memory["hold"], "level": memory["level"], "availableMegabytes": memory["host"]["availableMegabytes"],
    }));
    json!({
        "retired": retirement, "ready": readiness, "readyRole": ready_role, "memory": memory, "heartbeatUpdatedMs": heartbeat, "lastCauses": last_causes(&timings),
        "credential": record(&directory.join("fleet-auth.json")).is_object(),
    })
}

fn server_generation(directory: &Path) -> Option<String> {
    let definitions = &READINESS_SCHEMA["definitions"];
    let policy = &definitions["Policy"]["const"];
    let suffix = policy["serverSuffix"].as_str().expect("server suffix");
    let status_name = policy["statusName"].as_str().expect("readiness record name");
    let maximum = definitions["WorkerReadPolicy"]["const"]["maximumStatusBytes"].as_u64().expect("readiness record budget");
    let mut names: Vec<String> = fs::read_dir(directory).ok()?.filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| name.ends_with(suffix)).collect();
    names.sort_unstable();
    names.iter().filter_map(|name| {
        let record = bounded_record(&directory.join(name).join(status_name), maximum);
        Some((timestamp(&record["updatedMs"]).unwrap_or(0), generation_of(&record["generation"])?))
    }).fold(None, |best: Option<(u64, String)>, item| match best { Some(held) if held.0 >= item.0 => Some(held), _ => Some(item) })
        .map(|(_, generation)| generation)
}

fn select_origin<'a>(name: &str, known: &'a [String]) -> Option<&'a str> {
    if let Some(exact) = known.iter().find(|candidate| candidate.as_str() == name) {
        return Some(exact.as_str());
    }
    let ending = format!("-{}", name.to_lowercase());
    let mut matches = known.iter().filter(|candidate| candidate.to_lowercase().ends_with(&ending));
    let found = matches.next()?;
    matches.next().is_none().then_some(found.as_str())
}

fn valid_worker(name: &str) -> bool {
    let suffix = READINESS_SCHEMA["definitions"]["Policy"]["const"]["serverSuffix"].as_str().expect("server suffix");
    name.len() <= 64 && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        && !name.ends_with(suffix)
}

pub(super) fn read(store: &Path, requested: Option<&str>, now: impl Fn() -> u64) -> Result<Vec<Blocker>, &'static str> {
    let directory = store.join("v1").join("origins");
    let expected = server_generation(&directory);
    let row = |origin: &str| {
        let now = now();
        let mut evidence = evidence(&directory.join(origin));
        evidence["expectedGeneration"] = json!(expected);
        evidence["serving"] = json!(semio_framework_repo_dashboard_fleet::readiness::serving(&directory.join(origin), origin, now));
        let current = blocker(origin, now, &evidence);
        if current.kind != "ready" || semio_framework_repo_dashboard_fleet::workers::confirms_named_setup(
            &directory, origin, now, current.observation.record_updated_ms
        ) { return current; }
        evidence["ready"]["validatedSetup"] = json!(false);
        blocker(origin, now, &evidence)
    };
    if let Some(name) = requested.filter(|name| valid_worker(name)) {
        if fs::symlink_metadata(directory.join(name)).is_ok_and(|entry| entry.is_dir()) {
            return Ok(vec![row(name)]);
        }
    }
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("store-unavailable"),
    };
    let limits = &READINESS_SCHEMA["definitions"]["WorkerReadPolicy"]["const"];
    let maximum_entries = limits["maximumEntries"].as_u64().expect("directory entry budget");
    let maximum_origins = limits["maximumOrigins"].as_u64().expect("worker origin budget");
    let mut names = Vec::new();
    for (index, entry) in entries.enumerate() {
        if index as u64 >= maximum_entries { return Err("observation-limit"); }
        let entry = entry.map_err(|_| "store-unavailable")?;
        if !entry.file_type().map_err(|_| "store-unavailable")?.is_dir() { continue; }
        let Some(name) = entry.file_name().into_string().ok().filter(|name| valid_worker(name)) else { continue };
        if names.len() as u64 >= maximum_origins { return Err("observation-limit"); }
        names.push(name);
    }
    names.sort_unstable();
    Ok(match requested {
        Some(name) => select_origin(name, &names).map(row).into_iter().collect(),
        None => names.iter().map(|name| row(name)).collect(),
    })
}

fn report(workers: &[Blocker], error: Option<&'static str>) -> Value {
    let mut report = json!({"version": 1, "workers": workers});
    if let Some(error) = error {
        report["error"] = json!(error);
    }
    report
}

pub(super) fn emit(workers: &[Blocker], failure: Option<&'static str>, requested: Option<&str>, language: Option<&str>, json: bool) -> i32 {
    let error = failure.or_else(|| workers.is_empty().then_some(if requested.is_some() { "unknown-worker" } else { "no-workers" }));
    let mut output = io::stdout().lock();
    if json {
        let _ = writeln!(output, "{}", report(workers, error));
    } else if let Some(error) = error {
        for selected in LANGUAGES.into_iter().filter(|known| language.is_none_or(|value| value == *known)) {
            let line = format_template(text(&SCHEMA["errors"][error][selected]), &[("worker", requested.unwrap_or_default())]);
            let _ = writeln!(output, "{line}");
        }
    } else {
        for worker in workers {
            if language.is_none_or(|selected| selected == "en") {
                let _ = writeln!(output, "{}", worker.en);
            }
            if language.is_none_or(|selected| selected == "de") {
                let _ = writeln!(output, "{}", worker.de);
            }
        }
    }
    if error.is_some() {
        2
    } else {
        exit_code(workers)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
