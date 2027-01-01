//! 🧪️ Content names of assets and layer ids against the shared literals.
use semio_s_artifact_draw_drawing_editor_commands::import_image::place::{layer_identity, place, resolve, Placement};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

#[test]
fn names_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["assets"].as_array().unwrap() {
        let asset: semio_s_artifact_draw_drawing_model::DrawingImageAsset = serde_json::from_value(row.clone()).unwrap();
        assert_eq!(semio_s_artifact_draw_drawing_model::picture_pixels::asset_name(&asset), row["id"].as_str().unwrap());
    }
    for row in fixture["layers"].as_array().unwrap() {
        assert_eq!(layer_identity(row["seed"].as_str().unwrap().as_bytes(), row["index"].as_u64().unwrap() as usize), row["id"].as_str().unwrap());
    }
}

#[test]
fn a_held_asset_is_not_added_again() {
    let destination = resolve(&DrawingSnapshot::default(), None, Some(7), None).unwrap();
    assert_eq!(destination.index, Some(0));
    let placed = place(&destination, None, Placement { layer: "layer".into(), name: "", asset: "asset".into(), size: [4, 2], point: Some([10.0, 10.0]), left: None, shift: 1 });
    let [DrawingMutation::CreateLayer(create)] = placed.mutations.as_slice() else { panic!("one creation") };
    assert_eq!(create.index, Some(1));
    assert_eq!(placed.right, Some(12.0));
}
