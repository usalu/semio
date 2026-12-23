//! 🧪️ Panel arithmetic, reference matrices and options against the shared cases.
use super::*;

fn cases() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎚️transform-panel/🔣️.json")).unwrap()
}

fn close(left: f64, right: f64) -> bool { (left - right).abs() < 1e-9 }

#[test]
fn expressions_match_shared_cases() {
    for row in cases()["expressions"].as_array().unwrap() {
        let value = evaluate(row["source"].as_str().unwrap(), row["current"].as_f64().unwrap(), row["unit"].as_str());
        match row["value"].as_f64() {
            Some(expected) => assert!(value.is_some_and(|value| close(value, expected)), "{row}: {value:?}"),
            None => assert_eq!(value, None, "{row}"),
        }
    }
}

#[test]
fn matrices_match_shared_cases() {
    for row in cases()["matrices"].as_array().unwrap() {
        let bounds: [f64; 4] = serde_json::from_value(row["bounds"].clone()).unwrap();
        let expected: Option<[f64; 6]> = serde_json::from_value(row["matrix"].clone()).unwrap();
        let matrix = panel_matrix(row["field"].as_str().unwrap(), bounds, row["reference"].as_u64().unwrap() as u8, row["lock"].as_bool().unwrap(), row["value"].as_f64().unwrap());
        assert_eq!(matrix.is_some(), expected.is_some(), "{row}");
        if let (Some(matrix), Some(expected)) = (matrix, expected) { assert!(matrix.iter().zip(expected).all(|(left, right)| close(*left, right)), "{row}: {matrix:?}"); }
    }
}

#[test]
fn options_round_trip_through_their_ids() {
    for row in cases()["options"].as_array().unwrap() {
        let ids: Vec<String> = serde_json::from_value(row["ids"].clone()).unwrap();
        let options = panel_options(ids.iter().map(String::as_str));
        assert_eq!(u64::from(options.reference), row["options"]["reference"].as_u64().unwrap(), "{row}");
        assert_eq!(options.lock, row["options"]["lock"].as_bool().unwrap(), "{row}");
        assert_eq!(options.unit, row["options"]["unit"].as_str().unwrap(), "{row}");
        assert_eq!([options.small, options.large], [row["options"]["small"].as_f64().unwrap(), row["options"]["large"].as_f64().unwrap()], "{row}");
        assert_eq!(panel_options(option_ids(&options).iter().map(String::as_str)), options, "{row}");
    }
}
