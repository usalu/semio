use super::{style_operations, DrawingStyle};
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, identity::DrawingIdentity, layer_base_mut, snapshot::DrawingSnapshot, DrawingLayerNode};

fn layer(row: &serde_json::Value) -> DrawingLayerNode {
    let id = row["id"].as_str().unwrap();
    let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit(id.to_string().into()).expect("nonempty identity"), id);
    let base = layer_base_mut(&mut layer);
    base.id = id.into();
    base.locked = row["locked"].as_bool().unwrap();
    base.opacity = row["opacity"].as_f64().unwrap();
    base.blend_mode = row["blendMode"].as_str().unwrap().into();
    base.attributes.fill = row.get("fill").map(|fill| serde_json::from_value(fill.clone()).unwrap());
    base.attributes.stroke = row.get("stroke").map(|stroke| serde_json::from_value(stroke.clone()).unwrap());
    layer
}

#[test]
fn shared_style_transfer_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let rows = fixture["layers"].as_array().unwrap();
    let document = DrawingSnapshot { layers: rows.iter().map(layer).collect::<Vec<_>>().into(), ..Default::default() };
    for case in fixture["cases"].as_array().unwrap() {
        let source = layer(rows.iter().find(|row| row["id"] == case["from"]).unwrap());
        let style = if case["parts"] == "paint" { DrawingStyle::paint(&source) } else { DrawingStyle::of(&source) };
        let ids: Vec<String> = serde_json::from_value(case["selection"].clone()).unwrap();
        let operations = style_operations(&document, &ids, &style);
        match case["changes"].as_array() {
            None => assert!(operations.is_err(), "{}", case["name"]),
            Some(changes) => assert_eq!(operations.unwrap().len(), changes.len(), "{}", case["name"]),
        }
    }
}
