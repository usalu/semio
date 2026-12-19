//! 🐕️ The stall rules of the replica watchdog, byte-compatible with the TypeScript twin `🟦️.ts`: the verdict on an activity record, the restart rate limit and the stall bound of the environment. The boot stage that acts on them is the TypeScript supervisor.
//! @see ./🧬️schema/🔣️.json

use serde_json::Value;
use std::sync::LazyLock;

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("activity watchdog schema"));

/// 📐️ One constant of the watchdog policy (`Policy` of the schema).
pub fn policy(key: &str) -> u64 { ROOT["definitions"]["Policy"]["const"][key].as_u64().expect("activity watchdog policy key") }

fn listed(key: &str, stage: &str) -> bool { ROOT["definitions"]["Policy"]["const"][key].as_array().is_some_and(|list| list.iter().any(|item| item == stage)) }

/// 🧮️ The verdict on one activity record at `now` for the daemon spawned at `spawn`: `invalid`, `foreign`, `stale`, `paused`, `idle`, `ok` or `stalled` (rules of `activityVerdictV1`). A `stall` of 0 never stalls.
pub fn verdict(record: &Value, now: u64, spawn: u64, stall: u64) -> &'static str {
    let count = |key: &str| record.get(key).and_then(|value| if value.is_u64() { value.as_u64() } else { None });
    let (Some(done), Some(total), Some(progress), Some(since), Some(wall), Some(started), Some(stage)) = (count("done"), count("total"), count("progressMs"), count("sinceMs"), count("wallMs"), count("startedMs"), record.get("stage").and_then(Value::as_str)) else { return "invalid" };
    if started < spawn { return "foreign"; }
    if now as i128 - wall as i128 > policy("freshMs") as i128 { return "stale"; }
    if listed("pausedStages", stage) { return "paused"; }
    if stall == 0 { return "ok"; }
    if done < total { return if wall as i128 - progress as i128 >= stall as i128 { "stalled" } else { "ok" }; }
    if listed("idleStages", stage) { return "idle"; }
    if wall as i128 - since as i128 >= stall as i128 { "stalled" } else { "ok" }
}

/// 🚦️ Whether another restart is allowed at `now` given the times of the earlier ones: `budget`, `cooldown` or `allowed`.
pub fn restart_verdict(history: &[u64], now: u64) -> &'static str {
    let age = |at: &u64| now as i128 - *at as i128;
    if history.iter().filter(|at| age(at) < policy("windowMs") as i128).count() as u64 >= policy("maximumPerWindow") { return "budget"; }
    if history.iter().any(|at| age(at) < policy("cooldownMs") as i128) { "cooldown" } else { "allowed" }
}

/// ⏱️ The stall bound in milliseconds: `SEMIO_FLEET_BOOT_ACTIVITY_STALL_MS` when it is a non-negative number (0 turns the watchdog off), else the policy.
pub fn stall_limit(environment: &dyn Fn(&str) -> Option<String>) -> u64 {
    environment("SEMIO_FLEET_BOOT_ACTIVITY_STALL_MS").filter(|raw| !raw.is_empty()).and_then(|raw| raw.parse::<f64>().ok()).filter(|value| value.is_finite() && *value >= 0.0).map_or_else(|| policy("stallMs"), |value| value as u64)
}
