//! 🧪️ Scale sets, file names and pixel sizes against the shared cases.
use super::*;

#[test]
fn scale_sets_names_and_sizes_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for row in fixture["parse"].as_array().unwrap() {
        let parsed = parse_scales(&text(&row["text"]));
        match row["refusal"].as_str() {
            Some(refusal) => assert_eq!(format!("{:?}", parsed.unwrap_err()).to_lowercase(), refusal.to_lowercase(), "{row}"),
            None => assert_eq!(parsed.unwrap(), row["scales"].as_array().unwrap().iter().map(number).collect::<Vec<_>>(), "{row}"),
        }
    }
    for row in fixture["names"].as_array().unwrap() {
        assert_eq!(scaled_file_name(&text(&row["stem"]), number(&row["scale"]), &text(&row["extension"])), text(&row["name"]));
    }
    for row in fixture["sizes"].as_array().unwrap() {
        let size = scaled_pixel_size(number(&row["width"]), number(&row["height"]), number(&row["scale"]), row["maximum"].as_u64().unwrap());
        assert_eq!(serde_json::json!(size), row["size"], "{row}");
    }
}
