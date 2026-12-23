use super::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn gradient_handle_fixtures() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🌈️gradient-handles/🔣️.json")).unwrap();
    let point = |value: &serde_json::Value| serde_json::from_value::<[f64; 2]>(value.clone()).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let fill: FillStyle = serde_json::from_value(case["fill"].clone()).unwrap();
        let matrix: [f64; 6] = serde_json::from_value(case["matrix"].clone()).unwrap();
        let tolerance = case["tolerance"].as_f64().unwrap();
        let handles = gradient_handles(&fill, matrix, tolerance).unwrap();
        if !case["handles"].is_null() {
            assert_eq!(handles.start, point(&case["handles"]["start"]), "{name}");
            assert_eq!(handles.end, point(&case["handles"]["end"]), "{name}");
            assert_eq!(handles.stops, serde_json::from_value::<Vec<[f64; 2]>>(case["handles"]["stops"].clone()).unwrap(), "{name}");
        }
        let part = gradient_hit(&handles, point(&case["press"]), tolerance);
        let expected = case["part"]["kind"].as_str().map(|kind| match kind {
            "start" => GradientPart::Start,
            "end" => GradientPart::End,
            "line" => GradientPart::Line,
            _ => GradientPart::Stop(case["part"]["index"].as_u64().unwrap() as usize),
        });
        assert_eq!(part, expected, "{name}");
        let after = part.and_then(|part| gradient_drag(&fill, part, matrix, point(&case["press"]), point(&case["cursor"]), tolerance));
        assert_eq!(after, serde_json::from_value::<Option<FillStyle>>(case["after"].clone()).unwrap(), "{name}");
    }
}
