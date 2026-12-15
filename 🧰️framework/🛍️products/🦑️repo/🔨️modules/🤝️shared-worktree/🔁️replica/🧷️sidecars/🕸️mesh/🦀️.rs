//! 🕸️ The pure rules of the fleet SSH mesh, byte-compatible with `🟨️.mjs`: the gate verdict on a peer's command, key rotation, the usable roster, the `authorized_keys` and `known_hosts` texts and key fingerprints. The runtime (keys, sshd, service, client, gate verbs) exists only in `🟨️.mjs`, which every machine runs with node built-ins.
//! @see ./🧬️schema/🔣️.json
//! @see https://man.openbsd.org/sshd#AUTHORIZED_KEYS_FILE_FORMAT

use semio_framework_hash::Sha256;
use semio_framework_io_base64::{base64_standard_decode, base64_standard_encode};
use serde_json::{json, Value};
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const DAY: i64 = 86_400_000;

/// 🧬️ The mesh schema.
pub static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("mesh schema"));

/// 📐️ The mesh policy (`Policy` of the schema).
pub fn policy() -> &'static Value { &ROOT["definitions"]["Policy"]["const"] }

/// 🚪️ The verdict of the gate on a command: `{ok:true,verb,args}` or `{ok:false,verb,reason}` exactly as `meshGateVerdictV1`.
pub fn gate_verdict(command: &str, policy: &Value) -> Value {
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some((verb, args)) = words.split_first() else { return json!({"ok": false, "verb": null, "reason": "empty"}) };
    let Some(rule) = policy["verbs"].get(*verb) else { return json!({"ok": false, "verb": null, "reason": "verb-unknown"}) };
    if rule["enabled"] != json!(true) { return json!({"ok": false, "verb": verb, "reason": "verb-refused"}); }
    let pid = |text: &&str| { let bytes = text.as_bytes(); (1..=10).contains(&bytes.len()) && bytes[0] != b'0' && bytes.iter().all(u8::is_ascii_digit) };
    let fits = match rule["arguments"].as_str().unwrap_or("") {
        "none" => args.is_empty(),
        "pids" => (1..=64).contains(&args.len()) && args.iter().all(pid),
        "cancel-word" => args.is_empty() || (args.len() == 1 && args[0] == policy["rebaseline"]["cancelWord"].as_str().unwrap_or("cancel")),
        "digest" => args.len() == 1 && args[0].len() == 64 && args[0].bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        _ => true,
    };
    if fits { json!({"ok": true, "verb": verb, "args": args}) } else { json!({"ok": false, "verb": verb, "reason": "argument-invalid"}) }
}

/// 🧭️ The bytes of the rebaseline marker the replica reads, exactly as `meshRebaselineMarkerV1`.
/// @see ./🧬️schema/🔣️.json `Policy.rebaseline`
pub fn rebaseline_marker(at_ms: i64, policy: &Value) -> String {
    let text = |key: &str| Value::String(policy["rebaseline"][key].as_str().unwrap_or("").to_string()).to_string();
    format!("{{\"version\":1,\"sequence\":0,\"atMs\":{at_ms},\"by\":{},\"reason\":{}}}", text("by"), text("reason"))
}

/// 🔎️ The verdict on a hardware address as a wake-on-LAN target, exactly as `meshMacVerdictV1`: `usable`, `malformed`, `zero`, `placeholder`, `multicast` or `locally-administered`.
pub fn mac_verdict(mac: &str, policy: &Value) -> &'static str {
    let bytes = mac.as_bytes();
    let well = bytes.len() == 17 && bytes.iter().enumerate().all(|(index, byte)| if index % 3 == 2 { *byte == b':' } else { byte.is_ascii_digit() || (b'a'..=b'f').contains(byte) });
    if !well { return "malformed"; }
    if mac == "00:00:00:00:00:00" { return "zero"; }
    if policy["mac"]["placeholders"].as_array().into_iter().flatten().any(|row| row.as_str() == Some(mac)) { return "placeholder"; }
    let first = u8::from_str_radix(&mac[..2], 16).unwrap_or(0) as i64;
    if first & policy["mac"]["multicastBit"].as_i64().unwrap_or(1) != 0 { "multicast" } else if first & policy["mac"]["locallyAdministeredBit"].as_i64().unwrap_or(2) != 0 { "locally-administered" } else { "usable" }
}

