//! 🧪️ Inline target geometry identity and absolute scaling.
use super::*;

#[test]
fn authored_mesh_scale_matches_shared_fixture_and_guards_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️mesh-scale.json")).unwrap();
    let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
    let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
    let scale: [f64; 3] = serde_json::from_value(fixture["scale"].clone()).unwrap();
    let expected: Vec<f64> = serde_json::from_value(fixture["expectedPositions"].clone()).unwrap();
    let source_id = mesh_source_id(&positions, &indices);
    assert_eq!(source_id, fixture["sourceId"].as_str().unwrap());
    assert_eq!(scaled_mesh_positions(&positions, scale), Some(expected));
    let mut shape = ContainerShape3d::Mesh { positions, indices, source_id: source_id.clone(), scale: [1.0; 3] };
    assert!(!shape.scale_mesh("stale", [1.0; 3], scale));
    assert!(!shape.scale_mesh(&source_id, [1.0; 3], [0.0, 1.0, 1.0]));
    assert!(shape.scale_mesh(&source_id, [1.0; 3], scale));
    assert!(!shape.scale_mesh(&source_id, [1.0; 3], scale));
    assert!(shape.scale_mesh(&source_id, scale, [1.0; 3]));
    let wire = semio_framework_pack_json::to_json_string(&shape);
    assert!(wire.contains("\"sourceId\""));
    let decoded: ContainerShape3d = semio_framework_pack_json::from_json_str(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, shape);
    let container = Container3d { id: "mesh".into(), shape, ..Container3d::default() };
    assert!(container.validate().is_ok());
    let mut tampered = container;
    if let ContainerShape3d::Mesh { positions, .. } = &mut tampered.shape { positions[0] += 1.0; }
    assert!(tampered.validate().is_err());
}
