//! 🩺 Reads the first blocker of a fleet worker with the authored bilingual policy.

use super::readers::native::format_template;
use semio_framework_repo_js_regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("fleet blocker policy"));
static DISK_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(text(&SCHEMA["policy"]["diskPattern"]), "iu").expect("fleet blocker disk pattern")
});
pub(super) const LANGUAGES: [&str; 2] = ["en", "de"];
const MAXIMUM_RECORD_BYTES: u64 = 1024 * 1024;

#[derive(Serialize)]
pub(super) struct Blocker {
    origin: String,
    pub(super) kind: &'static str,
    en: String,
    de: String,
}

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

fn has_choice(key: &str, value: &Value) -> bool {
    SCHEMA["policy"][key].as_array().is_some_and(|choices| choices.contains(value))
}

fn decide(evidence: &Value, now: u64) -> (&'static str, String) {
    let retired = &evidence["retired"];
    let ready = &evidence["ready"];
    let memory = &evidence["memory"];
    let fault = ready["fault"].as_str().or_else(|| ready["lastFault"].as_str()).unwrap_or_default();
    if retired["retired"] == true {
        ("retired", String::new())
    } else if retired["probationUntilMs"].as_u64().is_some_and(|until| until > now) {
        ("probation", String::new())
    } else if evidence["credential"] != true {
        ("credential", "@detail-registration".into())
    } else if ready.is_null() {
        ("no-record", String::new())
    } else if ready["consentBlocked"] == true {
        ("credential", "@detail-consent".into())
    } else if !text(&ready["refusal"]).is_empty() {
        ("refusal", text(&ready["refusal"]).into())
    } else if ready["ready"] == true {
        ("ready", String::new())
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
    let (kind, detail) = decide(evidence, now);
    let ready = &evidence["ready"];
    let key = if kind == "stage" && detail.is_empty() { "stage-plain" } else { kind };
    let minutes = evidence["retired"]["probationUntilMs"].as_u64().unwrap_or(0).saturating_sub(now).div_ceil(60_000).to_string();
    let index = ready["stageIndex"].as_i64().unwrap_or(0).to_string();
    let count = if ready["stageCount"].is_null() { String::new() } else { display_number(&ready["stageCount"]) };
    let [en, de] = LANGUAGES.map(|language| {
        let messages = &SCHEMA["messages"][language];
        let detail = detail.strip_prefix('@').map(|key| text(&messages[key])).unwrap_or(&detail);
        format_template(text(&messages[key]), &[
            ("origin", origin),
            ("detail", detail),
            ("minutes", &minutes),
            ("stage", text(&ready["stage"])),
            ("index", &index),
            ("count", &count),
        ])
    });
    Blocker { origin: origin.into(), kind, en, de }
}

pub(super) fn record(path: &Path) -> Value {
    let Ok(file) = File::open(path) else { return Value::Null };
    let mut bytes = Vec::new();
    if file.take(MAXIMUM_RECORD_BYTES + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > MAXIMUM_RECORD_BYTES {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

fn evidence(directory: &Path) -> Value {
    let retired = record(&directory.join("retired.json"));
    let ready = record(&directory.join("ready.json"));
    let memory = record(&directory.join("memory.json"));
    let retirement = (!retired.is_null()).then(|| json!({
        "retired": retired["retired"], "probationUntilMs": retired["probation"]["untilMs"],
    }));
    let readiness = (!ready.is_null()).then(|| json!({
        "ready": ready["ready"], "stage": ready["stage"], "stageIndex": ready["stageIndex"].as_i64().unwrap_or(0),
        "stageCount": ready["stageCount"].as_i64().unwrap_or(0), "refusal": ready["refusal"],
        "reasonCode": ready["reason"]["code"], "fault": ready["fault"],
        "lastFault": ready["lastFailure"]["fault"], "lastCode": ready["lastFailure"]["code"],
        "consentBlocked": !ready["consentBlocked"].is_null() && ready["consentBlocked"] != false,
    }));
    let memory = (!memory.is_null()).then(|| json!({
        "hold": memory["hold"], "level": memory["level"], "availableMegabytes": memory["host"]["availableMegabytes"],
    }));
    json!({
        "retired": retirement, "ready": readiness, "memory": memory,
        "credential": !record(&directory.join("fleet-auth.json")).is_null(),
    })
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

pub(super) fn read(store: &Path, requested: Option<&str>, now: u64) -> Vec<Blocker> {
    let directory = store.join("v1").join("origins");
    let Ok(entries) = fs::read_dir(&directory) else { return Vec::new() };
    let mut names: Vec<_> = entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect();
    names.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let row = |origin: &str| blocker(origin, now, &evidence(&directory.join(origin)));
    match requested {
        Some(name) => select_origin(name, &names).map(row).into_iter().collect(),
        None => names.iter().map(|name| row(name)).collect(),
    }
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
            let line = match (error, selected, requested) {
                ("no-store", "en", _) => "No fleet store is configured on this machine.".into(),
                ("no-store", _, _) => "Auf dieser Maschine ist kein Flottenspeicher eingerichtet.".into(),
                ("store-unavailable", "en", _) => "The fleet store did not answer in time.".into(),
                ("store-unavailable", _, _) => "Der Flottenspeicher antwortete nicht rechtzeitig.".into(),
                (_, "en", Some(name)) => format!("No worker named {name} is known to the fleet store."),
                (_, "en", None) => "No worker is known to the fleet store.".into(),
                (_, _, Some(name)) => format!("Dem Flottenspeicher ist kein Worker namens {name} bekannt."),
                (_, _, None) => "Dem Flottenspeicher ist kein Worker bekannt.".into(),
            };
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
        i32::from(workers.iter().any(|worker| worker.kind != "ready"))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
