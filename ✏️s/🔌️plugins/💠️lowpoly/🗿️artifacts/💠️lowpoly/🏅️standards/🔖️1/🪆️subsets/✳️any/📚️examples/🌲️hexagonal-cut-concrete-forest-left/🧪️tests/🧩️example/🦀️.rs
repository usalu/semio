use semio_framework_test_fixtures::fixture_path;

#[semio_framework_async_macros::async_test]
async fn primary_asset_is_nonempty() {
    let text = std::fs::read_to_string(fixture_path!("../../🖼️assets/🗣️.dsl.semio")).expect("../../🖼️assets/🗣️.dsl.semio").leak();
    assert!(text.len() > 8);
}

//#region 🧪️InferenceLaws
#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use protocol::Inference;
    let text = std::fs::read_to_string(fixture_path!("../../🖼️assets/🗣️.dsl.semio")).expect("../../🖼️assets/🗣️.dsl.semio").leak();
    let snapshot = <semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("concrete forest fixture parses");
    let inference = semio_s_artifact_lowpoly_lowpoly_inferences::LowpolyInference::infer(&snapshot).expect("valid materialized inference fixture");
    assert_eq!(inference, semio_s_artifact_lowpoly_lowpoly_inferences::LowpolyInference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use protocol::Inference;
    assert_eq!(semio_s_artifact_lowpoly_lowpoly_inferences::LowpolyInference::infer(&semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot::default()).expect("valid materialized inference fixture"), semio_s_artifact_lowpoly_lowpoly_inferences::LowpolyInference::default(),);
}
//#endregion 🧪️InferenceLaws


#[test]
fn catalogue_example_owns_its_drawable_mesh() {
    use semio_s_artifact_lowpoly_lowpoly_model::{
        snapshot::managed_mesh_child_handle,
        standards::v1::subsets::any::io::component::text::snapshot::{concrete_forest_left_owned_document, parse_dsl},
    };

    let source = crate::source();
    let body = source.document_json();
    let dialect = semio_plugin::io::ArtifactDialect { artifact_kind: "s.lowpoly.lowpoly".into(), standard: "1".into(), subset: "*".into() };
    let registered = source.into_example_definition(dialect);
    assert!(registered.artifact_json.is_empty(), "deferred example resolves its body on selection");
    let snapshot = parse_dsl(&body).expect("forest catalogue document");
    assert_eq!(snapshot, concrete_forest_left_owned_document().snapshot);
    let [object] = snapshot.objects.as_slice() else { panic!("expected one authored forest object") };
    let state = object.mesh_state.as_ref().expect("catalogue mesh state");
    assert_eq!(object.mesh.as_ref(), Some(&managed_mesh_child_handle(&object.id, state)));
    assert_eq!((state.vertices.len(), state.halfedges.len(), state.faces.len()), (71, 309, 57));
    if std::env::var("EXPORT_LOWPOLY_FOREST_DSL").ok().as_deref() == Some("1") {
        eprintln!("LOWPOLY_FOREST_DSL_START");
        eprintln!("{body}");
        eprintln!("LOWPOLY_FOREST_DSL_END");
    }
}
