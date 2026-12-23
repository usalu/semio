//! 🌐️ Neutral scene projection compared through the independent serde JSON implementation.
use crate::schema::snapshot::Grid3dSnapshot;
use crate::standards::v1::subsets::any::io::text::inferences::scene_projection::*;
use crate::standards::v1::subsets::any::schema::scene_internals::volume::{document_states, volume, Layers, Marks};
use semio_framework_test_fixtures::fixture_text;
#[test]
fn nonuniform_scene_values_agree_with_independent_json_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🚪️io/📝️text/💡️inferences/🌐️scene-projection/🧪️tests/🧫️fixtures/🧱️nonuniform/🔣️.json")).unwrap();
    let mut snapshot = Grid3dSnapshot::default();
    snapshot.width = fixture["dimensions"][0].as_u64().unwrap() as u32;
    snapshot.height = fixture["dimensions"][1].as_u64().unwrap() as u32;
    snapshot.depth = fixture["dimensions"][2].as_u64().unwrap() as u32;
    let axis = |index:usize| fixture["sizes"][index].as_array().unwrap().iter().map(|value|value.as_f64().unwrap()).collect();
    snapshot.cell_sizes_x = axis(0);
    snapshot.cell_sizes_y = axis(1);
    snapshot.cell_sizes_z = axis(2);
    snapshot.tiles.clear();
    snapshot.pinned.clear();
    snapshot.masked.clear();
    let (_, encoded) = volume_json(&volume(&snapshot, &document_states(&snapshot), Layers::default(), &Marks::default()));
    let actual: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let expected: serde_json::Value = serde_json::from_str(&serde_json::to_string(&fixture["instances"]).unwrap()).unwrap();
    assert_eq!(actual,expected);
    assert_eq!(preview_instances_json(&snapshot,&[]),"[]");
}
