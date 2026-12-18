use super::*;
use serde_json::Value;

fn cases() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn floor_is_the_volume_share_between_the_minimum_and_the_maximum() {
    for row in cases()["floor"].as_array().unwrap() {
        let got = host_floor_bytes(row["volumeBytes"].as_u64().unwrap(), row["minimumBytes"].as_u64().unwrap(), row["volumePercent"].as_u64().unwrap(), row["maximumBytes"].as_u64().unwrap());
        assert_eq!(got, row["expected"].as_u64().unwrap(), "{row}");
    }
}

#[test]
fn admission_judges_the_floor_before_the_budget() {
    for row in cases()["admission"].as_array().unwrap() {
        let field = |name: &str| row[name].as_u64().unwrap();
        let got = admission(field("budgetBytes"), field("meteredBytes"), field("incomingBytes"), field("freeBytes"), field("floorBytes"));
        assert_eq!(got, row["expected"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn relief_reclaims_and_retries_only_a_full_disk() {
    for row in cases()["relief"].as_array().unwrap() {
        let got = relief_step(row["attempt"].as_u64().unwrap(), row["reliefAttempts"].as_u64().unwrap(), row["outcome"].as_str().unwrap(), row["freedBytes"].as_u64().unwrap());
        assert_eq!(got, row["expected"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn lanes_are_admitted_within_count_and_bytes() {
    for row in cases()["lanes"].as_array().unwrap() {
        let field = |name: &str| row[name].as_u64().unwrap();
        let got = lane_admission(field("lanes"), field("accountedBytes"), field("maximumLanes"), field("maximumBytes"), field("captureBytes"));
        assert_eq!(got, row["expected"].as_str().unwrap(), "{row}");
    }
}
