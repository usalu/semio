//! 🚑️ The pure rules of the fleet healer, byte-compatible with `🟨️.mjs`: the plan of a round, the lease verdict and the rendezvous assignment of healers to peers. The runtime (probes, leases in the store, gate calls, audit) exists only in `🟨️.mjs`.
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const GIB: i64 = 1_073_741_824;

/// 🧬️ The healer schema.
pub static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("healer schema"));

/// 📐️ The healer policy (`Policy` of the schema).
pub fn policy() -> &'static Value { &ROOT["definitions"]["Policy"]["const"] }

/// 🎯️ The `count` healers of a peer with the smallest sha256 of `<peer>|<healer>`, never the peer itself.
pub fn assignees(target: &str, healers: &[&str], count: usize) -> Vec<String> {
    let mut ranked: Vec<(String, &str)> = healers.iter().filter(|healer| **healer != target).map(|healer| (sha256_hex(format!("{target}|{healer}").as_bytes()), *healer)).collect();
    ranked.sort();
    ranked.into_iter().take(count).map(|(_, healer)| healer.to_owned()).collect()
}

/// 🎫️ `acquire` (no lease or expired), `renew` (held by `me`) or `held`.
pub fn lease_verdict(lease: &Value, now: i64, me: &str) -> &'static str {
    if lease.is_null() || lease["untilMs"].as_i64().unwrap_or(0) <= now { "acquire" } else if lease["holder"].as_str() == Some(me) { "renew" } else { "held" }
}

fn strings(pairs: &[(&str, String)]) -> Value { Value::Object(pairs.iter().map(|(key, value)| ((*key).to_owned(), json!(value))).collect::<Map<_, _>>()) }

/// 🩺️ The plan of one round as `healPlanV1`: per peer the first applicable, allowed action out of its cool-down, within the hourly budget.
pub fn plan(input: &Value, policy: &Value, mesh: &Value) -> Vec<Value> {
    let (now, rule) = (input["nowMs"].as_i64().unwrap_or(0), &policy["actions"]);
    let mut budget = policy["maximumPerHour"].as_i64().unwrap_or(0) - input["hourCount"].as_i64().unwrap_or(0);
    let agents: Vec<&str> = mesh["agentNames"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut out = Vec::new();
    for target in input["targets"].as_array().into_iter().flatten() {
        if budget <= 0 { break; }
        let origin = target["origin"].as_str().unwrap_or("").to_owned();
        let age = target["attest"]["ageMs"].as_i64();
        let minutes = age.map_or_else(|| "unknown".to_owned(), |age| (age / 60_000).to_string());
        let threshold = |action: &str, key: &str| rule[action][key].as_i64().unwrap_or(i64::MAX);
        let mut candidates: Vec<(&str, Value, &str, Value)> = Vec::new();
        if target["reachable"] != json!(true) {
            let macs = target["macs"].as_array().cloned().unwrap_or_default();
            if !macs.is_empty() && age.is_none_or(|age| age >= threshold("wake", "attestStaleMilliseconds")) { candidates.push(("wake", json!(macs), "heal.wake", strings(&[("peer", origin.clone()), ("minutes", minutes.clone())]))); }
        } else if !target["status"].is_null() {
            let status = &target["status"];
            let paused: Vec<&Value> = status["stopped"].as_array().into_iter().flatten().filter(|row| row["stoppedForMs"].as_i64().unwrap_or(0) >= mesh["resumeAfterSeconds"].as_i64().unwrap_or(0) * 1000 && agents.contains(&row["comm"].as_str().unwrap_or(""))).collect();
            if !paused.is_empty() {
                let mut names: Vec<&str> = Vec::new();
                for row in &paused { let name = row["comm"].as_str().unwrap_or(""); if !names.contains(&name) { names.push(name); } }
                candidates.push(("resume-agents", json!(paused.iter().map(|row| row["pid"].as_i64().unwrap_or(0).to_string()).collect::<Vec<_>>()), "heal.resume-agents", strings(&[("peer", origin.clone()), ("count", paused.len().to_string()), ("seconds", mesh["resumeAfterSeconds"].as_i64().unwrap_or(0).to_string()), ("names", names.join(","))])));
            }
            let zombies = status["zombies"].as_array().cloned().unwrap_or_default();
            let mut parents: BTreeMap<i64, i64> = BTreeMap::new();
            for row in &zombies { *parents.entry(row["ppid"].as_i64().unwrap_or(0)).or_default() += 1; }
            if parents.values().any(|count| *count >= threshold("reap-zombies", "minimum")) { candidates.push(("reap-zombies", json!([]), "heal.reap-zombies", strings(&[("peer", origin.clone()), ("count", zombies.len().to_string())]))); }
            if age.is_none_or(|age| age >= threshold("restart-replica", "attestStaleMilliseconds")) { candidates.push(("restart-replica", json!([]), "heal.restart-replica", strings(&[("peer", origin.clone()), ("minutes", minutes.clone())]))); }
            if let (Some(pinned), Some(digest)) = (input["pinned"].as_str(), target["attest"]["digest"].as_str()) {
                let newer = &target["newerCode"];
                let stuck = !newer.is_null() && ["exhausted", "recovering", "failed"].contains(&newer["state"].as_str().unwrap_or("")) && newer["ageMs"].as_i64().unwrap_or(0) >= threshold("adopt-code", "stuckMilliseconds");
                if digest != pinned && (digest.is_empty() || stuck) { candidates.push(("adopt-code", json!([pinned]), "heal.adopt-code", strings(&[("peer", origin.clone()), ("running", if digest.is_empty() { "none".to_owned() } else { digest.chars().take(12).collect() }), ("pinned", pinned.chars().take(12).collect())]))); }
            }
            if let Some(free) = status["diskFreeBytes"].as_i64() {
                let floor = threshold("collect-disk", "floorBytes");
                if free < floor { candidates.push(("collect-disk", json!([]), "heal.collect-disk", strings(&[("peer", origin.clone()), ("free", (free / GIB).to_string()), ("floor", (floor / GIB).to_string())]))); }
            }
        }
        let due = |action: &str| rule[action]["enabled"] == json!(true) && input["history"][format!("{origin}|{action}")].as_i64().is_none_or(|last| now - last >= threshold(action, "cooldownMilliseconds"));
        if let Some((action, args, key, params)) = candidates.into_iter().find(|candidate| due(candidate.0)) {
            out.push(json!({"peer": origin, "action": action, "args": args, "reason": {"key": key, "params": params}}));
            budget -= 1;
        }
    }
    out
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
