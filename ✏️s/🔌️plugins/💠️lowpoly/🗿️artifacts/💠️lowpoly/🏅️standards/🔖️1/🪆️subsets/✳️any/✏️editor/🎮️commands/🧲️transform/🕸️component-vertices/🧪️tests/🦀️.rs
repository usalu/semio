use super::*;

#[test]
fn component_cursor_matches_mesh_order_and_neutral_cases() {
    let source = include_str!("🔣️.txt");
    for line in source.lines() {
        let parts = line.split('|').collect::<Vec<_>>();
        let mut mesh = HalfedgeMesh::from_faces(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], &[vec![0, 1, 2, 3]]).unwrap();
        mesh.faces[0].flipped = parts[2] == "true";
        let component: u32 = parts[1].parse().unwrap();
        let expected = parts[3].split(',').map(|value| value.parse::<u32>().unwrap()).collect::<Vec<_>>();
        let mut cursor = LowpolyComponentVertexCursor::new(&mesh, parts[0], component).unwrap();
        let mut observed = Vec::new();
        while let Some(vertex) = cursor.next(&mesh).unwrap() { observed.push(vertex.0); }
        assert_eq!(observed, expected, "{line}");
        if parts[0] == "face" {
            assert_eq!(observed, mesh.face_vertex_ids(FaceId(component)).unwrap().into_iter().map(|vertex| vertex.0).collect::<Vec<_>>(), "{line}");
        }
        assert!(cursor.next(&mesh).unwrap().is_none());
    }
}

#[test]
fn invalid_components_and_nonclosing_boundaries_refuse() {
    let mut mesh = HalfedgeMesh::from_faces(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], &[vec![0, 1, 2]]).unwrap();
    assert!(LowpolyComponentVertexCursor::new(&mesh, "edge", u32::MAX).is_err());
    assert!(LowpolyComponentVertexCursor::new(&mesh, "face", u32::MAX).is_err());
    assert!(LowpolyComponentVertexCursor::new(&mesh, "other", 0).is_err());
    mesh.halfedges[1].next = 1;
    let mut cursor = LowpolyComponentVertexCursor::new(&mesh, "face", 0).unwrap();
    for _ in 0..mesh.halfedge_count() { assert!(cursor.next(&mesh).unwrap().is_some()); }
    assert!(cursor.next(&mesh).is_err());
}