/// 🔄️ `rotate` when a key created at `created` is due at `now`, else `keep`.
pub fn rotation(created: i64, now: i64, policy: &Value) -> &'static str { if now - created >= policy["rotateDays"].as_i64().unwrap_or(30) * DAY { "rotate" } else { "keep" } }

/// #️⃣ The `ssh-keygen -l` fingerprint of a public key line; `None` when its blob is not base64.
pub fn fingerprint(public_key: &str) -> Option<String> {
    let blob = base64_standard_decode(public_key.split(' ').nth(1)?).ok()?;
    let mut hash = Sha256::default();
    hash.update(&blob);
    Some(format!("SHA256:{}", base64_standard_encode(hash.finalize()).trim_end_matches('=')))
}

/// 📇️ The usable roster at `now` as `meshUsableRosterV1`: fresh, not revoked, admitted origins (`verified` is the Ed25519 check of the caller) sorted by origin, with live user keys (active) and live host keys (also next ones).
pub fn usable_roster(roster: &[Value], revocations: &Value, now: i64, policy: &Value, verified: &dyn Fn(&Value) -> bool) -> Vec<Value> {
    let revoked = |kind: &str| -> Vec<String> { revocations["entries"].as_array().into_iter().flatten().filter(|row| row["kind"] == kind).filter_map(|row| row["value"].as_str().map(str::to_owned)).collect() };
    let (origins, keys) = (revoked("origin"), revoked("key"));
    let live = |key: &Value| !keys.iter().any(|value| key["fingerprint"].as_str() == Some(value)) && key["retiresMs"].as_i64().is_none_or(|retires| retires > now);
    let stale = policy["rosterStaleDays"].as_i64().unwrap_or(14) * DAY;
    let mut out: Vec<Value> = roster.iter().filter(|entry| !origins.iter().any(|origin| entry["originId"].as_str() == Some(origin)) && now - entry["wallMs"].as_i64().unwrap_or(0) <= stale && super::reach::entry_admitted(!entry["signature"].is_null(), verified(entry), now, policy)).map(|entry| {
        let mut entry = entry.clone();
        let users: Vec<Value> = entry["userKeys"].as_array().into_iter().flatten().filter(|key| live(key) && key["activeFromMs"].as_i64().unwrap_or(i64::MAX) <= now).cloned().collect();
        let hosts: Vec<Value> = entry["hostKeys"].as_array().into_iter().flatten().filter(|key| live(key)).cloned().collect();
        entry["userKeys"] = json!(users);
        entry["hostKeys"] = json!(hosts);
        entry
    }).collect();
    out.sort_by(|left, right| left["originId"].as_str().cmp(&right["originId"].as_str()));
    out
}

fn texts(value: &Value) -> Vec<&str> { value.as_array().into_iter().flatten().filter_map(Value::as_str).collect() }

/// 🔐️ The `authorized_keys` text as `meshAuthorizedKeysV1`: restricted, pinned to the peer's addresses, forced to the gate command with `{peer}` replaced.
pub fn authorized_keys(roster: &[Value], revocations: &Value, now: i64, gate_command: &str, policy: &Value, verified: &dyn Fn(&Value) -> bool) -> String {
    let mut out = String::new();
    for entry in usable_roster(roster, revocations, now, policy, verified) {
        let origin = entry["originId"].as_str().unwrap_or("");
        let addresses = texts(&entry["addresses"]);
        let from = if addresses.is_empty() { String::new() } else { format!(",from=\"{}\"", addresses.join(",")) };
        let command = gate_command.replace("{peer}", origin).replace('\\', "\\\\").replace('"', "\\\"");
        for key in entry["userKeys"].as_array().into_iter().flatten() { out.push_str(&format!("restrict{from},command=\"{command}\" {} semio-mesh:{origin}\n", key["key"].as_str().unwrap_or(""))); }
    }
    out
}

/// 🗝️ The `known_hosts` text as `meshKnownHostsV1`: one `semio-mesh-<origin>` line per usable host key.
pub fn known_hosts(roster: &[Value], revocations: &Value, now: i64, policy: &Value, verified: &dyn Fn(&Value) -> bool) -> String {
    let mut out = String::new();
    for entry in usable_roster(roster, revocations, now, policy, verified) {
        for key in entry["hostKeys"].as_array().into_iter().flatten() { out.push_str(&format!("semio-mesh-{} {}\n", entry["originId"].as_str().unwrap_or(""), key["key"].as_str().unwrap_or(""))); }
    }
    out
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
