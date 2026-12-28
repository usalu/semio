//! 🧪️ The eyedropper window against its fixture.
use super::*;

#[test]
fn every_window_averages_as_the_fixture_states() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let image = &fixture["images"][case["image"].as_str().unwrap()];
        let pixels: Vec<u8> = serde_json::from_value(image["pixels"].clone()).unwrap();
        let (width, height) = (image["width"].as_u64().unwrap() as u32, image["height"].as_u64().unwrap() as u32);
        let found = average(&pixels, width, height, case["x"].as_f64().unwrap(), case["y"].as_f64().unwrap(), case["size"].as_u64().unwrap() as u32);
        let expected: Option<[u8; 4]> = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(found, expected, "{case}");
    }
}

#[test]
fn coverage_is_the_rounded_mean_of_the_window() {
    let pixels = [0, 0, 0, 255, 0, 0, 0, 0];
    assert_eq!(coverage(&pixels, 2, 1, 0.0, 0.0, 3, |pixel| pixel[3]), Some(128));
    assert_eq!(coverage(&pixels, 2, 1, 2.0, 0.0, 1, |pixel| pixel[3]), None);
}
