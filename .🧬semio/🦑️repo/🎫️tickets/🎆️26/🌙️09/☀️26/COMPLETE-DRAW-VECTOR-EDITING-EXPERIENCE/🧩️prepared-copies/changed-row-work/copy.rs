//! 🧪️ An edit copies a handle per root layer and nothing of the layers themselves, so every drawing of the fixture fits one grant.
use super::{drawing_edit_copy_bytes, drawing_edit_copy_fits};
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, empty_drawing_snapshot, identity::DrawingIdentity};
use serde_json::Value;

#[test]
fn the_copy_of_an_edit_is_a_handle_per_root_layer() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧫️fixtures/🧮️changed-row-work/🔣️.json")).unwrap();
    let handle = size_of::<usize>();
    for size in fixture["sizes"].as_array().unwrap() {
        let size = size.as_u64().unwrap() as usize;
        let mut document = empty_drawing_snapshot();
        document.layers = (0..size).map(|index| create_drawing_shape_layer_rect(DrawingIdentity::admit(format!("layer-{index}").into()).expect("nonempty identity"), "layer")).collect::<Vec<_>>().into();
        assert_eq!(drawing_edit_copy_bytes(&document), size * handle, "{size}");
        assert!(drawing_edit_copy_fits(&document), "{size}");
    }
}
