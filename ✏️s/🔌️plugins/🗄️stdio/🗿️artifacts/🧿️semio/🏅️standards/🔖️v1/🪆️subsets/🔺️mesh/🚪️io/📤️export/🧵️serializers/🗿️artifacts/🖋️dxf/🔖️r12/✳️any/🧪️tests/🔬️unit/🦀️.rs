use super::*;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMesh;

#[semio_framework_async_macros::async_test]
async fn a_third_party_reader_finds_one_face_per_triangle() {
    let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 2.0]].map(|[x, y, z]| SemioPoint3 { x, y, z }).to_vec();
    let primitive = SemioPrimitive { id: "p".into(), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: vec![0, 1, 2, 0, 2, 3], material_id: None };
    let mesh = SemioMeshSnapshot { meshes: vec![SemioMesh { id: "roof plan".into(), primitives: vec![primitive] }], ..SemioMeshSnapshot::default() };
    let text = print_dxf_document(&SemioMeshToDxf::serialize(&mesh).await.unwrap());
    let drawing = dxf::Drawing::load(&mut text.as_bytes()).unwrap();
    let faces: Vec<_> = drawing
        .entities()
        .filter_map(|entity| match &entity.specific {
            dxf::entities::EntityType::Face3D(face) => Some((entity.common.layer.clone(), face.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(faces.len(), 2);
    assert_eq!(faces[0].0, "roof_plan");
    assert_eq!((faces[1].1.third_corner.x, faces[1].1.third_corner.z), (0.0, 2.0));
}
