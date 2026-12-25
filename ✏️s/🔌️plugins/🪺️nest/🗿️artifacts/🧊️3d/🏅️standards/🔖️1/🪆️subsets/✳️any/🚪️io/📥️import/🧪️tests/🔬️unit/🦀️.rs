//! 🧪️ The mesh goldens of the export fixture import as one part each, in millimetres or any stated unit.

use super::*;

const FIXTURE: &str = include_str!("../../../📤️export/🧪️tests/🧫️fixtures/🔣️.json");

fn golden(name: &str) -> String {
    serde_json::from_str::<serde_json::Value>(FIXTURE).unwrap()["golden"][name].as_str().unwrap().to_string()
}

#[test]
fn stl_and_obj_become_the_same_solid() {
    let options = ImportOptions { id: "scene".into(), quantity: 2, ..Default::default() };
    for part in [stl::deserialize(golden("stl").as_bytes(), &options).unwrap(), obj::deserialize(golden("obj").as_bytes(), &options).unwrap()] {
        let Shape3d::Mesh { indices, .. } = &part.shape else { panic!("inline mesh expected") };
        assert_eq!((part.id.as_str(), part.quantity, indices.len() / 3), ("scene", 2, 40));
    }
}

#[test]
fn the_unit_scale_is_applied_and_checked() {
    let triangle = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    let part = obj::deserialize(triangle, &ImportOptions { scale: 25.4, ..Default::default() }).unwrap();
    assert_eq!(part.shape, Shape3d::Mesh { positions: vec![0.0, 0.0, 0.0, 25.4, 0.0, 0.0, 0.0, 25.4, 0.0], indices: vec![0, 1, 2] });
    assert_eq!(obj::deserialize(triangle, &ImportOptions { scale: 0.0, ..Default::default() }), Err(ImportError::Scale));
    assert_eq!(obj::deserialize(b"v 0 0 0\n", &ImportOptions::default()), Err(ImportError::Codec(CodecError::Empty)));
    assert!(stl::deserialize(b"nonsense", &ImportOptions::default()).is_err());
}

#[test]
fn a_new_part_gets_an_unused_identifier() {
    let mut document = Nest3dSnapshot::default();
    document.parts.push(Part3d { id: "lid".into(), ..Default::default() });
    assert_eq!(free_part_id(&document, "lid"), "lid-2");
    assert_eq!(free_part_id(&document, ""), "part");
}
