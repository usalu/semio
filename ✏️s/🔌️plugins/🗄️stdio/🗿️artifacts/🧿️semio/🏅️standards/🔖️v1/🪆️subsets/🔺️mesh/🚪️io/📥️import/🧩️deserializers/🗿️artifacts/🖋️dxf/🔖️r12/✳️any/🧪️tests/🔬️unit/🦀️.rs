use super::*;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;

fn oracle_drawing() -> Vec<u8> {
    let mut drawing = dxf::Drawing::new();
    drawing.header.version = dxf::enums::AcadVersion::R12;
    let point = |x, y, z| dxf::Point::new(x, y, z);
    let mut face = dxf::entities::Entity::new(dxf::entities::EntityType::Face3D(dxf::entities::Face3D::new(point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0), point(1.0, 1.0, 0.0), point(0.0, 1.0, 2.0))));
    face.common.layer = "roof".into();
    drawing.add_entity(face);
    drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Line(dxf::entities::Line::new(point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0)))));
    let mut bytes = Vec::new();
    drawing.save(&mut bytes).unwrap();
    bytes
}

#[semio_framework_async_macros::test]
async fn a_third_party_face_becomes_two_triangles_on_its_layer_and_the_line_is_counted() {
    let document = parse_dxf_document(std::str::from_utf8(&oracle_drawing()).unwrap()).unwrap();
    let mesh = SemioMeshFromDxf::deserialize(&document).await.unwrap();
    assert_eq!(mesh.meshes.len(), 1);
    assert_eq!(mesh.meshes[0].id, "roof");
    assert_eq!(mesh.meshes[0].primitives[0].positions.len(), 6);
    assert_eq!(mesh.meshes[0].primitives[0].positions[5], SemioPoint3 { x: 0.0, y: 1.0, z: 2.0 });
    assert_eq!(dxf_skipped_entities(&document), vec![("LINE".to_string(), 1)]);
}
