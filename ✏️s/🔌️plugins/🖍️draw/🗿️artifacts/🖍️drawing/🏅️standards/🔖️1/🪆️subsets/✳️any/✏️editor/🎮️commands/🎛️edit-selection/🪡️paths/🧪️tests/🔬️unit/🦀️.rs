//! 🧪️ Shared join, compound and scissors cases: one edit, and locked or hidden layers refuse.
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_editor_commands::edit_selection::paths::plan;
use semio_s_artifact_draw_drawing_editor_interaction::points;
use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, snapshot::DrawingSnapshot, DrawingLayerNode, PathSegment};

#[test]
fn path_planner_shared_cases() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎛️edit-selection/🪡️paths/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let layers: Vec<DrawingLayerNode> = serde_json::from_value(case["layers"].clone()).unwrap();
        let document = DrawingSnapshot { layers: layers.into(), ..Default::default() };
        let saved = document.clone();
        let ids: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
        let anchors = case["anchors"].as_array().unwrap().iter().map(|anchor| {
            let id = anchor["layer"].as_str().unwrap();
            let DrawingLayerNode::Path(path) = find_drawing_layer(&document, id).unwrap() else { panic!("{name}: anchor layer") };
            points::point_id(id, &points::geometry_id(&path.segments).unwrap(), anchor["index"].as_u64().unwrap() as usize, PathPoint::Anchor).unwrap()
        }).collect::<Vec<_>>();
        let admission = semio_s_artifact_draw_drawing_editor::identity_test::operation();
        let mut observer = |_| true;
        let mut control = semio_framework_value::NativeEncodeControl::new(1024 * 1024, &mut observer);
        let result = plan(&document, &ids, case["operation"].as_str().unwrap(), &anchors, &admission, &mut control);
        assert_eq!(document, saved, "{name}");
        if case["refused"] == true { assert!(result.is_err(), "{name}"); continue; }
        let (mutations, selection) = result.unwrap();
        let mut after = document.clone();
        for mutation in &mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after, mutation).unwrap(); }
        let mut fresh: Vec<String> = Vec::new();
        let mut alias = |id: String| {
            if find_drawing_layer(&document, &id).is_some() { return id; }
            let at = fresh.iter().position(|known| *known == id).unwrap_or_else(|| { fresh.push(id); fresh.len() - 1 });
            format!("new{}", at + 1)
        };
        let expected = case["expected"]["layers"].as_array().unwrap();
        assert_eq!(after.layers.len(), expected.len(), "{name}");
        for (layer, expected) in after.layers.iter().zip(expected) {
            let DrawingLayerNode::Path(path) = layer else { panic!("{name}: path") };
            assert_eq!(alias(layer_base(layer).id.to_string_owner()), expected["id"].as_str().unwrap(), "{name}");
            assert_eq!(serde_json::to_value(&layer_base(layer).attributes.fill_rule).unwrap(), expected["fillRule"], "{name}");
            assert_eq!(path.segments.iter().cloned().collect::<Vec<_>>(), serde_json::from_value::<Vec<PathSegment>>(expected["segments"].clone()).unwrap(), "{name}");
        }
        assert_eq!(selection.into_iter().map(&mut alias).collect::<Vec<_>>(), serde_json::from_value::<Vec<String>>(case["expected"]["selection"].clone()).unwrap(), "{name}");
    }
}
