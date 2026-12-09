//! 🌱️ Native decisions against the shared Python growth fixture.
use super::*;

fn corpus() -> (Value, Value) {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🌱️upgrade-grow/🧫️fixtures/🔣️.json")).unwrap();
    let base: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut policy = base["policy"].clone();
    policy["memory"]["maximumQuiet"] = fixture["policy"]["maximumQuiet"].clone();
    (policy, fixture)
}

/// 🧹️ The decision without its `trace`, which has its own vectors: the Python oracle of these worlds decides the verdict, the reason and the megabytes.
fn bare(mut value: Value) -> Value {
    for row in value["decisions"].as_array_mut().into_iter().flatten() {
        row.as_object_mut().map(|object| object.remove("trace"));
    }
    value
}

#[test]
fn growth_worlds_match_python_oracle() {
    let (policy, fixture) = corpus();
    let worlds = fixture["worlds"].as_array().unwrap();
    assert_eq!(worlds.len(), 300);
    for world in worlds {
        let measured = evaluate(
            &policy, &world["host"], world["ledger"].as_array().unwrap(),
            world["queue"].as_array().unwrap(), world["nowMs"].as_f64().unwrap(), &|| false,
        );
        assert_eq!(measured.map(bare).as_ref(), Some(&world["expect"]), "{}", world["name"]);
    }
}

#[test]
fn growth_hysteresis_matches_python_oracle() {
    let (_, fixture) = corpus();
    let sequences = fixture["settle"].as_array().unwrap();
    assert_eq!(sequences.len(), 80);
    for sequence in sequences {
        let mut previous = None;
        let decisions = sequence["decisions"].as_array().unwrap();
        let outcomes = sequence["expect"].as_array().unwrap();
        for (decision, expected) in decisions.iter().zip(outcomes) {
            let jobs = (decision["verdict"] == "admit").then(|| decision["jobs"].as_u64().unwrap());
            let (next, settled) = grow::settle(previous, jobs);
            assert_eq!(json!({
                "next": next.map(|state| json!({"attempts": state.attempts, "jobs": state.jobs})),
                "jobs": settled,
            }), *expected, "{}", sequence["name"]);
            previous = next;
        }
    }
}

#[test]
fn growth_projection_compares_all_simulated_waiters() {
    let (policy, fixture) = corpus();
    for world in fixture["worlds"].as_array().unwrap() {
        let host = &world["host"];
        let ledger = world["ledger"].as_array().unwrap();
        let queue = world["queue"].as_array().unwrap();
        let at = world["nowMs"].as_u64().unwrap();
        let full = &queue.iter().find(|row| row["grow"] == true).unwrap()["request"];
        let expected = world["expect"]["decisions"].as_array().unwrap().iter().find(|row| row["id"] == full["id"]).unwrap();
        let held = ledger.iter().find(|row| row["id"] == full["id"]).unwrap();
        let actual = decide_growth(&policy, host, ledger, queue, full, at, None, &|| false);
        if expected["verdict"] == "wait" {
            let prior = GrowthWindow { attempts: 1, jobs: full["preferredJobs"].as_u64().unwrap() };
            assert_eq!(actual, Some(GrowthStep::Waiting(None)), "{}", world["name"]);
            assert_eq!(decide_growth(&policy, host, ledger, queue, full, at, Some(prior), &|| false), actual);
            continue;
        }
        let jobs = expected["jobs"].as_u64().unwrap();
        assert_eq!(actual, Some(GrowthStep::Waiting(Some(GrowthWindow { attempts: 1, jobs }))), "{}", world["name"]);
        let agreed_jobs = held["jobs"].as_u64().unwrap() + 1;
        let prior = GrowthWindow { attempts: 1, jobs: agreed_jobs };
        let narrowed = decide_growth(&policy, host, ledger, queue, full, at, Some(prior), &|| false);
        let floor = world["expect"]["floorMegabytes"].as_u64().unwrap();
        let cap = host["totalMegabytes"].as_u64().unwrap() - floor;
        let asked = full["fixedMegabytes"].as_u64().unwrap() + agreed_jobs * full["perJobMegabytes"].as_u64().unwrap();
        let reserved = held["reservedMegabytes"].as_u64().unwrap().max(asked.min(cap));
        let cpu = agreed_jobs * full["cpuPerJob"].as_u64().unwrap();
        assert_eq!(narrowed, Some(GrowthStep::Ready(Growth {
            jobs: agreed_jobs, cpu, floor_megabytes: floor, reserved_megabytes: reserved, at_ms: at,
        })), "{}", world["name"]);
    }
}

#[test]
fn growth_publishes_neither_an_unchecked_grant_nor_a_shrinking_reservation() {
    let (policy, _) = corpus();
    let host = json!({"totalMegabytes": 8192});
    let full = json!({"id":"growtest123", "preferredJobs": 6, "fixedMegabytes": 1000, "perJobMegabytes": 1000, "cpuPerJob": 2});
    let held = json!({"id":"growtest123", "jobs": 1, "reservedMegabytes": 2000, "quiet": true});
    let original = [held.clone()];
    assert_eq!(decide_growth(&policy, &host, &original, &[], &full, 200, None, &|| false), Some(GrowthStep::Ineligible));
    assert_eq!(decide_growth(&policy, &host, &original, &[], &full, 200, None, &|| true), None);
    assert_eq!(decide_growth(&policy, &host, &[], &[], &full, 200, None, &|| false), None);
    assert_eq!(decide_growth(&policy, &host, &[held.clone(), held.clone()], &[], &full, 200, None, &|| false), None);

    let projected = grow::project(&full, &host, &held, 5, 3000, 200).unwrap();
    assert_eq!(projected, Growth { jobs: 5, cpu: 10, reserved_megabytes: 5192, floor_megabytes: 3000, at_ms: 200 });
    let large = json!({"reservedMegabytes": 7200});
    assert_eq!(grow::project(&full, &host, &large, 5, 3000, 200).unwrap().reserved_megabytes, 7200);
}
