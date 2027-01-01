//! 🔬️ Artboard planner laws over the neutral fixture.
use semio_s_artifact_draw_drawing_editor_commands::artboard::{plan_fit, plan_size};
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot, DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, identity::DrawingIdentity, layer_base_mut, DrawingRect};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn artboard_size_plans_one_mutation_per_change() {
    let document = DrawingSnapshot::default();
    for case in fixture()["size"].as_array().unwrap() {
        let planned = plan_size(&document, case["dimension"].as_str().unwrap(), case["value"].as_f64().unwrap());
        assert_eq!(planned.ok().map(|mutations| mutations.len() as u64), case["mutations"].as_u64(), "{case}");
    }
}

#[test]
fn artboard_fit_moves_and_resizes_only_when_needed() {
    for case in fixture()["fit"].as_array().unwrap() {
        let mut layers = Vec::new();
        for (index, row) in case["rectangles"].as_array().unwrap().iter().enumerate() {
            let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit(format!("shape.{index}").into()).unwrap(), "Rectangle");
            let base = layer_base_mut(&mut layer);
            base.visible = row["visible"].as_bool().unwrap();
            base.locked = row["locked"].as_bool().unwrap();
            let number = |key: &str| row[key].as_f64().unwrap();
            if let DrawingLayerNode::Shape(shape) = &mut layer { shape.rect = Some(DrawingRect { x: number("x"), y: number("y"), width: number("width"), height: number("height") }); }
            layers.push(layer);
        }
        let document = DrawingSnapshot { layers: layers.into(), ..Default::default() };
        assert_eq!(plan_fit(&document).ok().map(|mutations| mutations.len() as u64), case["mutations"].as_u64(), "{}", case["name"]);
    }
}
