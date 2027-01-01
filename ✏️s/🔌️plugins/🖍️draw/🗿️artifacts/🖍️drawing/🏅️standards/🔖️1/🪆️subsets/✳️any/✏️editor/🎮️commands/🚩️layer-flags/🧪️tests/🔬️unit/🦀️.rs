//! 🔬️ The shared layer flag cases.

use semio_s_artifact_draw_drawing_editor_commands::layer_flags::{toggle_layer_flag, LayerFlag};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;

fn layer(row: &serde_json::Value) -> DrawingLayerNode {
    let id = row["id"].as_str().expect("an id");
    let identity = DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity");
    let mut layer = match row.get("children").and_then(serde_json::Value::as_array) {
        Some(children) => {
            let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity, id);
            if let DrawingLayerNode::Group(body) = &mut group {
                body.children = children.iter().map(self::layer).collect();
            }
            group
        }
        None => semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity, id),
    };
    let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
    base.visible = row["visible"].as_bool().expect("visible");
    base.locked = row["locked"].as_bool().expect("locked");
    layer
}

#[test]
fn a_toggle_plans_one_change_per_layer_that_differs() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the shared layer flag cases");
    let document = DrawingSnapshot { layers: fixture["layers"].as_array().expect("layers").iter().map(layer).collect(), ..Default::default() };
    for case in fixture["cases"].as_array().expect("cases") {
        let ids = case["ids"].as_array().expect("ids").iter().map(|id| id.as_str().expect("an id").to_string()).collect::<Vec<_>>();
        let flag = if case["flag"] == "visible" { LayerFlag::Visible } else { LayerFlag::Locked };
        let expected = case["changes"].as_array().expect("changes").iter().map(|change| {
            let id: semio_framework_value::paged::PagedUtf8<{ usize::MAX }> = change["layerId"].as_str().expect("an id").into();
            let value = change["value"].as_bool().expect("a value");
            match flag {
                LayerFlag::Visible => semio_s_artifact_draw_drawing_metadata::set_layer_visible::mutation::set_layer_visible(id, value),
                LayerFlag::Locked => semio_s_artifact_draw_drawing_metadata::set_layer_locked::mutation::set_layer_locked(id, value),
            }
        }).collect::<Vec<_>>();
        assert_eq!(toggle_layer_flag(&document, &ids, flag), expected, "{}", case["name"]);
    }
}
