//! 🔁️ The pure verdict of the loop rule of the fleet healer, byte-compatible with `🟨️.mjs`: one peer in, one state and one action out. The runtime (store, memory file, mesh calls, audit) exists only in `🟨️.mjs`.
//! @see ./🧬️schema/🔣️.json

use serde_json::{json, Value};
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

/// 🧬️ The loop schema.
pub static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("loop schema"));

/// 📐️ The loop policy (`Policy` of the schema).
pub fn policy() -> &'static Value { &ROOT["definitions"]["Policy"]["const"] }

fn family(state: &str) -> Option<&'static str> {
    match state { "loop-stopped" | "roles-off" | "restart-ineffective" => Some("ready"), "replica-exhausted" | "replica-stuck-starting" | "recovery-failed" => Some("replica"), "sync-paused" | "sync-ineffective" => Some("sync"), _ => None }
}

/// 🕳️ The silent state of a peer the mesh did not answer.
pub fn silent_state(unmeshed: bool, failure: &str) -> &'static str {
    let text = failure.to_lowercase();
    if unmeshed { "silent-unmeshed" }
    else if text.contains("connection refused") || text.contains("econnrefused") { "silent-gate-down" }
    else if ["timed out", "timedout", "time out", "no route", "unreachable", "host is down", "network is down", "could not resolve", "name or service", "no answer"].iter().any(|needle| text.contains(needle)) { "silent-host-off" }
    else { "silent-unknown" }
}

fn sort(input: &Value, policy: &Value) -> &'static str {
    if input["retired"].as_bool() == Some(true) { return "ok"; }
    if input["reachable"].as_bool() != Some(true) {
        if input["lastHeardMs"].as_i64().is_some_and(|heard| heard < policy["silentAfterMilliseconds"].as_i64().unwrap_or(0)) { return "ok"; }
        return silent_state(input["unmeshed"].as_bool() == Some(true), input["failure"].as_str().unwrap_or(""));
    }
    let boot = &input["status"]["boot"]["state"];
    let phase = boot["phase"].as_str().unwrap_or("");
    if phase == "exhausted" { return "replica-exhausted"; }
    if phase == "starting" && boot["ageMs"].as_i64().is_some_and(|age| age >= policy["stuckStartingMilliseconds"].as_i64().unwrap_or(0)) { return "replica-stuck-starting"; }
    let paused = &input["status"]["boot"]["facts"]["sync"];
    if phase == "running" && paused["enabled"].as_bool() == Some(false) {
        if paused["intent"].as_str() != Some("temporary") { return "sync-held"; }
        if paused["ageMs"].as_i64().is_some_and(|age| age >= policy["syncPausedMilliseconds"].as_i64().unwrap_or(0)) { return "sync-paused"; }
    }
    let expire = policy["recordExpireMilliseconds"].as_i64().unwrap_or(0);
    let replica_age = boot["startedAgeMs"].as_i64().unwrap_or(0);
    let record = input["readyAgeMs"].as_i64().unwrap_or(replica_age);
    let beat = input["beatAgeMs"].as_i64();
    if phase == "running" && !input["status"]["replicaPid"].is_null() && replica_age >= expire && record >= expire && beat.is_some_and(|age| age < policy["beatFreshMilliseconds"].as_i64().unwrap_or(0)) { return "loop-stopped"; }
    "ok"
}

/// 🩺️ The verdict on one peer as `{state, action, report, attempts}`.
pub fn verdict(input: &Value, policy: &Value) -> Value {
    let now = input["nowMs"].as_i64().unwrap_or(0);
    let memory = if input["memory"].is_null() { None } else { Some(&input["memory"]) };
    let state = sort(input, policy);
    let hold = policy["operatorHoldMilliseconds"].as_i64().unwrap_or(0);
    let due = |name: &str| memory.is_none_or(|memory| memory["state"] != name || memory["reportedMs"].as_i64().is_none_or(|reported| now - reported >= hold));
    let operator = |name: &str, attempts: i64, report: bool| json!({"state": name, "action": "operator", "report": report, "attempts": attempts});
    if state == "ok" { return json!({"state": "ok", "action": "none", "report": false, "attempts": 0}); }
    if state.starts_with("silent-") { return operator(state, 0, due(state)); }
    if state == "sync-held" { return json!({"state": "sync-held", "action": "none", "report": false, "attempts": 0}); }
    let kind = family(state);
    let inside = memory.is_some_and(|memory| family(memory["state"].as_str().unwrap_or("")) == kind && memory["firstAttemptMs"].as_i64().is_some_and(|first| now - first < policy["attemptWindowMilliseconds"].as_i64().unwrap_or(0)));
    let attempts = if inside { memory.map_or(0, |memory| memory["attempts"].as_i64().unwrap_or(0)) } else { 0 };
    if let Some(memory) = memory {
        if state == "loop-stopped" && memory["state"] == "roles-off" && now - memory["atMs"].as_i64().unwrap_or(0) < policy["rolesOffHoldMilliseconds"].as_i64().unwrap_or(0) {
            let report = memory["reportedMs"].as_i64().is_none_or(|reported| now - reported >= policy["rolesOffHoldMilliseconds"].as_i64().unwrap_or(0));
            return operator("roles-off", attempts, report);
        }
    }
    if attempts >= policy["maximumAttempts"].as_i64().unwrap_or(0) {
        let name = match kind { Some("ready") => "restart-ineffective", Some("sync") => "sync-ineffective", _ => "recovery-failed" };
        return operator(name, attempts, due(name));
    }
    if inside && memory.is_some_and(|memory| memory["lastAttemptMs"].as_i64().is_some_and(|last| now - last < policy["cooldownMilliseconds"].as_i64().unwrap_or(0))) { return json!({"state": state, "action": "wait", "report": false, "attempts": attempts}); }
    json!({"state": state, "action": match kind { Some("ready") => "restart-ready", Some("sync") => "sync-on", _ => "restart-replica" }, "report": false, "attempts": attempts + 1})
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
