//! 🚦️ The Rust evaluator admits the heavy request of the starvation scenario at the second the independent Python oracle names: past the shipped aging time the stream is no longer blocked by a stuck head, past the head of the line time the head holds the line and the stream drains behind it; without a head of the line the same stream starves it.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
use semio_framework_capacity_decision::evaluate;
use serde_json::{json, Value};
use std::process::Command;

const ORIGIN: f64 = 1_000_000.;

fn oracle() -> Value {
    let script = format!("{}/../../../🧪️tests/🚦️starvation/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let done = Command::new("python3").args(["-I", &script]).output().expect("python3");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn policy(fixture: &Value, head_of_line: bool) -> Value {
    let base: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut policy = base["policy"].clone();
    for (key, value) in fixture["memory"].as_object().unwrap() { policy["memory"][key] = value.clone(); }
    if head_of_line { policy["wait"]["headOfLineMilliseconds"] = json!(fixture["headOfLineSeconds"].as_f64().unwrap() * 1000.); }
    policy
}

fn grant(id: &str, session: &str, megabytes: f64) -> Value {
    json!({"id": id, "operation": "command", "jobs": 1, "cpu": 1, "reservedMegabytes": megabytes, "admittedAtMs": ORIGIN - 3_600_000., "observedMegabytes": megabytes, "pid": 1, "startMs": 1, "bootAtMs": 0, "session": session})
}

fn request(id: &str, megabytes: f64) -> Value {
    json!({"id": id, "operation": "command", "priority": "batch", "minimumJobs": 1, "preferredJobs": 1, "fixedMegabytes": megabytes, "perJobMegabytes": 0, "cpuPerJob": 1})
}

fn play(fixture: &Value, head_of_line: bool) -> Option<u64> {
    let (heavy, light) = (&fixture["heavy"], &fixture["light"]);
    let policy = policy(fixture, head_of_line);
    let mut ledger: Vec<Value> = vec![grant("held", heavy["session"].as_str().unwrap(), heavy["heldMegabytes"].as_f64().unwrap())];
    let mut ends: Vec<(String, f64)> = Vec::new();
    for (at, end) in light["initialEndSeconds"].as_array().unwrap().iter().enumerate() {
        let id = format!("seed{at}");
        ledger.push(grant(&id, light["session"].as_str().unwrap(), light["requestMegabytes"].as_f64().unwrap()));
        ends.push((id, end.as_f64().unwrap()));
    }
    let mut queue: Vec<Value> = vec![json!({"request": request("big", heavy["bigMegabytes"].as_f64().unwrap()), "arrivedAtMs": ORIGIN, "pid": 1, "startMs": 1, "session": heavy["session"]})];
    let mut arrivals = 0;
    let (horizon, step) = (fixture["horizonSeconds"].as_u64().unwrap(), fixture["stepSeconds"].as_u64().unwrap() as usize);
    for second in (0..horizon).step_by(step) {
        let now = ORIGIN + second as f64 * 1000.;
        ledger.retain(|row| !ends.iter().any(|(id, end)| row["id"] == id.as_str() && *end <= second as f64));
        let first = light["firstArrivalSecond"].as_u64().unwrap();
        if second >= first && (second - first) % light["arrivalEverySeconds"].as_u64().unwrap() == 0 {
            queue.push(json!({"request": request(&format!("light{arrivals}"), light["requestMegabytes"].as_f64().unwrap()), "arrivedAtMs": now, "pid": 1, "startMs": 1, "session": light["session"]}));
            arrivals += 1;
        }
        let used: f64 = ledger.iter().map(|row| row["reservedMegabytes"].as_f64().unwrap()).sum();
        let host = json!({"version": 1, "atMs": now, "platform": "darwin", "cores": 16, "totalMegabytes": fixture["totalMegabytes"], "availableMegabytes": fixture["totalMegabytes"].as_f64().unwrap() - fixture["foreignMegabytes"].as_f64().unwrap() - used,
            "pressure": "normal", "swapUsedMegabytes": 0, "swapOutMegabytesPerSecond": 0, "load": 0, "openFiles": 1000, "openFilesMaximum": 245760,"attachedImages": null});
        let evaluation = evaluate(&policy, &host, &ledger, &queue, now, &|| false).expect("evaluation");
        let admitted: Vec<(String, f64)> = evaluation["decisions"].as_array().unwrap().iter().filter(|row| row["verdict"] == "admit")
            .map(|row| (row["id"].as_str().unwrap().to_owned(), row["reservedMegabytes"].as_f64().unwrap())).collect();
        for (id, megabytes) in &admitted {
            if id == "big" { return Some(second); }
            let session = queue.iter().find(|waiter| waiter["request"]["id"] == id.as_str()).unwrap()["session"].as_str().unwrap().to_owned();
            ledger.push(grant(id, &session, *megabytes));
            ends.push((id.clone(), second as f64 + light["runSeconds"].as_f64().unwrap()));
        }
        queue.retain(|waiter| !admitted.iter().any(|(id, _)| waiter["request"]["id"] == id.as_str()));
    }
    None
}

#[test]
fn the_rust_evaluator_admits_the_heavy_request_when_the_oracle_says_and_starves_it_without_a_head_of_the_line() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected = oracle();
    assert_eq!(play(&fixture, true), expected["admittedAtSecond"].as_u64());
    assert!(expected["admittedAtSecond"].as_u64().unwrap() <= fixture["headOfLineSeconds"].as_u64().unwrap() + fixture["light"]["runSeconds"].as_u64().unwrap() + fixture["stepSeconds"].as_u64().unwrap());
    assert_eq!(play(&fixture, false), None);
    assert!(expected["withoutHeadOfLineAdmittedAtSecond"].is_null());
}
