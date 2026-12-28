//! 🧪️ Stroke paint edits against the shared cases.
use super::*;

#[test]
fn stroke_paint_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let stroke: StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
        let edit: FillEdit = serde_json::from_value(row["edit"].clone()).unwrap();
        let result = edit_stroke_paint(&stroke, &edit);
        match row.get("error") {
            Some(error) => assert_eq!(result.err(), error.as_str(), "{}", row["name"]),
            None => assert_eq!(result.unwrap(), serde_json::from_value::<StrokeStyle>(row["after"].clone()).unwrap(), "{}", row["name"]),
        }
    }
}
