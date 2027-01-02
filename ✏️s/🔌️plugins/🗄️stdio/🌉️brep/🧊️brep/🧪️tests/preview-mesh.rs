//! 🧪️ Budgeted face mesh validation and conversion.

use super::preview_mesh::PreviewMesh;

#[test]
fn face_mesh_budget_matches_fixture_and_rejects_late_invalid_values() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("preview-mesh.json")).unwrap();
    let positions: Vec<f32> = serde_json::from_value(fixture["position"].clone()).unwrap();
    let normals: Vec<f32> = serde_json::from_value(fixture["normal"].clone()).unwrap();
    let indices: Vec<u32> = serde_json::from_value(fixture["index"].clone()).unwrap();
    let mut conversion = PreviewMesh::new(&positions, &normals, &indices, 4, 0.001, true).unwrap();
    assert!(!conversion.step(&positions, &normals, &indices, 0).unwrap());
    assert_eq!(conversion.done(), 0);
    while conversion.done() < conversion.total() {
        let before = conversion.done();
        conversion.step(&positions, &normals, &indices, 1).unwrap();
        assert_eq!(conversion.done(), before + 1);
    }
    let (points, directions, triangles) = conversion.finish();
    assert_eq!(points, serde_json::from_value::<Vec<[f64; 3]>>(fixture["expectedPositions"].clone()).unwrap());
    assert_eq!(directions, serde_json::from_value::<Vec<[f64; 3]>>(fixture["expectedNormals"].clone()).unwrap());
    assert_eq!(triangles, serde_json::from_value::<Vec<u32>>(fixture["expectedIndices"].clone()).unwrap());
    let mut invalid = indices.clone();
    invalid[2] = 3;
    let mut conversion = PreviewMesh::new(&positions, &normals, &invalid, 4, 0.001, true).unwrap();
    let total = conversion.total();
    assert!(conversion.step(&positions, &normals, &invalid, total).is_err());
    let mut overflow = PreviewMesh::new(&positions, &normals, &indices, u32::MAX, 0.001, true).unwrap();
    let total = overflow.total();
    assert!(overflow.step(&positions, &normals, &indices, total).is_err());
    let mut invalid = positions.clone();
    invalid[8] = f32::NAN;
    let mut conversion = PreviewMesh::new(&invalid, &normals, &indices, 4, 0.001, true).unwrap();
    let total = conversion.total();
    assert!(conversion.step(&invalid, &normals, &indices, total).is_err());
}
