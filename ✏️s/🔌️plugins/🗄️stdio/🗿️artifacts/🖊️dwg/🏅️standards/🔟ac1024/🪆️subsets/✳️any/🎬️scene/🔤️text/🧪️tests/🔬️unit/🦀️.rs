use super::*;

#[test]
fn true_colour_codes_are_decimal_bgr() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures");
    for case in fixtures["trueColors"].as_array().expect("cases") {
        let lines = mtext_lines(case["value"].as_str().expect("value"), 1.0);
        let rgb: Vec<u8> = case["rgb"].as_array().expect("rgb").iter().map(|value| value.as_u64().expect("channel") as u8).collect();
        assert_eq!(lines[0][0].color, Some(Paint::rgb([rgb[0], rgb[1], rgb[2]]).color), "{case}");
    }
}
