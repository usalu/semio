//! ⏲️ A request that waits on a long-lived service is refused at the service limit, however often memory comes back for a moment: the 8 h incident of 2026-12-15 replayed through the real selection and wait bound in simulated time, equal to the independent Python model.
//! @see ../../../../🧪️tests/⏲️service-held/🟦️.ts
use super::unfittable::{cargo_prepared, owner};
use super::*;
use semio_framework_capacity_ledger::Roster;

fn model() -> Value { serde_json::from_str(include_str!("../../../🧪️tests/⏲️service-held/🧫️fixtures/🔣️.json")).unwrap() }
fn answers() -> Value { serde_json::from_str(include_str!("../../../🧪️tests/⏲️service-held/expected.json")).unwrap() }

fn foreign(spec: &Value, second: u64) -> u64 {
    let mut value = spec["baseMegabytes"].as_u64().unwrap();
    let peaks = &spec["peaks"];
    if let (Some(first), Some(every), Some(length)) = (peaks["firstSecond"].as_u64(), peaks["everySeconds"].as_u64(), peaks["lengthSeconds"].as_u64()) {
        if second >= first && (second - first) % every < length { value = peaks["megabytes"].as_u64().unwrap(); }
    }
    if spec["settle"]["fromSecond"].as_u64().is_some_and(|from| second >= from) { value = spec["settle"]["megabytes"].as_u64().unwrap(); }
    value
}

struct Played { refused: Option<(u64, String)>, admitted: Option<u64>, lines: Vec<(String, String)> }

fn play(gate: &GatePolicy, policy: &Policy, scenario: &Value) -> Played {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🚫️unfittable-request/🧫️fixtures/🔣️.json")).unwrap();
    let (origin, total) = (1_000_000_000u64, scenario["totalMegabytes"].as_u64().unwrap());
    let prepared = cargo_prepared(&fixture, policy);
    let root = std::env::temp_dir();
    let pending = Pending::new(&root, &prepared, owner(origin), None).unwrap();
    let document = gate.plan.document();
    let (mut bound, mut played) = (bound::Bound::default(), Played { refused: None, admitted: None, lines: vec![] });
    for second in (0..scenario["horizonSeconds"].as_u64().unwrap()).step_by(scenario["tickSeconds"].as_u64().unwrap() as usize) {
        let now = origin + second * 1000;
        let grants: Vec<Value> = scenario["grants"].as_array().unwrap().iter()
            .filter(|row| row["fromSecond"].as_u64().unwrap() <= second && row["toSecond"].as_u64().is_none_or(|to| second < to))
            .map(|row| json!({"revision":1,"id":row["id"],"operation":row["operation"],"label":row["label"],"jobs":1,"cpu":1,"reservedMegabytes":row["reservedMegabytes"],
                "retainReservation":true,"priority":"interactive","observedMegabytes":row["observedMegabytes"],"admittedAtMs":now - 3_600_000,"pid":321,"startMs":1000,"bootAtMs":100_000})).collect();
        let used: u64 = grants.iter().map(|row| row["observedMegabytes"].as_u64().unwrap()).sum();
        let host = json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":total,"availableMegabytes":total - foreign(&scenario["foreign"], second) - used,"pressure":"normal",
            "swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":100,"openFilesMaximum":250000,"attachedImages":null});
        let roster = Roster { grants, waiters: vec![pending.waiter.clone()] };
        let judged = match policy::pick(gate, &pending, &host, &roster, now, &|| false).unwrap() {
            policy::Choice::Admit { .. } => { played.admitted = Some(second); return played; }
            policy::Choice::Wait(_) => { bound.clear(document, now); continue; }
            policy::Choice::Unreachable { capacity, facts, services } => bound.judge(document, "cargo", capacity, Some(facts), services, now),
            policy::Choice::Held { capacity, services } => bound.judge(document, "cargo", capacity, None, Some(services), now),
        };
        match judged {
            Err(Error::Refused(text)) => { played.refused = Some((second, text)); return played; }
            Err(other) => panic!("{other:?}"),
            Ok(Wait::Capacity(capacity)) => if let Some(facts) = &capacity.facts { played.lines.push((facts.line("en", &capacity.reason), facts.line("de", &capacity.reason))); },
            Ok(other) => panic!("{other:?}"),
        }
    }
    played
}

fn setup_with(limit: Option<u64>) -> (GatePolicy, Policy) {
    let (_, policy) = setup();
    let mut document = policy.document().clone();
    match limit {
        Some(limit) => document["wait"]["serviceHeldMilliseconds"] = limit.into(),
        None => { document["wait"].as_object_mut().unwrap().remove("serviceHeldMilliseconds"); }
    }
    (GatePolicy::from_policy(Policy::from_document(document.clone()).unwrap()).unwrap(), Policy::from_document(document).unwrap())
}

#[test]
fn the_incident_is_refused_at_the_service_limit_while_the_old_rule_waits_eight_hours() {
    let (scenarios, answers) = (model(), answers());
    let scenario = scenarios["scenarios"].as_array().unwrap().iter().find(|row| row["name"] == "incident").unwrap();
    let (gate, policy) = setup_with(None);
    let old = play(&gate, &policy, scenario);
    let expected = &answers["scenarios"]["incident"];
    assert_eq!(old.refused.as_ref().map(|row| row.0), expected["legacy"]["refusedAtSecond"].as_u64(), "without the service limit only the old unreachable rule ends the wait");
    assert!(old.refused.unwrap().0 > 8 * 3600 - 60);
    let (gate, policy) = setup_with(Some(1_800_000));
    let bounded = play(&gate, &policy, scenario);
    let (second, text) = bounded.refused.expect("the service limit refuses");
    assert_eq!(Some(second), expected["bounded"]["refusedAtSecond"].as_u64());
    let (english, german) = text.split_once(" / ").unwrap();
    assert!(english.contains("long-running services hold 1500 MB") && english.contains("dev server (running, 1 job(s), 1500 MB)") && english.contains("cargo needs at least 2112 MB"), "{english}");
    assert!(german.contains("langlaufende Dienste belegen 1500 MB") && german.contains("dev server (läuft, 1 Job(s), 1500 MB)"), "{german}");
    let (english, german) = bounded.lines.last().unwrap();
    assert!(english.contains("long-running services hold 1500 MB and do not end soon (dev server (running, 1 job(s), 1500 MB))") && english.contains("this wait ends in"), "{english}");
    assert!(german.contains("langlaufende Dienste belegen 1500 MB und enden nicht bald (dev server (läuft, 1 Job(s), 1500 MB))") && german.contains("endet dieses Warten in"), "{german}");
}

#[test]
fn every_scenario_ends_where_the_oracle_says_through_the_real_selection() {
    let (scenarios, answers) = (model(), answers());
    let (gate, policy) = setup_with(Some(1_800_000));
    for scenario in scenarios["scenarios"].as_array().unwrap().iter().filter(|row| row["name"] != "incident") {
        let name = scenario["name"].as_str().unwrap();
        let played = play(&gate, &policy, scenario);
        let expected = &answers["scenarios"][name]["bounded"];
        assert_eq!(played.admitted, expected["admittedAtSecond"].as_u64(), "{name}");
        assert_eq!(played.refused.as_ref().map(|row| row.0), expected["refusedAtSecond"].as_u64(), "{name}");
        if expected["rule"] == "unreachable" { assert!(played.refused.unwrap().1.contains("even if every run of ours ended"), "{name}: the fast refusal stays"); }
    }
}
