//! 🧪️ Language-neutral scissors, join and closedness cases.
use super::*;
use semio_framework_test_fixtures::fixture_text;

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🪡️contours/🔣️.json")).unwrap()
}

fn read<T: serde::de::DeserializeOwned>(value: &serde_json::Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn scissors_shared_cases() {
    for row in fixture()["cut"].as_array().unwrap() {
        let result = cut(&read::<Vec<PathSegment>>(&row["segments"]), &read::<Vec<usize>>(&row["anchors"]));
        if row["error"] == true { assert!(result.is_err(), "{}", row["name"]); continue; }
        assert_eq!(result.unwrap(), (read(&row["kept"]), read(&row["extra"])), "{}", row["name"]);
    }
}

#[test]
fn join_shared_cases() {
    for row in fixture()["join"].as_array().unwrap() {
        let result = join(&read::<Vec<Vec<PathSegment>>>(&row["paths"]));
        if row["error"] == true { assert!(result.is_err(), "{}", row["name"]); continue; }
        assert_eq!(result.unwrap(), read::<Vec<PathSegment>>(&row["expected"]), "{}", row["name"]);
    }
}

#[test]
fn closedness_shared_cases() {
    let fixture = fixture();
    for row in fixture["closedness"].as_array().unwrap() {
        assert_eq!(closedness(&read::<Vec<PathSegment>>(&row["segments"])).unwrap(), read::<Option<bool>>(&row["expected"]));
    }
}
