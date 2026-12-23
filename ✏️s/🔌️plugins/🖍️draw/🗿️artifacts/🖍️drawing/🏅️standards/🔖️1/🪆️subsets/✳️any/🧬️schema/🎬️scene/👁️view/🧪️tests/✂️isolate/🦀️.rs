//! ✂️ The shared selection fixture: only selected nodes stay visible and their extent sizes the export.
use super::isolate;
use crate::preparation::{DocumentSceneContent, DocumentSceneNode, DocumentScenePlan, RasterSelection};
use semio_s_artifact_draw_drawing_model::{fill_rule::FillRule, PathSegment};

#[test]
fn shared_selection_extents_and_sizes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/✂️selection/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut plan = DocumentScenePlan::default();
        for layer in fixture["layers"].as_array().unwrap() {
            let [x, y, width, height] = ["x", "y", "width", "height"].map(|key| layer["rect"][key].as_f64().unwrap());
            let segments = vec![PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + width, y] }, PathSegment::Line { to: [x + width, y + height] }, PathSegment::Line { to: [x, y + height] }, PathSegment::Close];
            plan.nodes.push(DocumentSceneNode { source_path: Vec::new(), locked_ancestors: 0, id: layer["id"].as_str().unwrap().into(), groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content: DocumentSceneContent::Path { segments, fill_rule: FillRule::Nonzero, fill: None, stroke: None } });
        }
        let ids: Vec<String> = case["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
        let extent = isolate(&mut plan, &ids).unwrap().unwrap();
        let expected: Vec<f64> = case["extent"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        assert_eq!(extent.to_vec(), expected);
        assert!(plan.nodes.iter().all(|node| node.visible == ids.contains(&node.id)));
        let (width, height, _, _) = RasterSelection::extent([extent[2] - extent[0], extent[3] - extent[1]], None, None, case["scale"].as_f64().unwrap()).unwrap();
        assert_eq!((u64::from(width), u64::from(height)), (case["width"].as_u64().unwrap(), case["height"].as_u64().unwrap()));
    }
}
