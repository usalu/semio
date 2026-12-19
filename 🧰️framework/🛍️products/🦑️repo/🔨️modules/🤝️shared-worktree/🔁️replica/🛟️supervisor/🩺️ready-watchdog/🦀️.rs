//! 🩺️ The readiness-record rules of the replica supervisor, byte-compatible with the TypeScript twin `🟦️.ts`: the verdict on the record `ready.json` of the origin and the restart rate limit of the agent. The boot stage that acts on them is the TypeScript supervisor.
//! @see ./🧬️schema/🔣️.json

use serde_json::Value;
use std::sync::LazyLock;

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("ready watchdog schema"));

/// 📐️ One numeric constant of the watchdog policy (`Policy` of the schema).
pub fn policy(key: &str) -> u64 { ROOT["definitions"]["Policy"]["const"][key].as_u64().expect("ready watchdog policy key") }

/// 🧮️ The verdict on the readiness record at `now` for the daemon spawned at `spawn`: `unknown`, `young`, `fresh`, `agent-down`, `agent-young` or `expired` (rules of `readyVerdictV1`). `updated` is the time of the record (null or no whole number is unknown), `agent` the record of the build agent (null when there is none), `agent_alive` whether its pid lives.
pub fn verdict(updated: &Value, agent: &Value, agent_alive: bool, now: u64, spawn: u64) -> &'static str {
    let expire = policy("expireMs") as i128;
    let Some(updated) = updated.as_u64() else { return "unknown" };
    if (now as i128 - spawn as i128) < expire { return "young"; }
    if (now as i128 - updated as i128) < expire { return "fresh"; }
    if !agent.get("pid").and_then(Value::as_u64).is_some_and(|pid| pid > 0) || !agent_alive { return "agent-down"; }
    if agent.get("startedMs").and_then(Value::as_u64).is_some_and(|started| (now as i128 - started as i128) < expire) { return "agent-young"; }
    "expired"
}

/// 🚦️ Whether another restart is allowed at `now` given the times of the earlier ones: `budget`, `cooldown` or `allowed`.
pub fn restart_verdict(history: &[u64], now: u64) -> &'static str {
    let age = |at: &u64| now as i128 - *at as i128;
    if history.iter().filter(|at| age(at) < policy("windowMs") as i128).count() as u64 >= policy("maximumPerWindow") { return "budget"; }
    if history.iter().any(|at| age(at) < policy("cooldownMs") as i128) { "cooldown" } else { "allowed" }
}
