use super::*;
use semio_s_artifact_cad_cad_model::snapshot::empty_cad_snapshot;
use semio_s_artifact_cad_cad_testing::sample_model_child;

#[semio_framework_async_macros::async_test]
async fn empty_scene_has_no_bounds() {
    let snapshot = empty_cad_snapshot();
    assert!(scene_bounds(&snapshot).is_none());
    assert_eq!(object_count(&snapshot), 0);
    assert_eq!(vertex_count(&snapshot), 0);
}

#[semio_framework_async_macros::async_test]
async fn object_count_reflects_occupied_model_slots() {
    let mut snapshot = empty_cad_snapshot();
    snapshot.shape_model = Some(sample_model_child("bounds-law-1"));
    assert_eq!(object_count(&snapshot), 1);
    snapshot.building_model = Some(sample_model_child("bounds-law-2"));
    assert_eq!(object_count(&snapshot), 2);
}

fn object_at(id: &str, origin: [f64; 3]) -> CadObject {
    CadObject { id: id.into(), label: semio_s_artifact_cad_cad_model::geometry::CadObjectName::literal(id), typology: "spatial.shape.box".into(), visible: true, locked: false, origin, orientation: None, scale: None, mesh_url: None, extent: None, solid_handle: None, primitives: Vec::new(), styling: Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn content_bounds_span_origins_and_geometry_vertices() {
    use semio_s_artifact_cad_cad_model::geometry::CadVertex;
    let objects = [object_at("a", [-1.0, 2.0, 0.5]), object_at("b", [3.0, -4.0, 1.0])];
    let geometry = CadGeometry { vertices: vec![CadVertex { id: "v".into(), position: [0.0, 9.0, -7.0] }], ..Default::default() };
    let panes = [CadPaneContent { objects: &objects, geometry: Some(&geometry) }, CadPaneContent::default()];
    assert_eq!(content_bounds(&panes), Some(CadBounds { min: [-1.0, -4.0, -7.0], max: [3.0, 9.0, 1.0] }));
    assert_eq!(content_object_count(&panes), 2);
    assert_eq!(content_vertex_count(&panes), 1);
}

#[semio_framework_async_macros::async_test]
async fn content_bounds_of_empty_or_non_finite_content_is_none() {
    assert_eq!(content_bounds(&[CadPaneContent::default()]), None);
    let objects = [object_at("a", [f64::NAN, 0.0, 0.0])];
    assert_eq!(content_bounds(&[CadPaneContent { objects: &objects, geometry: None }]), None);
}

#[semio_framework_async_macros::async_test]
async fn content_counts_include_owned_brep_vertices() {
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepVertex, SemioBrepSnapshot};
    let vertex = |id: &str, [x, y, z]: [f64; 3]| {
        let mut vertex = BrepVertex { id: id.into(), ..Default::default() };
        (vertex.point.x, vertex.point.y, vertex.point.z) = (x, y, z);
        vertex
    };
    let brep = SemioBrepSnapshot { vertices: vec![vertex("bv0", [5.0, 6.0, 7.0]), vertex("bv1", [-5.0, 0.0, 2.0])], ..Default::default() };
    let mut geometry = CadGeometry::default();
    geometry.owned_breps.insert("solid-1".into(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(brep)));
    let panes = [CadPaneContent { objects: &[], geometry: Some(&geometry) }];
    assert_eq!(content_vertex_count(&panes), 2);
    assert_eq!(content_bounds(&panes), Some(CadBounds { min: [-5.0, 0.0, 2.0], max: [5.0, 6.0, 7.0] }));
    let inference = crate::CadInference::from_content(&panes);
    assert_eq!((inference.object_count, inference.vertex_count), (0, 2));
}
