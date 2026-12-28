//! 🧪️ A keyboard move visits and moves the same layers in a small and a huge drawing: the walk ends at the last selected layer.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_shape_layer_rect, empty_drawing_snapshot, identity::DrawingIdentity};
use serde_json::Value;

fn rect(id: &str) -> DrawingLayerNode {
    create_drawing_shape_layer_rect(DrawingIdentity::admit(id.to_string().into()).expect("nonempty identity"), id)
}

fn document(size: usize, group_children: usize) -> DrawingSnapshot {
    let mut document = empty_drawing_snapshot();
    let mut rows = Vec::with_capacity(size);
    if group_children > 0 {
        let mut group = create_drawing_group_layer(DrawingIdentity::admit("group".to_string().into()).expect("nonempty identity"), "group");
        if let DrawingLayerNode::Group(body) = &mut group {
            for index in 0..group_children {
                body.children.push(rect(&format!("child-{index}")));
            }
        }
        rows.push(group);
    }
    while rows.len() < size {
        rows.push(rect(&format!("layer-{}", rows.len())));
    }
    document.layers = rows.into();
    document
}

fn selection(select: &Value, size: usize) -> Vec<String> {
    if let Some(count) = select["first"].as_u64() {
        return (0..count).map(|index| format!("layer-{index}")).collect();
    }
    if let Some(child) = select["child"].as_u64() {
        return vec![format!("child-{child}")];
    }
    if select["group"].as_bool() == Some(true) {
        return vec!["group".to_string()];
    }
    vec![format!("layer-{}", size - 1)]
}

#[test]
fn a_move_visits_and_moves_the_selected_layers_only() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../🧫️fixtures/🧮️changed-row-work/🔣️.json")).unwrap();
    for size in fixture["sizes"].as_array().unwrap() {
        let size = size.as_u64().unwrap() as usize;
        for case in fixture["cases"].as_array().unwrap() {
            let document = document(size, case["groupChildren"].as_u64().unwrap() as usize);
            let ids = selection(&case["select"], size);
            let (targets, lost, visited) = drawing_selection_targets_counted(&document, false, &ids, &[], [1.0, 0.0]).expect("the move is admitted");
            let Some(DrawingSelectionTargets::Layers(layers)) = targets else { panic!("{}: no layer moves", case["id"]) };
            let expected = case["visited"].as_u64().map_or(size, |visited| visited as usize);
            assert_eq!((visited, layers.len(), lost), (expected, case["moved"].as_u64().unwrap() as usize, false), "{} at {size}", case["id"]);
        }
    }
}
