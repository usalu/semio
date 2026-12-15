//! 🧭️ DRAFT Rust twin of `reach.mjs`, appended to `🕸️mesh/🦀️.rs` after FLIGHT 87 LANDED; reads the same `reach-fixture.json` (moved to `🧪️tests/🧫️fixtures/🧭️reach.json`).
//! @see ./🧬️schema/🔣️.json `Policy.reach`

use serde_json::{json, Value};

/// 🧪️ The cause of one peer, exactly as `meshReachCauseV1`.
pub fn reach_cause(row: &Value, now_ms: i64, policy: &Value) -> &'static str {
    let probe = &row["probe"];
    let text = probe["error"].as_str().unwrap_or("");
    let attest = row["attestAgeMs"].as_i64();
    if row["parked"] == json!(true) { return "parked"; }
    let Some(wall) = row["entry"]["wallMs"].as_i64() else { return if attest.is_none() { "never-enrolled" } else { "not-in-roster" } };
    if now_ms - wall >= policy["reach"]["entryStaleMilliseconds"].as_i64().unwrap_or(0) { return "stale-entry"; }
    if probe.is_null() { return "unprobed"; }
    if probe["ok"] == json!(true) { return "reachable"; }
    if text.to_lowercase().contains("cannot find module") { return "gate-crash"; }
    let fresh = attest.is_some_and(|age| age < policy["reach"]["attestFreshMilliseconds"].as_i64().unwrap_or(0));
    match probe["reason"].as_str().unwrap_or("") {
        "refused" => "sshd-off",
        "denied" => "key-not-authorized",
        "host-key" => "host-key",
        "no-route" => if fresh { "address-stale" } else { "host-down" },
        "no-address" => "no-address",
        "timeout" => if text.to_lowercase().contains("banner exchange") { "sshd-overloaded" } else if fresh { "address-stale" } else { "host-down" },
        "error" => if text.contains("kex_exchange_identification") || text.to_lowercase().contains("reset by peer") { "sshd-wedged" } else { "error" },
        _ => "error",
    }
}

/// 📮️ The addresses to try, exactly as `meshAddressUnionV1`.
pub fn address_union(entry: &Value, store: &Value, policy: &Value) -> Vec<String> {
    let newer = store["observedAtMs"].as_i64().zip(entry["wallMs"].as_i64()).is_some_and(|(seen, wall)| seen > wall);
    let strings = |value: &Value| value.as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_default();
    let mut picked: Vec<String> = Vec::new();
    for address in (if newer { strings(&store["addresses"]) } else { Vec::new() }).into_iter().chain(strings(&entry["addresses"])) { if !picked.contains(&address) { picked.push(address); } }
    picked.truncate(policy["reach"]["addressLimit"].as_u64().unwrap_or(4) as usize);
    picked
}

/// ⏱️ The next probe time, exactly as `meshProbeNextV1`.
pub fn probe_next(at_ms: i64, failures: u32, address_changed: bool, policy: &Value) -> i64 {
    let every = policy["probe"]["everyMilliseconds"].as_i64().unwrap_or(900_000);
    if address_changed { return at_ms; }
    if failures == 0 { return at_ms + every; }
    at_ms + every.min(policy["reach"]["backoffBaseMilliseconds"].as_i64().unwrap_or(30_000) * (1i64 << (failures - 1).min(20)))
}

/// 🕰️ The connect timeout of an attempt, exactly as `meshConnectTimeoutV1`.
pub fn connect_timeout(attempt: u32, policy: &Value) -> i64 {
    policy["reach"]["connectTimeoutMaxSeconds"].as_i64().unwrap_or(30).min(policy["connectTimeoutSeconds"].as_i64().unwrap_or(6) * (1i64 << attempt.min(20)))
}

#[cfg(test)]
mod reach_tests {
    use super::*;
    const FIXTURE: &str = include_str!("🧪️tests/🧫️fixtures/🧭️reach.json");

    #[test]
    fn every_case_of_the_reach_fixture_gets_its_verdict() {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let now = fixture["nowMs"].as_i64().unwrap();
        let policy = &fixture["policy"];
        for case in fixture["cause"].as_array().unwrap() { assert_eq!(reach_cause(&case["row"], now, policy), case["expected"].as_str().unwrap(), "{}", case["name"]); }
        for case in fixture["union"].as_array().unwrap() { assert_eq!(json!(address_union(&case["entry"], &case["store"], policy)), case["expected"], "{}", case["name"]); }
        for case in fixture["next"].as_array().unwrap() { assert_eq!(probe_next(case["atMs"].as_i64().unwrap(), case["failures"].as_u64().unwrap() as u32, case["addressChanged"] == json!(true), policy), case["expected"].as_i64().unwrap()); }
        for case in fixture["timeout"].as_array().unwrap() { assert_eq!(connect_timeout(case["attempt"].as_u64().unwrap() as u32, policy), case["expected"].as_i64().unwrap()); }
    }
}
