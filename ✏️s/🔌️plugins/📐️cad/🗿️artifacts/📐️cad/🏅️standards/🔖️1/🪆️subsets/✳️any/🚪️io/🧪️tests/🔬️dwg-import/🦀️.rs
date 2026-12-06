use super::*;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
#[semio_framework_async_macros::async_test]
async fn cad_document_from_dwg_creates_one_object_per_layer_with_geometry() {
    let mut drawing = semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing::default();
    let outline = drawing.ensure_layer("outline");
    let empty_layer = drawing.ensure_layer("empty");
    let _ = empty_layer;
    drawing.entities.push(semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgEntity {
        layer: outline,
        color: semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgColor::ByLayer,
        geometry: semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgGeometry::PolyfaceMesh { vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], faces: vec![[1, 2, 3, 4]] },
    });
    let working = cad_working_scene_from_dwg(&drawing).expect("import DWG layers");
    assert_eq!(working.objects.len(), 1, "the empty layer must not contribute an object");
    assert_eq!(working.objects[0].label, semio_s_artifact_cad_cad_model::geometry::CadObjectName::literal("outline"));
    let value = cad_document_from_dwg(&drawing).expect("cad document from dwg");
    let scene: CadSnapshot = semio_framework_value::FromValue::from_value(value).expect("valid cad scene");
    assert!(scene.shape_model.is_some(), "a real per-layer object must mint a shape-model child");
}

#[semio_framework_async_macros::async_test]
async fn cad_document_from_empty_dwg_preserves_the_empty_shape_model_child() {
    let drawing = semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing::default();
    let working = cad_working_scene_from_dwg(&drawing).expect("import DWG layers");
    assert!(working.objects.is_empty());
    let value = cad_document_from_dwg(&drawing).expect("cad document from empty dwg");
    let scene: CadSnapshot = semio_framework_value::FromValue::from_value(value).expect("valid cad scene");
    assert_eq!(scene.shape_model, Some(semio_s_artifact_cad_cad_model::snapshot::cad_empty_pane_child(semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Shape)));
    let empty = semio_s_artifact_cad_cad_play::cad_bundled_pane_scene("cad-shape-model").expect("canonical empty pane genesis");
    assert!(empty.objects.is_empty());
}

#[test]
fn every_bundled_forest_pane_is_topology_backed_with_its_scene_geometry() {
    use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, cad_pane_topology_child_id, CadPaneId};
    let forest = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    assert_eq!(forest.breps.len(), CadPaneId::all().len(), "one topology child per pane");
    for pane in CadPaneId::all() {
        let model = cad_pane_model(&forest, pane).expect("the forest declares every pane model");
        let topology_id = cad_pane_topology_child_id(&model.child_id);
        assert!(forest.breps.iter().any(|child| child.child_id == topology_id), "{pane:?} declares {topology_id}");
        let scene = semio_s_artifact_cad_cad_play::cad_bundled_pane_scene(&model.child_id).expect("bundled scene");
        let geometry = semio_s_artifact_cad_cad_model::snapshot::cad_scene_pane_geometry(&scene, pane).expect("bundled geometry");
        let born = semio_s_artifact_cad_cad_play::cad_bundled_pane_topology(&topology_id).expect("bundled topology");
        assert_eq!(born.vertices.len(), geometry.vertices.len(), "{pane:?}: the topology is born with the scene's vertices");
        assert_eq!(born.faces.len(), geometry.faces.iter().filter(|face| !face.wire_ids.is_empty()).count(), "{pane:?}: and its faces");
        assert!(semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&forest, "breps", &topology_id).is_some_and(|pack| !pack.is_empty()), "{pane:?}: the topology child is born from the scene");
    }
}
