//! 🧪️ The example projects only its authored typed mesh child.
use super::*;
use crate::schema::snapshot::resolve_mesh_snapshot;

#[test]
fn genesis_is_a_closed_tetrahedron_and_scoped_to_the_reference() {
    let snapshot = linked_mesh_example();
    snapshot.validate().expect("valid document");
    let bytes = genesis_child_pack(&snapshot, SLOT, CHILD_ID).unwrap().unwrap();
    let mesh = SemioMeshSnapshot::decode_pack(&bytes).unwrap();
    let (vertices, triangles) = resolve_mesh_snapshot(&mesh).unwrap();
    assert_eq!(vertices.len(), 4);
    assert_eq!(triangles.len(), 4);
    assert!(genesis_child_pack(&snapshot, "parts", CHILD_ID).unwrap().is_none());
    assert!(genesis_child_pack(&snapshot, SLOT, "other").unwrap().is_none());
    assert!(genesis_child_pack(&Nest3dSnapshot::default(), SLOT, CHILD_ID).unwrap().is_none());
    let mut other = snapshot.clone();
    other.containers[0].id = "other".into();
    assert!(genesis_child_pack(&other, SLOT, CHILD_ID).unwrap().is_none());
    let mut other = snapshot.clone();
    let ContainerShape3d::MeshChild { child, .. } = &mut other.containers[0].shape else { panic!("mesh child") };
    child.target.dialect.subset = "other".into();
    assert!(genesis_child_pack(&other, SLOT, CHILD_ID).unwrap().is_none());
    let packed = snapshot.encode_pack();
    assert_eq!(Nest3dSnapshot::decode_pack(&packed).unwrap(), snapshot);
}
