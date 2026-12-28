//! 🧪️ The stop rows against the shared cases.
use super::*;
use serde_json::Value;

#[test]
fn rows_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let stops: Vec<WidthStop> = row["stops"].as_array().unwrap().iter().map(|stop| WidthStop { at: stop[0].as_f64().unwrap(), left: stop[1].as_f64().unwrap(), right: stop[2].as_f64().unwrap() }).collect();
        let expected: Vec<Vec<(String, f64)>> = serde_json::from_value(row["rows"].clone()).unwrap();
        let own: Vec<Vec<(String, f64)>> = width_profile_rows(&stops).into_iter().map(|fields| fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect()).collect();
        assert_eq!(own, expected, "{row}");
    }
}
