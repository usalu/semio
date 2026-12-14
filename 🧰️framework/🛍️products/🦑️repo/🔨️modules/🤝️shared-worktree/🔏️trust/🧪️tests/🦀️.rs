//! 🧪️ Plays the language-agnostic fixture of the trust rule (`🧫️fixtures/🔣️.json`) against the Rust twin; the TypeScript and Python twins play the same file.

use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn a_path_a_sweep_found_different_is_drift_only_when_old_in_scope_and_without_case_twin() {
    for item in fixture()["drift"].as_array().unwrap() {
        let age = item["ageMs"].as_u64();
        assert_eq!(drift_verdict(item["path"].as_str().unwrap(), age, item["hot"].as_bool().unwrap(), item["caseTwin"].as_bool().unwrap()), item["expected"].as_str().unwrap(), "{item}");
    }
}

#[test]
fn every_path_is_in_or_out_of_scope_as_declared() {
    for item in fixture()["scopes"].as_array().unwrap() { assert_eq!(source_path(item["path"].as_str().unwrap()), item["inScope"].as_bool().unwrap(), "{item}"); }
}

#[test]
fn every_failure_key_is_classified_as_declared() {
    let failures = fixture()["failures"].clone();
    assert!(failures.as_array().unwrap().len() > 30);
    for item in failures.as_array().unwrap() {
        let expected = match item["class"].as_str().unwrap() { "manifest" => Class::Manifest, "wait" => Class::Wait, _ => Class::Neutral };
        assert_eq!(classify_failure(item["key"].as_str().unwrap()), expected, "{}", item["name"]);
    }
}

#[test]
fn every_health_file_gets_its_tier() {
    for item in fixture()["tiers"].as_array().unwrap() {
        let health = &item["health"];
        let facts = Health { wall_ms: health["wallMs"].as_u64().unwrap(), pid: health["pid"].as_u64().unwrap(), store_ok: health["store"] == "ok", trust: health.get("trust").and_then(Trust::from_value) };
        let alive = item["alive"].as_bool().unwrap();
        assert_eq!(decide(&facts, item["now"].as_u64().unwrap(), &|_| alive, &POLICY).name(), item["expected"].as_str().unwrap(), "{}", item["name"]);
    }
}

#[test]
fn every_tracker_sequence_yields_the_declared_statement_and_tier() {
    for item in fixture()["trackers"].as_array().unwrap() {
        let mut tracker = Tracker::new();
        for (index, step) in item["steps"].as_array().unwrap().iter().enumerate() {
            let now = step["at"].as_u64().unwrap();
            let label = format!("{} #{index}", item["name"]);
            match step["do"].as_str().unwrap() {
                "failure" => { tracker.failure(step["key"].as_str().unwrap(), now); }
                "resolved" => tracker.resolved(step["key"].as_str().unwrap()),
                "lost" => tracker.lost(step["kind"].as_str().unwrap(), now),
                "verified" => tracker.verified(Part::parse(step["part"].as_str().unwrap()).unwrap(), step["startedMs"].as_u64().unwrap()),
                _ => {
                    assert_eq!(tracker.record().to_value(), step["trust"], "{label}");
                    let health = Health { wall_ms: now, pid: 1, store_ok: true, trust: Some(tracker.record()) };
                    assert_eq!(decide(&health, now, &|_| true, &POLICY).name(), step["tier"].as_str().unwrap(), "{label}");
                }
            }
        }
    }
}

#[test]
fn lifetime_counters_of_neutral_failures_do_not_lose_trust() {
    let mut tracker = Tracker::new();
    tracker.verified(Part::File, 1000);
    tracker.verified(Part::Directory, 1000);
    for index in 0..1000 { tracker.failure("blocked:objects:pack-incomplete", 5000); tracker.failure(&format!("refused:.🧬semio/🦑️repo/🎫️tickets/a/{index}.md:ticket-boundary"), 5000); tracker.failure("attest:x", 5000); }
    let health = |tracker: &Tracker| Health { wall_ms: 5000, pid: 1, store_ok: true, trust: Some(tracker.record()) };
    assert_eq!(decide(&health(&tracker), 5000, &|_| true, &POLICY), Tier::Trusted);
    tracker.failure("blocked:src/a.rs:EACCES", 5000);
    assert_eq!(decide(&health(&tracker), 5000, &|_| true, &POLICY), Tier::Verify);
}
