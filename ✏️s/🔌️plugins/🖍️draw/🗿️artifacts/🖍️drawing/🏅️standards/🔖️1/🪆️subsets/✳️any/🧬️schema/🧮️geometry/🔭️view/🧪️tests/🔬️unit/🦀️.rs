//! 🔭️ Zoom steps and artboard fitting against the neutral view fixture.
use super::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn drawing_view_fixtures() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🧮️geometry/🔭️view/🔣️.json")).unwrap();
    for case in fixture["zoom"].as_array().unwrap() {
        let actual = drawing_zoom(case["zoom"].as_f64().unwrap(), case["operation"].as_str().unwrap());
        match case["expected"].as_f64() {
            Some(expected) => assert!((actual.unwrap() - expected).abs() < 1e-12, "{case}"),
            None => assert_eq!(actual, None, "{case}"),
        }
    }
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for case in fixture["artboard"].as_array().unwrap() {
        let boxes = case["boxes"].as_array().unwrap().iter().map(|row| [number(&row[0]), number(&row[1]), number(&row[2]), number(&row[3])]);
        let expected = (!case["expected"].is_null()).then(|| DrawingArtboardFit { offset: [number(&case["expected"]["offset"][0]), number(&case["expected"]["offset"][1])], size: [number(&case["expected"]["size"][0]), number(&case["expected"]["size"][1])] });
        assert_eq!(drawing_artboard_fit(boxes), expected, "{}", case["name"]);
    }
}
