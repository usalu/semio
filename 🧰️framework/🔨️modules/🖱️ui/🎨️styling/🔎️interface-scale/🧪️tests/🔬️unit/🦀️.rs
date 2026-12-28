//! 🧪️ Steps, clamping, neighbours and root font size against the shared cases.

use super::*;

#[test]
fn the_interface_scale_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let whole = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    assert_eq!(fixture["steps"].as_array().unwrap().iter().map(whole).collect::<Vec<_>>(), INTERFACE_SCALE_STEPS);
    for row in fixture["clamps"].as_array().unwrap() {
        assert_eq!(clamp_interface_scale(number(&row["percent"])), whole(&row["step"]), "{row}");
    }
    for row in fixture["neighbours"].as_array().unwrap() {
        assert_eq!(next_interface_scale(whole(&row["percent"])), whole(&row["next"]), "{row}");
        assert_eq!(previous_interface_scale(whole(&row["percent"])), whole(&row["previous"]), "{row}");
    }
    for row in fixture["roots"].as_array().unwrap() {
        assert!((root_font_size(number(&row["percent"])) - number(&row["pixels"])).abs() < 1e-9, "{row}");
    }
    assert_eq!(clamp_interface_scale(f64::NAN), INTERFACE_SCALE_DEFAULT);
}
