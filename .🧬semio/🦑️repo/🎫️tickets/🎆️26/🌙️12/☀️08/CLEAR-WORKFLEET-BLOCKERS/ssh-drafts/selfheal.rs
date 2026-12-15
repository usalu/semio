//! 🩺️ DRAFT Rust twin of `selfheal.mjs`, appended to `🕸️mesh/🦀️.rs` after FLIGHT 87 LANDED; reads the same fixture (`🧪️tests/🧫️fixtures/🧭️reach.json`).
//! @see ./🧬️schema/🔣️.json `Policy.selfCheck` and `Policy.priority`

use serde_json::{json, Value};

/// 🔊️ Whether the received bytes are the identification line of an ssh server, exactly as `meshBannerOkV1`.
pub fn banner_ok(received: &str) -> bool {
    let Some(line) = received.split_inclusive('\n').next().filter(|line| line.ends_with('\n')) else { return false };
    let line = line.trim_end_matches(['\r', '\n']);
    let Some(rest) = line.strip_prefix("SSH-2.0-").or_else(|| line.strip_prefix("SSH-1.99-")) else { return false };
    let software = rest.split(' ').next().unwrap_or("");
    !software.is_empty() && software.bytes().all(|byte| (0x21..=0x7e).contains(&byte)) && rest[software.len()..].bytes().all(|byte| (0x20..=0x7e).contains(&byte))
}

/// 🪜️ One step of the self-check of the own listener, exactly as `meshSelfCheckStepV1`; the state is `{failures, restarts}`.
pub fn self_check_step(state: &Value, ok: bool, now_ms: i64, policy: &Value) -> Value {
    let rule = &policy["selfCheck"];
    let window = rule["windowMilliseconds"].as_i64().unwrap_or(600_000);
    let recent: Vec<i64> = state["restarts"].as_array().map(|rows| rows.iter().filter_map(Value::as_i64).filter(|at| now_ms - at < window).collect()).unwrap_or_default();
    if ok { return json!({"state": {"failures": 0, "restarts": recent}, "action": "none"}); }
    let failures = state["failures"].as_i64().unwrap_or(0) + 1;
    if failures < rule["failuresToRestart"].as_i64().unwrap_or(2) { return json!({"state": {"failures": failures, "restarts": recent}, "action": "none"}); }
    if recent.len() as i64 >= rule["restartsToEscalate"].as_i64().unwrap_or(3) { return json!({"state": {"failures": 0, "restarts": []}, "action": "restart-service"}); }
    let mut next = recent;
    next.push(now_ms);
    json!({"state": {"failures": 0, "restarts": next}, "action": "restart-sshd"})
}

/// 🚦️ The scheduling lines of the service definition, exactly as `meshServicePriorityV1`.
pub fn service_priority(platform: &str, policy: &Value) -> String {
    let rule = &policy["priority"];
    match platform {
        "macos" => format!(" <key>ProcessType</key><string>{}</string>\n", rule["macos"].as_str().unwrap_or("Interactive")),
        "linux" => format!("CPUWeight={}\nIOWeight={}\n", rule["linuxCpuWeight"], rule["linuxIoWeight"]),
        _ => String::new(),
    }
}

#[cfg(test)]
mod selfheal_tests {
    use super::*;
    const FIXTURE: &str = include_str!("🧪️tests/🧫️fixtures/🧭️reach.json");

    #[test]
    fn every_case_of_the_selfheal_fixture_gets_its_verdict() {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let policy = &fixture["policy"];
        for case in fixture["banner"].as_array().unwrap() { assert_eq!(banner_ok(case["received"].as_str().unwrap()), case["expected"] == json!(true)); }
        for case in fixture["selfCheck"].as_array().unwrap() { assert_eq!(self_check_step(&case["state"], case["ok"] == json!(true), case["nowMs"].as_i64().unwrap(), policy), case["expected"], "{}", case["name"]); }
        for case in fixture["priority"].as_array().unwrap() { assert_eq!(service_priority(case["platform"].as_str().unwrap(), policy), case["expected"].as_str().unwrap()); }
    }
}
