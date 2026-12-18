use serde_json::Value;

/// 🧪️ Classifies a peer from observations already published by the mesh.
pub fn reach_cause(row: &Value, now_ms: i64, policy: &Value) -> &'static str {
    let probe = &row["probe"];
    let text = probe["error"].as_str().unwrap_or("").to_ascii_lowercase();
    let attest = row["attestAgeMs"].as_i64();
    if row["parked"].as_bool() == Some(true) { return "parked"; }
    let Some(wall) = row["entry"]["wallMs"].as_i64() else {
        return if attest.is_none() { "never-enrolled" } else { "not-in-roster" };
    };
    let stale_after = policy["reach"]["entryStaleMilliseconds"].as_i64().unwrap_or(0);
    let answered = probe["ok"].as_bool() == Some(true) && probe["atMs"].as_i64().is_some_and(|at| now_ms.saturating_sub(at) < stale_after);
    if now_ms.saturating_sub(wall) >= stale_after && !answered { return "stale-entry"; }
    if probe.is_null() { return "unprobed"; }
    if probe["ok"].as_bool() == Some(true) { return "reachable"; }
    if text.contains("cannot find module") { return "gate-crash"; }
    let fresh = attest.is_some_and(|age| age < policy["reach"]["attestFreshMilliseconds"].as_i64().unwrap_or(0));
    match probe["reason"].as_str().unwrap_or("") {
        "refused" => "sshd-off",
        "denied" => "key-not-authorized",
        "host-key" => "host-key",
        "no-route" if fresh => "address-stale",
        "no-route" => "host-down",
        "no-address" => "no-address",
        "timeout" if text.contains("banner exchange") => "sshd-overloaded",
        "timeout" if fresh => "address-stale",
        "timeout" => "host-down",
        "error" if text.contains("kex_exchange_identification") || text.contains("reset by peer") => "sshd-wedged",
        _ => "error",
    }
}
