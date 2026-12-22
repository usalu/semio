//! 🚑️ The pure rules of the fleet healer, byte-compatible with `🟨️.mjs`: the plan of a round, the lease verdict and the rendezvous assignment of healers to peers. The runtime (probes, leases in the store, gate calls, audit) exists only in `🟨️.mjs`.
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, sync::LazyLock};

#[path = "🔁️loop/🦀️.rs"]
pub mod loop_rule;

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

/// 🧱️ Whether the boot stage refused the last order because of its shape: an order with a string `mode` and an outcome `refused` with reason `shape` of the same sequence.
pub fn shape_refused(order: &Value, outcome: &Value) -> bool {
    order["mode"].is_string() && outcome["state"] == "refused" && outcome["reason"] == "shape" && !order["sequence"].is_null() && outcome["sequence"] == order["sequence"]
}

/// 🧭️ The mode of a directed restart for a peer out of progress for `age` ms (`None`: never attested); `behind` is false for a peer whose boot stage refused the shape of a mode order.
pub fn direct_mode(age: Option<i64>, behind: bool, policy: &Value) -> &'static str {
    let rule = &policy["actions"]["direct-restart"];
    match age {
        Some(age) if behind && age >= rule["adoptStoreAfterMilliseconds"].as_i64().unwrap_or(i64::MAX) => "adopt-store",
        Some(age) if age < rule["rebaselineAfterMilliseconds"].as_i64().unwrap_or(i64::MAX) => "restart",
        _ => "rebaseline",
    }
}

fn strings(pairs: &[(&str, String)]) -> Value { Value::Object(pairs.iter().map(|(key, value)| ((*key).to_owned(), json!(value))).collect::<Map<_, _>>()) }

/// 📦️ Whether and why a peer adopts the pinned snapshot, as `healAdoptVerdictV1`: `stuck`, `boot` or `None`. It reads no retirement: a retired peer stays retired.
pub fn adopt_verdict(target: &Value, pinned: &str, pinned_boot: Option<i64>, rule: &Value) -> Option<&'static str> {
    let digest = target["attest"]["digest"].as_str()?;
    if digest == pinned { return None; }
    if digest.is_empty() { return Some("stuck"); }
    if target["attest"]["kind"] == json!("native") {
        let (Some(pinned_boot), Some(boot)) = (pinned_boot, target["status"]["bootVersion"].as_i64()) else { return None };
        return if rule["olderBootWithoutRecord"] == json!(true) && boot < pinned_boot { Some("boot") } else { None };
    }
    let newer = &target["newerCode"];
    if !newer.is_null() {
        let state = newer["state"].as_str().unwrap_or("");
        let stuck = rule["stuckStates"].as_array().into_iter().flatten().any(|row| row.as_str() == Some(state)) && newer["ageMs"].as_i64().unwrap_or(0) >= rule["stuckMilliseconds"].as_i64().unwrap_or(i64::MAX);
        return if stuck { Some("stuck") } else { None };
    }
    let (Some(pinned_boot), Some(boot)) = (pinned_boot, target["status"]["bootVersion"].as_i64()) else { return None };
    if rule["olderBootWithoutRecord"] == json!(true) && boot < pinned_boot { Some("boot") } else { None }
}

/// 🪢️ The age of the health record of a wedged replica (as `healWedgedV1`): process alive, health stale and no beat younger than the limit.
pub fn wedged(status: &Value, rule: &Value) -> Option<i64> {
    let limit = rule["healthStaleMilliseconds"].as_i64().unwrap_or(i64::MAX);
    status["replicaPid"].as_i64()?;
    if status["boot"].is_null() && status["blocked"]["step"] == json!("boot") { return Some(limit); }
    let health = status["boot"]["facts"]["health"]["ageMs"].as_i64().filter(|age| *age >= limit)?;
    if status["boot"]["facts"]["beat"]["ageMs"].as_i64().is_some_and(|age| age < limit) { None } else { Some(health) }
}

/// ⏳️ The start hang phase of a peer as `healStartHangV1`: its boot phase when it is one of `startHangPhases`, else `None`.
pub fn start_hang<'a>(status: &'a Value, policy: &Value) -> Option<&'a str> {
    let phase = status["boot"]["state"]["phase"].as_str()?;
    policy["startHangPhases"].as_array().into_iter().flatten().any(|row| row.as_str() == Some(phase)).then_some(phase)
}

