use super::*;
use semio_framework_pack_json::JsonMemberPolicy;

/// 🖼️ Mixed previews retain the authored text layer and its node identity in the shared plane contract.
#[test]
fn drawing_text_plane_matches_language_neutral_contract() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🧪️tests/🔣️.json"), JsonMemberPolicy::Reject).unwrap();
    let expected = &fixture.get("valid").unwrap().as_array().unwrap()[0];
    let layers = expected.get("layers").unwrap().as_array().unwrap().clone();
    assert_eq!(drawing_plane("label-1", "node-1", layers), Some(expected.clone()));
    assert!(drawing_plane("empty", "node-1", vec![Value::Object(Object::default())]).is_none());
}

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

/// 🏹️ Curved drawing wires pass through the independently verified arc midpoints.
#[test]
fn drawing_arc_wires_follow_svg_geometry() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/arc.json"), JsonMemberPolicy::Reject).unwrap();
    for row in fixture.get("rows").unwrap().as_array().unwrap() {
        let mut arc = row.as_object().unwrap().clone();
        arc.insert("kind", "arc".into());
        let start: Object = [("kind".into(), "move".into()), ("to".into(), row.get("from").unwrap().clone())].into_iter().collect();
        let layer: Object = [("segments".into(), Value::from(vec![Value::Object(start), Value::Object(arc)]))].into_iter().collect();
        let mesh = drawing_wire_mesh(&[Value::Object(layer)]);
        let expected = point_of(row.get("mid")).unwrap();
        assert!(mesh.edge_positions.chunks_exact(3).any(|p| (p[0] as f64 - expected[0]).abs() < 1e-5 && (p[1] as f64 - expected[1]).abs() < 1e-5), "{:?}", row.get("id"));
    }
}

#[test]
fn streamed_drawing_bounds_match_wire_and_transformed_text_anchor() {
    let fixture = semio_framework_pack_json::parse(include_str!("../\u{1f9eb}\uFE0Ffixtures/bounds-stream.json"), JsonMemberPolicy::Reject).unwrap();
    for row in fixture.get("rows").unwrap().as_array().unwrap() {
        let layers = row.get("layers").unwrap().as_array().unwrap();
        let mut mesh = drawing_wire_mesh(layers);
        for layer in layers {
            if let (Some(x), Some(y)) = (layer.get("x").and_then(Value::as_f64), layer.get("y").and_then(Value::as_f64)) {
                let m: Vec<f64> = layer.get("transform").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
                let [a,b,c,d,e,f]: [f64;6] = m.try_into().unwrap_or([1.0,0.0,0.0,1.0,0.0,0.0]);
                mesh.edge_positions.extend([(a*x+c*y+e) as f32,(b*x+d*y+f) as f32,0.0]);
            }
        }
        let mut old = PreviewMeshBounds::default(); old.include(&mesh);
        let expected = old.finish().map(|(lo,hi)| [lo[0],lo[1],hi[0],hi[1]]);
        assert_eq!(drawing_bounds(layers), expected, "{:?}", row.get("id"));
    }
}

#[test]
fn bezier_fixed_samples_match_neutral_fixture_and_original_order() {
    let fixture = semio_framework_pack_json::parse(include_str!("../\u{1f9eb}\uFE0Ffixtures/bezier-samples.json"), JsonMemberPolicy::Reject).unwrap();
    for row in fixture.get("rows").unwrap().as_array().unwrap() {
        let points: Vec<[f64;2]> = row.get("points").unwrap().as_array().unwrap().iter().map(|value| point_of(Some(value)).unwrap()).collect();
        let t = row.get("t").unwrap().as_f64().unwrap();
        let expected = point_of(row.get("expected")).unwrap();
        assert_eq!(bezier(&points, t), expected);
        for step in 0..=PREVIEW_CURVE_STEPS {
            let t = step as f64 / PREVIEW_CURVE_STEPS as f64;
            let mut reference = points.clone();
            while reference.len() > 1 { reference = reference.windows(2).map(|p| [p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t]).collect(); }
            assert_eq!(bezier(&points, t).map(f64::to_bits), reference[0].map(f64::to_bits));
        }
    }
}
