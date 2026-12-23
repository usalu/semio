use super::*;
use semio_framework_pack_json::JsonMemberPolicy;

/// 📏️ The wire outline of every shared primitive spans the bounds the independent TypeScript geometry library confirms.
#[test]
fn wire_outline_spans_the_reference_bounds() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../✏️drawing/🧪️tests/🧫️fixtures/🖍️preview-primitives.json"), JsonMemberPolicy::Reject).unwrap();
    for row in fixture.get("rows").unwrap().as_array().unwrap() {
        let layer: Object = [("segments".into(), row.get("segments").unwrap().clone())].into_iter().collect();
        let mut bounds = PreviewMeshBounds::default();
        bounds.include(&drawing_wire_mesh(&[Value::Object(layer)]));
        let (minimum, maximum) = bounds.finish().unwrap();
        let expected: Vec<f64> = row.get("bounds").unwrap().as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        for (actual, expected) in [minimum[0], minimum[1], maximum[0], maximum[1]].into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-5, "{:?}", row.get("id"));
        }
    }
}
