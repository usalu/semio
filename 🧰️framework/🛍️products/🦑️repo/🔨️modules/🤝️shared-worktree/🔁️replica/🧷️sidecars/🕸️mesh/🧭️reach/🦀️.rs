//! 🧭️ The reach rules of the fleet mesh, byte-compatible with `🟨️.mjs`: the cause of an unreachable peer, the addresses to try with the last good one first, the back-off of a failed probe, the doubling connect timeout, the self-enrol plan, the loopback banner and self-check of the own listener, the scheduling lines of the service and the admission and signed body of a roster entry (the Ed25519 check itself is the port of the caller). Cases: `🧪️tests/🧫️fixtures/🧭️reach.json`.
//! @see ../🧬️schema/🔣️.json
//! @see https://www.rfc-editor.org/rfc/rfc8032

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

fn strings(value: &Value) -> Vec<String> { value.as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(String::from)).collect()).unwrap_or_default() }

/// 📮️ The addresses to try, exactly as `meshAddressUnionV1`: the last good one first when it is published, a store row newer than the entry before the entry, no duplicates, at most `addressLimit`.
pub fn address_union(entry: &Value, store: &Value, policy: &Value, last_ok: Option<&str>) -> Vec<String> {
    let newer = store["observedAtMs"].as_i64().zip(entry["wallMs"].as_i64()).is_some_and(|(seen, wall)| seen > wall);
    let all: Vec<String> = (if newer { strings(&store["addresses"]) } else { Vec::new() }).into_iter().chain(strings(&entry["addresses"])).collect();
    let mut picked: Vec<String> = Vec::new();
    for address in last_ok.filter(|address| all.iter().any(|row| row == address)).map(String::from).into_iter().chain(all) { if !picked.contains(&address) { picked.push(address); } }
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

/// 🕰️ The connect timeout in seconds of an attempt, exactly as `meshConnectTimeoutV1`.
pub fn connect_timeout(attempt: u32, policy: &Value) -> i64 {
    policy["reach"]["connectTimeoutMaxSeconds"].as_i64().unwrap_or(30).min(policy["connectTimeoutSeconds"].as_i64().unwrap_or(6) * (1i64 << attempt.min(20)))
}

/// 🚪️ The self-enrol plan, exactly as `meshEnrolPlanV1`.
pub fn enrol_plan(facts: &Value) -> Vec<&'static str> {
    [("directoryReady", "install-runtime"), ("closureComplete", "heal-closure"), ("keysReady", "make-keys")].into_iter().filter(|(key, _)| facts[*key] != json!(true)).map(|(_, step)| step)
        .chain(["entryFresh", "entryMatchesKeys", "addressesMatch"].iter().any(|key| facts[*key] != json!(true)).then_some("write-entry"))
        .chain(["authorizedCurrent", "knownHostsCurrent"].iter().any(|key| facts[*key] != json!(true)).then_some("write-trust"))
        .chain((facts["serviceRunning"] != json!(true)).then_some("start-service"))
        .chain((facts["entrySigned"] != json!(true)).then_some("sign-entry"))
        .collect()
}

/// 🔊️ Whether the received bytes are the identification line of an ssh server, exactly as `meshBannerOkV1`.
pub fn banner_ok(received: &str) -> bool {
    let Some(line) = received.split_inclusive('\n').next().filter(|line| line.ends_with('\n')) else { return false };
    let line = line.trim_end_matches('\n').trim_end_matches('\r');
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

fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => { let mut keys: Vec<&String> = map.keys().collect(); keys.sort(); format!("{{{}}}", keys.into_iter().map(|key| format!("{}:{}", Value::String(key.clone()), canonical(&map[key]))).collect::<Vec<_>>().join(",")) }
        Value::Array(rows) => format!("[{}]", rows.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => other.to_string(),
    }
}

/// 🧾️ The bytes a roster entry is signed over, exactly as `meshEntryBodyV1`: its canonical JSON without `signature` and `wallMs`.
pub fn entry_body(entry: &Value) -> String {
    let mut body = entry.clone();
    if let Value::Object(map) = &mut body { map.remove("signature"); map.remove("wallMs"); }
    canonical(&body)
}

/// 🛂️ Whether a roster entry may be used, exactly as `meshEntryAdmittedV1`: a bad signature never, no signature only before `signature.requiredFromMs`.
pub fn entry_admitted(signed: bool, verified: bool, now_ms: i64, policy: &Value) -> bool {
    if signed { verified } else { now_ms < policy["signature"]["requiredFromMs"].as_i64().unwrap_or(0) }
}

/// 🩹️ The paths of `wanted` that `present` lacks, exactly as `meshClosureMissingPathsV1`.
pub fn closure_missing_paths(wanted: &[String], present: &[String]) -> Vec<String> { wanted.iter().filter(|path| !present.contains(path)).cloned().collect() }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
