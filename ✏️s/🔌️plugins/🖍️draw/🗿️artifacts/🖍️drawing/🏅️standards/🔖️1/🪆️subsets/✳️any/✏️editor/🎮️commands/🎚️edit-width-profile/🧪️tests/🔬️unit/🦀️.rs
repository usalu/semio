//! 🧪️ The width edit planner against the shared cases.
use super::*;
use serde_json::Value;

fn stops(value: &Value) -> Vec<WidthStop> { value.as_array().unwrap().iter().map(|stop| WidthStop { at: stop[0].as_f64().unwrap(), left: stop[1].as_f64().unwrap(), right: stop[2].as_f64().unwrap() }).collect() }

#[test]
fn edits_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let edit = &row["edit"];
        let result = plan_width_edit(&stops(&row["stops"]), edit["kind"].as_str().unwrap(), edit["index"].as_u64().map(|index| index as usize), edit["at"].as_f64(), edit["left"].as_f64(), edit["right"].as_f64());
        if let Some(error) = row["error"].as_str() { assert_eq!(result, Err(error), "{row}"); continue; }
        let (own, expected) = (result.unwrap(), stops(&row["result"]));
        assert_eq!(own.len(), expected.len(), "{row}");
        for (a, b) in own.iter().zip(&expected) { assert!((a.at - b.at).abs() < 1e-9 && (a.left - b.left).abs() < 1e-9 && (a.right - b.right).abs() < 1e-9, "{row}: {own:?}"); }
    }
}
