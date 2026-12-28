//! 🧭️ Face-normal geometry and heap behavior through the public mesh document.

use semio_framework_3d_mesh_document::{FaceId, HalfedgeMesh, MeshKernelError};

#[test]
fn face_normals_preserve_winding_without_allocating() {
    use semio_framework_3d_testing_support::observe_tessellation_system as observe;
    let cases = serde_json::from_str::<serde_json::Value>(include_str!("../🔣️face-normals.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let vertices: Vec<[f32; 3]> = serde_json::from_value(row["vertices"].clone()).unwrap();
        let indices: Vec<u32> = (0..vertices.len() as u32).collect();
        let mut mesh = HalfedgeMesh::from_faces(&vertices, &[indices]).unwrap();
        mesh.faces[0].flipped = row["flipped"].as_bool().unwrap();
        let expected: [f32; 3] = serde_json::from_value(row["normal"].clone()).unwrap();
        let (normal, heap) = observe(|| mesh.face_normal(FaceId(0)).unwrap());
        assert_eq!(heap, (0, 0));
        for (actual, expected) in normal.0.into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-6);
            if expected == 0.0 {
                assert_eq!(actual.to_bits(), expected.to_bits());
            }
        }

        let start = mesh.faces[0].halfedge as usize;
        mesh.halfedges[start].next = u32::MAX;
        assert!(matches!(mesh.face_normal(FaceId(0)), Err(MeshKernelError::InvalidHandle)));
    }
}
