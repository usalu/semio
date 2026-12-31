//! 🧪️ Mesh child conversion against a language-neutral tetrahedron fixture.
use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use std::sync::Arc;

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("🧫️mesh-child.json")).unwrap() }
fn child() -> ArtifactChild<SemioMeshSnapshot> {
    from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, JsonMemberPolicy::Reject).unwrap()
}
fn snapshot() -> SemioMeshSnapshot { from_json_str(&fixture()["snapshot"].to_string(), JsonMemberPolicy::Reject).unwrap() }

#[test]
fn resolves_multiple_primitives_without_losing_frame_or_index_offsets() {
    let mut child = child();
    let mesh = snapshot();
    let borrowed = resolve_mesh_snapshot(&mesh).unwrap();
    child.set_local_owner(Arc::new(mesh));
    let (vertices, triangles) = resolve_mesh_child(&child).unwrap();
    assert_eq!((vertices.clone(), triangles.clone()), borrowed);
    assert_eq!(vertices[0], [1.0, 2.0, 3.0]);
    assert_eq!(triangles, serde_json::from_value::<Vec<[u32; 3]>>(fixture()["triangles"].clone()).unwrap());
}

#[test]
fn refuses_absent_wrong_type_open_unsupported_and_invalid_meshes() {
    let mut child = child();
    assert_eq!(resolve_mesh_child(&child), Err(MeshChildGeometryError::Absent));
    child.set_local_owner(Arc::new(1_u32));
    assert_eq!(resolve_mesh_child(&child), Err(MeshChildGeometryError::WrongType));
    let mut mesh = snapshot();
    mesh.schema = "stdio.semio.other".into();
    child.set_local_owner(Arc::new(mesh));
    assert_eq!(resolve_mesh_child(&child), Err(MeshChildGeometryError::InvalidGeometry));
    let mut mesh = snapshot();
    mesh.meshes[0].primitives.pop();
    child.set_local_owner(Arc::new(mesh));
    assert_eq!(resolve_mesh_child(&child), Err(MeshChildGeometryError::InvalidGeometry));
    let mut mesh = snapshot();
    mesh.meshes[0].primitives[0].topology = semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioTopology::Lines;
    child.set_local_owner(Arc::new(mesh));
    assert_eq!(resolve_mesh_child(&child), Err(MeshChildGeometryError::UnsupportedTopology));
    let mut mesh = snapshot();
    mesh.meshes[0].primitives[0].indices[0] = 99;
    child.set_local_owner(Arc::new(mesh));
    assert_eq!(resolve_mesh_child(&child), Err(MeshChildGeometryError::InvalidGeometry));
}

#[test]
fn triangulates_strips_and_fans() {
    use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioTopology;
    let mut mesh = snapshot();
    mesh.meshes[0].primitives.truncate(1);
    mesh.meshes[0].primitives[0].topology = SemioTopology::TriangleStrip;
    mesh.meshes[0].primitives[0].indices = vec![2, 1, 0, 3, 2, 1];
    let mut child = child();
    child.set_local_owner(Arc::new(mesh));
    let (_, triangles) = resolve_mesh_child(&child).unwrap();
    assert_eq!(triangles, vec![[2,1,0], [0,1,3], [0,3,2], [2,3,1]]);
    let mut mesh = snapshot();
    mesh.meshes[0].primitives[0].topology = SemioTopology::TriangleFan;
    mesh.meshes[0].primitives[0].indices = vec![0, 2, 1, 3, 2];
    mesh.meshes[0].primitives[1].indices = vec![1, 2, 3];
    child.set_local_owner(Arc::new(mesh));
    assert_eq!(resolve_mesh_child(&child).unwrap().1.len(), 4);
}
