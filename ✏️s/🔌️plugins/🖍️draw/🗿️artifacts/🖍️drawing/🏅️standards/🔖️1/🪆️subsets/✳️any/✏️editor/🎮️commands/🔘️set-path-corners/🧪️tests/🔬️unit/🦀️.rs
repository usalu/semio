//! 🧪️ The corner planner against the shared cases.
use super::*;
use serde_json::Value;

fn corners(value: &Value) -> Vec<Corner> { value.as_array().unwrap().iter().map(|row| Corner { index: row[0].as_u64().unwrap() as usize, radius: row[1].as_f64().unwrap() }).collect() }

#[test]
fn plans_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let square: Vec<PathSegment> = serde_json::from_value(fixture["square"].clone()).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let result = plan_path_corners(&square, &corners(&row["current"]), row["index"].as_u64().map(|index| index as usize), row["radius"].as_f64().unwrap());
        match row["error"].as_str() {
            Some(error) => assert_eq!(result, Err(error), "{row}"),
            None => assert_eq!(result.unwrap(), (!row["result"].is_null()).then(|| corners(&row["result"])), "{row}"),
        }
    }
}
