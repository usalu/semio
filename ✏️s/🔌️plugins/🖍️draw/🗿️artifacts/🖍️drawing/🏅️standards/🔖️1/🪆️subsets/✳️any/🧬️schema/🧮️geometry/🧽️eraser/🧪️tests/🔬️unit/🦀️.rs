use super::*;
use semio_framework_test_fixtures::fixture_text;

fn numbers(segments: &serde_json::Value) -> Vec<f64> {
    segments.as_array().unwrap().iter().flat_map(|segment| ["ctrl", "ctrl1", "ctrl2", "to"].iter().filter_map(|key| segment.get(key)).flat_map(|point| point.as_array().unwrap().iter().map(|value| value.as_f64().unwrap()))).collect()
}

#[test]
fn neutral_trails_cut_the_fixture_pieces() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🧽️eraser/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let segments: Vec<PathSegment> = serde_json::from_value(case["segments"].clone()).unwrap();
        let trail: Vec<[f64; 2]> = serde_json::from_value(case["trail"].clone()).unwrap();
        let erased = erase_contours(&segments, &trail, case["radius"].as_f64().unwrap());
        if case["expected"].is_null() {
            assert!(erased.is_none(), "{name}");
            continue;
        }
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&erased.expect(name))).unwrap();
        let kinds = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|segment| segment["kind"].clone()).collect::<Vec<_>>();
        assert_eq!(kinds(&actual), kinds(&case["expected"]), "{name}");
        numbers(&actual).iter().zip(numbers(&case["expected"])).for_each(|(a, b)| assert!((a - b).abs() < 1e-6, "{name}: {a} {b}"));
    }
}
