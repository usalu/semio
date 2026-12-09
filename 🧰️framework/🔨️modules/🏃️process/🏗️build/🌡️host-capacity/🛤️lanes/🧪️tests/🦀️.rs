use super::*;
use serde_json::Value;

#[test]
fn matches_shared_lane_decisions() {
    let cases: Value = serde_json::from_str(include_str!("decisions.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let policy: Policy = serde_json::from_value(schema["definitions"]["Policy"]["const"].clone()).unwrap();
    for row in cases["cases"].as_array().unwrap() {
        let mut ask = cases["base"].clone();
        for (key, value) in row["change"].as_object().unwrap() {
            ask[key] = value.clone();
        }
        let got = decide(&policy, &serde_json::from_value(ask).unwrap());
        assert_eq!(serde_json::to_value(got).unwrap(), row["expected"], "{row}");
    }
}

#[test]
fn agrees_with_the_independent_python_model() {
    use serde_json::json;
    use std::{io::Write, path::Path, process::{Command, Stdio}};

    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let policy = &schema["definitions"]["Policy"]["const"];
    let parsed: Policy = serde_json::from_value(policy.clone()).unwrap();
    let mut seed = 20261205_u32;
    let mut sample = |limit| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % limit
    };
    let asks: Vec<_> = (0..512).map(|_| json!({
        "phase": (["compile", "link", "final"][sample(3) as usize]), "interactive": sample(3) == 0,
        "needMegabytes": 1 + sample(6000), "wantedMegabytes": 1 + sample(8000),
        "budgetMegabytes": sample(24000), "generalHeldMegabytes": sample(8192),
        "highMemoryHeldMegabytes": sample(4096), "interactiveHeldMegabytes": sample(2048),
        "highMemoryRunning": sample(3), "runningTotal": sample(4),
        "oldestHighMemoryWaitMilliseconds": sample(200000), "waitedMilliseconds": sample(900000),
    })).collect();
    let expected: Vec<_> = asks.iter().map(|ask| {
        serde_json::to_value(decide(&parsed, &serde_json::from_value(ask.clone()).unwrap())).unwrap()
    }).collect();
    let oracle = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🐍️oracle/🐍️.py");
    let mut child = Command::new("repo").args(["--language=en", "tools", "exec", "--light", "python", "--", "-I"])
        .arg(oracle).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(&serde_json::to_vec(&json!({"policy": policy, "asks": asks})).unwrap()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let actual: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn constructs_the_same_request_from_shared_grants_and_waiters() {
    let data: Value = serde_json::from_str(include_str!("../🚪️admission/🧪️tests/ledger.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let policy: Policy = serde_json::from_value(schema["definitions"]["Policy"]["const"].clone()).unwrap();
    fn work(row: &Value) -> Work<'_> {
        Work { id: row["id"].as_str().unwrap(), operation: row["operation"].as_str().unwrap(),
               label: row["label"].as_str(), interactive: row["priority"] == "interactive" }
    }
    let rows = data["rows"].as_array().unwrap().iter().map(|row| Holding {
        work: work(row), held_megabytes: row["held"].as_u64().unwrap(), lent: row["lent"] == true, foreign: row["foreign"] == true,
    });
    let waiters = data["waiters"].as_array().unwrap().iter().map(|row| Waiting {
        work: work(row), arrived_at_ms: row["arrived"].as_u64().unwrap(),
    });
    let request = Request { work: work(&data["request"]), need_megabytes: data["need"].as_u64().unwrap(),
        wanted_megabytes: data["wanted"].as_u64().unwrap(), waited_milliseconds: 0 };
    let ask = request.ask(&policy, rows, waiters, data["now"].as_u64().unwrap(), data["budget"].as_u64().unwrap());
    let expected = &data["expected"];
    assert_eq!(ask.general_held_megabytes, expected["generalHeldMegabytes"].as_u64().unwrap());
    assert_eq!(ask.high_memory_held_megabytes, expected["highMemoryHeldMegabytes"].as_u64().unwrap());
    assert_eq!(ask.interactive_held_megabytes, expected["interactiveHeldMegabytes"].as_u64().unwrap());
    assert_eq!(ask.high_memory_running, expected["highMemoryRunning"].as_u64().unwrap());
    assert_eq!(ask.running_total, expected["runningTotal"].as_u64().unwrap());
    assert_eq!(ask.oldest_high_memory_wait_milliseconds, expected["oldestHighMemoryWaitMilliseconds"].as_u64().unwrap());
    let result = serde_json::to_value(decide(&policy, &ask)).unwrap();
    assert_eq!(result["reason"], expected["reason"]);
    assert_eq!(result["roomMegabytes"], expected["roomMegabytes"]);
}
