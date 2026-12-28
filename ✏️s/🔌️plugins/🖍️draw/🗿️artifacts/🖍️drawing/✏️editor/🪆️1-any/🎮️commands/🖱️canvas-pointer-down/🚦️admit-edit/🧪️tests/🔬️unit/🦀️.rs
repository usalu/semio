//! 🧪️ The layers one shared edit carries, against the shared cases and against the real encoder.
use super::*;
use semio_s_artifact_draw_drawing_model::DrawingTransform;
use semio_s_artifact_draw_drawing_transform::update_layer_transform::mutation::update_layer_transform;

#[test]
fn every_case_matches() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let per_layer: Vec<usize> = row["perLayer"].as_array().unwrap().iter().map(|length| length.as_u64().unwrap() as usize).collect();
        let layers = row["layers"].as_u64().unwrap() as usize;
        let edit = |count: usize| std::iter::repeat_n(per_layer.iter().copied(), count).flatten();
        assert_eq!(layers_that_fit(&per_layer), layers, "{}", row["name"]);
        assert!(layers == 0 || edit_limits::fits(edit(layers)), "{}", row["name"]);
        assert!(!edit_limits::fits(edit(layers + 1)), "{}", row["name"]);
    }
}

#[test]
fn encoded_transforms_fill_one_edit_exactly() {
    let transform = DrawingTransform { x: 1.5, y: 2.5, scale_x: 2.0, scale_y: 2.0, shear: 0.25, rotation: 0.5 };
    let leaf: DrawingMutation = update_layer_transform("layer-0123456789012345678901234567890123".into(), transform);
    let length = protocol::OpBinary::encode_op(&leaf).unwrap().len();
    let layers = layers_that_fit(&[length]);
    assert!((1_500..1_700).contains(&layers), "{length} bytes give {layers} layers");
    let mut edit = vec![leaf; layers];
    assert!(edit_fits(&edit).unwrap());
    edit.push(edit[0].clone());
    assert!(!edit_fits(&edit).unwrap());
}
