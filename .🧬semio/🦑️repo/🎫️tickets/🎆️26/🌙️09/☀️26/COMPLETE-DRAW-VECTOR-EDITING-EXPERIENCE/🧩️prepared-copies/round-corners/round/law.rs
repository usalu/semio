//! 🧪️ The corners the command chooses and their rounded kinds against the shared cases.
use super::*;
use semio_framework_test_fixtures::fixture_text;

fn square() -> DrawingSnapshot {
    let identity = semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("square".to_string().into()).expect("nonempty authored identity");
    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity, "square");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id = "square".into();
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../🧬️schema/🧮️geometry/🔘️corner-rounding/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let DrawingLayerNode::Path(body) = &mut layer else { unreachable!() };
    body.segments = serde_json::from_value::<Vec<PathSegment>>(law["paths"]["square"].clone()).unwrap().into_iter().collect();
    DrawingSnapshot { layers: vec![layer].into(), ..Default::default() }
}

#[test]
fn selected_nodes_or_every_corner_become_plain_geometry() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../🧬️schema/🧮️geometry/🔘️corner-rounding/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let document = square();
    for row in law["command"].as_array().unwrap() {
        let points = serde_json::from_value::<Vec<usize>>(row["anchors"].clone()).unwrap().into_iter()
            .map(|index| semio_s_artifact_draw_drawing_editor_interaction::points::point_id("square", "", index, PathPoint::Anchor)).collect::<Vec<_>>();
        let mut targets = gather(&document, &["square".to_string()], row["radius"].as_f64().unwrap(), &points).unwrap();
        let Some((_, Step::Simplify(mut job))) = targets.pop() else { panic!("expected one layer") };
        assert!(job.advance());
        let kinds = job.segments.iter().map(|segment| match segment { PathSegment::Move { .. } => 'M', PathSegment::Line { .. } => 'L', PathSegment::Quad { .. } => 'Q', PathSegment::Cubic { .. } => 'C', PathSegment::Arc { .. } => 'A', PathSegment::Close => 'Z' }).collect::<String>();
        assert_eq!(kinds, row["kinds"].as_str().unwrap(), "{}", row["name"]);
    }
    assert!(gather(&document, &["square".to_string()], 0.0, &[]).is_err());
}
