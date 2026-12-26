//! 🧪️ Every relocated terrain format retains its typed input and refuses malformed data.
use super::*;
use standards::v1::subsets::any::io::exchange::{ExchangeError, Notice};

type Import = fn(&[u8], &GisTerrainSnapshot) -> Result<(GisTerrainSnapshot, Vec<Notice>), ExchangeError>;

#[test]
fn all_mesh_imports_refuse_invalid_data() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let imports: [(&str, Import); 7] = [("gltf", gltf::v2_0::any::deserialize_bytes), ("obj", obj::v3_0::any::deserialize_bytes), ("stl", stl::v_ascii::any::deserialize_bytes), ("ply", ply::v1_0::any::deserialize_bytes), ("las", las::v1_0::any::deserialize_bytes), ("dwg", dwg::v_ac1024::any::deserialize_bytes), ("dxf", dxf::v_r12::any::deserialize_bytes)];
    let names: Vec<_> = imports.iter().map(|(name, _)| *name).collect();
    assert_eq!(serde_json::to_value(names).unwrap(), fixture["formats"]);
    let bytes: Vec<u8> = serde_json::from_value(fixture["invalidBytes"].clone()).unwrap();
    let current = GisTerrainSnapshot::default();
    for (name, import) in imports { assert!(import(&bytes, &current).is_err(), "{name} must refuse malformed input"); }
}