/// 🩺️ The plan of one round as `healPlanV1`: per peer the first applicable, allowed action out of its cool-down, within the hourly budget.
pub fn plan(input: &Value, policy: &Value, mesh: &Value) -> Vec<Value> {
    let (now, rule) = (input["nowMs"].as_i64().unwrap_or(0), &policy["actions"]);
    let mut budget = policy["maximumPerHour"].as_i64().unwrap_or(0) - input["hourCount"].as_i64().unwrap_or(0);
    let mut out = Vec::new();
    for target in input["targets"].as_array().into_iter().flatten() {
        if budget <= 0 { break; }
        let origin = target["origin"].as_str().unwrap_or("").to_owned();
        let age = target["attest"]["ageMs"].as_i64();
        let stalled = target["attest"]["stalledMs"].as_i64();
        let alive = target["activity"].is_object() && target["activity"]["ageMs"].as_i64().is_some_and(|age| age < rule["restart-replica"]["attestStaleMilliseconds"].as_i64().unwrap_or(i64::MAX)) && target["activity"]["stalledMs"].as_i64().is_some_and(|stalled| stalled < rule["restart-replica"]["attestStaleMilliseconds"].as_i64().unwrap_or(i64::MAX));
        let minutes = age.map_or_else(|| "unknown".to_owned(), |age| (age.max(stalled.unwrap_or(0)) / 60_000).to_string());
        let threshold = |action: &str, key: &str| rule[action][key].as_i64().unwrap_or(i64::MAX);
        let mut candidates: Vec<(&str, Value, &str, Value)> = Vec::new();
        if target["reachable"] != json!(true) {
            let macs = target["macs"].as_array().cloned().unwrap_or_default();
            if !macs.is_empty() && age.is_none_or(|age| age >= threshold("wake", "attestStaleMilliseconds")) { candidates.push(("wake", json!(macs), "heal.wake", strings(&[("peer", origin.clone()), ("minutes", minutes.clone())]))); }
        } else if !target["status"].is_null() {
            let status = &target["status"];
            let paused: Vec<&Value> = status["stopped"].as_array().into_iter().flatten().filter(|row| row["stoppedForMs"].as_i64().unwrap_or(0) >= mesh["resumeAfterSeconds"].as_i64().unwrap_or(0) * 1000 && row["heldByWarden"] != json!(true)).collect();
            if !paused.is_empty() {
                let mut names: Vec<&str> = Vec::new();
                for row in &paused { let name = row["comm"].as_str().unwrap_or(""); if !names.contains(&name) { names.push(name); } }
                candidates.push(("resume-agents", json!(paused.iter().map(|row| row["pid"].as_i64().unwrap_or(0).to_string()).collect::<Vec<_>>()), "heal.resume-agents", strings(&[("peer", origin.clone()), ("count", paused.len().to_string()), ("seconds", mesh["resumeAfterSeconds"].as_i64().unwrap_or(0).to_string()), ("names", names.join(","))])));
            }
            let zombies = status["zombies"].as_array().cloned().unwrap_or_default();
            let mut parents: BTreeMap<i64, i64> = BTreeMap::new();
            for row in &zombies { *parents.entry(row["ppid"].as_i64().unwrap_or(0)).or_default() += 1; }
            if parents.values().any(|count| *count >= threshold("reap-zombies", "minimum")) { candidates.push(("reap-zombies", json!([]), "heal.reap-zombies", strings(&[("peer", origin.clone()), ("count", zombies.len().to_string())]))); }
            if status["orphans"].as_i64().unwrap_or(0) >= threshold("end-orphans", "minimum") { candidates.push(("end-orphans", json!([]), "heal.end-orphans", strings(&[("peer", origin.clone()), ("count", status["orphans"].as_i64().unwrap_or(0).to_string())]))); }
            let hung = start_hang(status, policy).is_some();
            if let Some(health) = wedged(status, &rule["restart-wedged"]).filter(|_| !hung) {
                let minutes = (health / 60_000).to_string();
                if input["history"][format!("{origin}|restart-wedged")].as_i64().is_some_and(|last| now - last >= threshold("rebaseline", "settleMilliseconds")) { candidates.push(("rebaseline", json!([]), "heal.rebaseline", strings(&[("peer", origin.clone()), ("minutes", minutes.clone())]))); }
                candidates.push(("restart-wedged", json!([]), "heal.restart-wedged", strings(&[("peer", origin.clone()), ("minutes", minutes)])));
            }
            if !hung && !alive && (age.is_none_or(|age| age >= threshold("restart-replica", "attestStaleMilliseconds")) || stalled.is_some_and(|stalled| stalled >= threshold("restart-replica", "attestStaleMilliseconds"))) { candidates.push(("restart-replica", json!([]), "heal.restart-replica", strings(&[("peer", origin.clone()), ("minutes", minutes.clone())]))); }
            if let (Some(pinned), Some(digest), false) = (input["pinned"].as_str(), target["attest"]["digest"].as_str(), alive) {
                match adopt_verdict(target, pinned, input["pinnedBootVersion"].as_i64(), &rule["adopt-code"]) {
                    Some("boot") => candidates.push(("adopt-code", json!([pinned]), "heal.adopt-boot", strings(&[("peer", origin.clone()), ("running", status["bootVersion"].as_i64().unwrap_or(0).to_string()), ("pinned", input["pinnedBootVersion"].as_i64().unwrap_or(0).to_string())]))),
                    Some(_) => candidates.push(("adopt-code", json!([pinned]), "heal.adopt-code", strings(&[("peer", origin.clone()), ("running", if digest.is_empty() { "none".to_owned() } else { digest.chars().take(12).collect() }), ("pinned", pinned.chars().take(12).collect())]))),
                    None => {}
                }
            }
            if let Some(free) = status["diskFreeBytes"].as_i64() {
                let floor = threshold("collect-disk", "floorBytes");
                if free < floor { candidates.push(("collect-disk", json!([]), "heal.collect-disk", strings(&[("peer", origin.clone()), ("free", (free / GIB).to_string()), ("floor", (floor / GIB).to_string())]))); }
            }
        }
        let escalate_after = threshold("escalate", "attestStaleMilliseconds");
        if !alive && start_hang(&target["status"], policy).is_none() && (age.is_none_or(|age| age >= escalate_after) || stalled.is_some_and(|stalled| stalled >= escalate_after)) {
            let prefix = format!("{origin}|");
            let mut tried: Vec<String> = input["history"].as_object().into_iter().flatten().filter_map(|(key, _)| key.strip_prefix(prefix.as_str())).filter(|action| *action != "escalate").map(str::to_owned).collect();
            tried.sort();
            tried.dedup();
            candidates.push(("escalate", json!([]), "heal.escalate", strings(&[("peer", origin.clone()), ("minutes", minutes.clone()), ("actions", if tried.is_empty() { "none".to_owned() } else { tried.join(",") })])));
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
