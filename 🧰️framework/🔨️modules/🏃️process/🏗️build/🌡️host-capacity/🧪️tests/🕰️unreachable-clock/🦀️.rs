use super::*;
use serde_json::Value;

#[test]
fn the_clock_of_an_unreachable_request_follows_the_shared_scenarios() {
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for scenario in cases["scenarios"].as_array().unwrap() {
        let mut clock = Reach::default();
        for sample in scenario["samples"].as_array().unwrap() {
            let (now, reachable) = (sample[0].as_u64().unwrap(), sample[1] == true);
            clock = clock.step(!reachable, now, &cases["policy"]);
            assert_eq!(clock.since, sample[2].as_u64(), "{} at {now}", scenario["name"]);
        }
    }
}
