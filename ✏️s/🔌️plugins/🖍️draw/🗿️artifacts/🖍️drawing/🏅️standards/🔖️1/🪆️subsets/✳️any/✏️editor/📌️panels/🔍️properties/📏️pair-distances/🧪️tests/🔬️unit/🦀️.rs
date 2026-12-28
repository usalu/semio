//! 🧪️ The pair sentence against the shared rows, over rectangle layers and groups built from them; where two layers are
//! named, the hover measure from the one to the other says the same.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::stroke::{StrokeCap, StrokeJoin};
use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_shape_layer_rect, layer_base_mut, DrawingRect, StrokeStyle};
use serde_json::Value;

fn layer(row: &Value) -> DrawingLayerNode {
    let name = row["name"].as_str().unwrap();
    let identity = DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity");
    let mut node = match row["children"].as_array() {
        Some(children) => {
            let mut group = create_drawing_group_layer(identity, name);
            if let DrawingLayerNode::Group(group) = &mut group {
                group.children = children.iter().map(layer).collect::<Vec<_>>().into();
            }
            group
        }
        None => {
            let mut shape = create_drawing_shape_layer_rect(identity, name);
            let [x, y, width, height]: [f64; 4] = serde_json::from_value(row["rect"].clone()).unwrap();
            if let DrawingLayerNode::Shape(shape) = &mut shape {
                shape.rect = Some(DrawingRect { x, y, width, height });
            }
            shape
        }
    };
    let base = layer_base_mut(&mut node);
    base.id = row["id"].as_str().unwrap().into();
    base.visible = row["visible"].as_bool().unwrap();
    base.locked = row["locked"].as_bool().unwrap();
    if let Some(width) = row["stroke"].as_f64() {
        base.attributes.stroke = Some(StrokeStyle::solid([0.0, 0.0, 0.0, 1.0], width, StrokeCap::Round, StrokeJoin::Round));
    }
    node
}

#[test]
fn pair_sentences_match_the_shared_rows() {
    let rows: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let document = DrawingSnapshot { layers: row["layers"].as_array().unwrap().iter().map(layer).collect::<Vec<_>>().into(), ..Default::default() };
        let ids: Vec<String> = serde_json::from_value(row["selection"].clone()).unwrap();
        let settings: Vec<String> = serde_json::from_value(row["settings"].clone()).unwrap();
        for (language, labels) in [("en", &DrawingPlayLabels::NATIVE_EN), ("de", &DrawingPlayLabels::NATIVE_DE)] {
            assert_eq!(pair_sentence(&document, &ids, &settings, &Default::default(), labels).as_deref(), row[language].as_str(), "{}", row["name"]);
            if let [own, hovered] = ids.as_slice() {
                let spoken = measured(&document, std::slice::from_ref(own), Some(hovered.as_str()), &Default::default()).map(|(layer, boxes)| sentence(layer, boxes, &settings, labels));
                assert_eq!(spoken.as_deref(), row[language].as_str(), "{}", row["name"]);
            }
        }
    }
}
