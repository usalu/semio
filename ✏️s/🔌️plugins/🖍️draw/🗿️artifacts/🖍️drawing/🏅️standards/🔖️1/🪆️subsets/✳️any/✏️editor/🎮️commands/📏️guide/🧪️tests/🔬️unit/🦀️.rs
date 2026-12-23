//! 🧪️ Guide command planning against its neutral cases.
use super::*;

#[test]
fn guide_commands_plan_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let document: DrawingSnapshot = serde_json::from_value(serde_json::json!({ "schema": "drawing.document", "id": "guides", "layers": [], "artboard": fixture["artboard"], "guides": fixture["guides"] })).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap_or_default();
        let value = case["value"].as_f64();
        let axis = case["axis"].as_str();
        let planned = match case["call"].as_str().unwrap() {
            "add" => plan_add(&document, id, axis.unwrap(), value),
            "move" => plan_move(&document, id, axis, value.unwrap()),
            "remove" => plan_remove(&document, id),
            "lock" => plan_lock(&document, id, case["locked"].as_bool()),
            _ => plan_clear(&document),
        };
        match case["fault"].as_str() {
            Some(code) => assert_eq!(planned.err().map(|fault| fault.code.0.to_string()).as_deref(), Some(code), "{}", case["name"]),
            None => assert_eq!(serde_json::to_value(planned.unwrap()).unwrap(), case["events"], "{}", case["name"]),
        }
    }
}
