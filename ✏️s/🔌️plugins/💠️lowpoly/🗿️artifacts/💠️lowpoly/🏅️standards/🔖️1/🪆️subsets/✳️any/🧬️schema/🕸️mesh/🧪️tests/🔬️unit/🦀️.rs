use super::*;
use semio_framework_3d::mesh::MeshModelingOps;

#[test]
fn a_damaged_topology_is_refused_before_it_reaches_the_kernel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let intact = LowpolyMeshState::from_mesh(semio_framework_3d::mesh::HalfedgeMesh::box_prim(1.0, 1.0, 1.0).unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let mut state = intact.clone();
        let index = case["index"].as_u64().unwrap_or_default() as usize;
        let value = case["value"].as_u64().unwrap_or_default() as u32;
        match case["field"].as_str() {
            Some("halfedgeVertex") => state.halfedges[index].vertex = value,
            Some("halfedgeNext") => state.halfedges[index].next = value,
            Some("faceHalfedge") => state.faces[index].halfedge = value,
            Some("seam") => state.uv_seams.push(value),
            _ => {}
        }
        assert_eq!(state.into_mesh().is_err(), case["refused"].as_bool().unwrap(), "{}", case["name"]);
    }
    let mut state = intact.clone();
    state.vertices[0].position[0] = f32::NAN;
    assert!(state.into_mesh().is_err(), "a NaN coordinate is refused");
}
