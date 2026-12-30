//! 🧪️ Compound aperture arrays use paged native ownership without changing their wire shape.
use super::*;
use semio_framework_value::{FromValue, ToValue};

#[test]
fn paged_apertures_round_trip_as_an_ordered_array() {
    let apertures = (0..300).map(|id| CompoundApertureVertices { id: crate::model::EntityId(id), new_vertices_m: vec![[id as f64, 0.0, 0.0], [id as f64, 1.0, 0.0], [id as f64, 1.0, 1.0]] }).collect();
    let original = ReplaceSurfaceWithApertures { id: crate::model::EntityId(1), new_vertices_m: vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0]], apertures };
    let json = semio_framework_pack_json::to_json_string(&original);
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    let array = parsed["apertures"].as_array().unwrap();
    assert_eq!(array.len(), 300);
    for (index, row) in array.iter().enumerate() { assert_eq!(row["id"], index); }
    let received = ReplaceSurfaceWithApertures::from_value(original.to_value()).unwrap();
    assert_eq!(received, original);
}
