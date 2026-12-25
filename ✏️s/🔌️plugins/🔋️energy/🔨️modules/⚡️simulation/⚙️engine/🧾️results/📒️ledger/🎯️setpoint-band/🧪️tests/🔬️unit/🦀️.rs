use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("setpoint fixture")
}

#[test]
fn hours_outside_the_band_match_the_sqlite_count() {
    for case in law()["series"].as_array().expect("series") {
        let (base, step) = (case["airC"]["base"].as_f64().expect("base"), case["airC"]["step"].as_f64().expect("step"));
        let mut counted = [0u64; 2];
        for hour in 0..case["hours"].as_u64().expect("hours") {
            let misses = setpoint_misses(base + step * hour as f64, case["heatingSetpointC"].as_f64(), case["coolingSetpointC"].as_f64());
            for (total, missed) in counted.iter_mut().zip(misses) {
                *total += u64::from(missed);
            }
        }
        assert_eq!(counted, [case["belowHeatingSetpointHours"].as_u64().expect("below"), case["aboveCoolingSetpointHours"].as_u64().expect("above")], "{}", case["name"]);
    }
}

#[test]
fn every_text_has_english_and_german() {
    assert!(SETPOINT_TEXTS.iter().all(|(key, english, german)| !key.is_empty() && !english.is_empty() && !german.is_empty()));
}
