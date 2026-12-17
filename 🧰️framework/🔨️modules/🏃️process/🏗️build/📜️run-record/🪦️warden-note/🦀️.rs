//! 🪦️ The note of a run whose descendant the host memory warden cancelled: the cancel record names the run among the ancestors of the process, the alarm of the same id carries the trigger and the words of the policy.

use super::{policy, SCHEMA};
use semio_framework_agent_sessions::{number, rows, text, Environment};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// 📂️ The host capacity directory of the user: the declared override, else the cache of the platform.
pub(super) fn host_directory(env: Environment<'_>) -> PathBuf {
    let host = &policy()["hostCapacity"];
    env(text(&host["environment"])).filter(|value| !value.is_empty()).map_or_else(|| semio_framework_agent_sessions::cache(env).join(text(&host["directory"])), PathBuf::from)
}

fn below(base: &Path, parts: &Value) -> PathBuf { rows(parts).iter().fold(base.to_path_buf(), |path, part| path.join(text(part))) }

/// 🔎️ The newest cancel of a process below `pid` since `since`: the terminator for `run.json`, with the alarm's trigger and words when the alarm log still holds them; `None` when the warden cancelled nothing below this run.
/// @see ../../🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json
pub(super) fn terminator(host: &Path, pid: u32, since: u64) -> Option<(Value, Value)> {
    let settings = &policy()["hostCapacity"];
    let (cancel, id) = fs::read_dir(below(host, &settings["cancelled"])).ok()?.flatten().filter_map(|entry| {
        let row: Value = serde_json::from_slice(&fs::read(entry.path()).ok()?).ok()?;
        let below_run = rows(&row["ancestors"]).iter().any(|ancestor| ancestor.as_u64() == Some(u64::from(pid)));
        if !(below_run && number(&row["atMs"]) >= since) { return None; }
        let id = entry.path().file_stem()?.to_string_lossy().into_owned();
        Some((row, id))
    }).max_by_key(|(row, _)| number(&row["atMs"]))?;
    let alarm = fs::read_to_string(below(host, &settings["alarms"])).ok().and_then(|log| log.lines().rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok()).find(|row| text(&row["id"]) == id)).unwrap_or(Value::Null);
    let reason = if alarm["reason"].is_null() { &cancel["reason"] } else { &alarm["reason"] };
    let trigger = alarm["trigger"].as_str().unwrap_or("-");
    let terminator = json!({"by":"warden","alarm":id,"pid":cancel["pid"],"kind":cancel["kind"],"owner":cancel["owner"],"megabytes":cancel["megabytes"],"grantMegabytes":cancel["grantMegabytes"],"reason":reason,"trigger":trigger,"atMs":cancel["atMs"]});
    Some((terminator, alarm["text"].clone()))
}

fn detail(words: &Value, language: &str, trigger: &str) -> String {
    words[language].as_str().map_or_else(|| { semio_framework_runtime_language::report("unknown-key", "run.warden-trigger"); semio_framework_runtime_language::fallback("run.warden-trigger", &[("trigger", trigger)]) }, str::to_owned)
}

/// 🗣️ The note in English, then German: the process, its usage, its grant and the pressure policy that ended it.
pub(super) fn note(run: &str, terminator: &Value, words: &Value) -> String {
    let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"]["run.warden-cancelled"];
    let shown = |key: &str| terminator[key].as_str().map_or_else(|| terminator[key].to_string(), str::to_owned);
    ["en", "de"].map(|language| ["kind", "owner", "pid", "megabytes", "reason", "trigger", "alarm"].iter()
        .fold(text(&messages[language]).replace("{id}", run).replace("{grant}", &shown("grantMegabytes")).replace("{detail}", &detail(words, language, &shown("trigger"))), |line, key| line.replace(&format!("{{{key}}}"), &shown(key)))).join(" / ")
}
