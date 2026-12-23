use super::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn document_swatch_fixtures() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🎨️fill/🖍️swatches/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let layers: Vec<DrawingLayerNode> = serde_json::from_value(case["layers"].clone()).unwrap();
        let expected: Vec<String> = serde_json::from_value(case["swatches"].clone()).unwrap();
        assert_eq!(document_swatches(&layers.into_iter().collect()), expected, "{}", case["name"]);
    }
}
