use super::*;
use super::snapshot::say;

fn fixture() -> Value { serde_json::from_str(include_str!("../🔒️lock-queue/🔣️.json")).unwrap() }

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn ticket_owner_requires_original_identity_and_verified_queue_entry() {
    let root = std::env::temp_dir().join(format!("scheduler-owner-{}-{}", std::process::id(), now_ms()));
    fs::create_dir_all(&root).unwrap();
    let pid = u64::from(std::process::id());
    let locale = if cfg!(target_os = "macos") { "en_US.UTF-8" } else { "C.UTF-8" };
    let output = Command::new("ps").env("LC_ALL", locale).args(["-o", "lstart=", "-p", &pid.to_string()]).output().unwrap();
    let start = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    assert_eq!(own_start(),Some(start.as_str()));
    let subject = json!({"pid":pid,"start":start});
    assert_eq!(ticket_owner(&queued_ticket_owners(&root), &subject), Owner::Alive);
    assert_eq!(ticket_owner(&queued_ticket_owners(&root), &json!({"pid":pid,"start":"different"})), Owner::Gone);
    assert_eq!(ticket_owner(&queued_ticket_owners(&root), &json!({"pid":pid})), Owner::Unknown);
    let entry = Entry::join(&root, "test").unwrap();
    assert_eq!(ticket_owner(&queued_ticket_owners(&root), &subject), Owner::Queued);
    drop(entry);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn lock_queue_decisions_match_the_neutral_fixture() {
    let fixture = fixture();
    let silence = fixture["silenceMs"].as_u64().unwrap();
    assert_eq!(silence, number(&policy()["heartbeatTimeoutMs"]) / number(&store_protocol()["holderSilenceDivisor"]));
    for row in fixture["owner"].as_array().unwrap() {
        assert_eq!(owner_alive(row["recordToken"].as_str().unwrap(), row["probe"].as_str()), row["alive"], "{}", row["name"]);
    }
    for row in fixture["queue"].as_array().unwrap() {
        let entries: Vec<(String, bool)> = row["entries"].as_array().unwrap().iter().map(|entry| (entry["name"].as_str().unwrap().into(), entry["alive"].as_bool().unwrap())).collect();
        let (drop, position) = plan_queue(&entries, row["self"].as_str().unwrap());
        assert_eq!(json!({"drop":drop,"position":position}), row["expected"], "{}", row["name"]);
    }
    for row in fixture["lock"].as_array().unwrap() {
        let holder = row["holder"].as_object().map(|holder| Holder {
            pid: holder["pid"].as_u64().unwrap(), operation: holder["operation"].as_str().unwrap().into(), command: holder["command"].as_str().unwrap().into(),
            since: holder["since"].as_u64().unwrap(), heartbeat: holder["heartbeat"].as_u64().unwrap(), alive: holder["alive"].as_bool().unwrap(),
            token: holder.get("token").and_then(Value::as_str).unwrap_or_default().into(),
        });
        let decision = decide(row["now"].as_u64().unwrap(), silence, row["locked"].as_bool().unwrap(), row["position"].as_u64().unwrap() as usize, holder.as_ref(), None);
        let expected = &row["expected"];
        assert_eq!(decision.action, expected["action"], "{}", row["name"]);
        assert_eq!(decision.key.map_or(Value::Null, Value::from), expected["key"], "{}", row["name"]);
        assert_eq!(decision.values, expected["values"], "{}", row["name"]);
        if let Some(key) = decision.key {
            let pairs: Vec<(&str, String)> = decision.values.as_object().unwrap().iter().map(|(name, value)| (name.as_str(), value.as_str().map_or_else(|| value.to_string(), str::to_owned))).collect();
            for language in ["en", "de"] { assert_eq!(say(language, key, &pairs), expected[language], "{}", row["name"]); }
        }
    }
}
#[test]
fn paused_lock_holder_matches_the_neutral_fixture() {
    let suite: Value = serde_json::from_str(include_str!("../⏸️pause/🧫️.json")).unwrap();
    let seen = suite["lastSeen"].as_u64().unwrap();
    let silence = suite["lock"]["silence"].as_u64().unwrap();
    assert_eq!(silence, number(&policy()["heartbeatTimeoutMs"]) / number(&store_protocol()["holderSilenceDivisor"]));
    let holder = Holder { pid: 12345, operation: "heartbeat".into(), command: "repo run".into(), since: seen, heartbeat: seen,
        alive: true, token: "verified".into() };
    for row in suite["lock"]["cases"].as_array().unwrap() {
        let pause = warden_pause::timing(&row["pause"]);
        let decision = decide(row["at"].as_u64().unwrap(),silence,row["locked"]==true,1,Some(&holder),pause);
        assert_eq!(decision.action, row["action"], "{}", row["name"]);
    }
}
