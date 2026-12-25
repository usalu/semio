use super::*;

#[semio_framework_async_macros::async_test]
async fn create_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_ifc2x3_cobie_viewer();
    assert_eq!(def.role, semio_plugin::AppRole::Viewer);
    assert_eq!(def.dialect, IFC2X3_COBIE_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Ifc2x3CobieViewer as ArtifactViewer>::DIALECT, IFC2X3_COBIE_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_never_mutates_the_document_or_draft_store() {
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::assert_viewer_never_mutates::<Ifc2x3CobieViewer>(semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
}

#[semio_framework_async_macros::async_test]
async fn own_selected_inspector_is_readonly_and_topology_backed(){let definition=create_ifc2x3_cobie_viewer();assert!(definition.interactions.iter().any(|domain|domain.id==inspector::DOMAIN));let window=definition.window_kinds.iter().find(|window|window.body_key==inspector::BODY_KEY).unwrap();assert!(window.actions.is_empty());}

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<Ifc2x3CobieViewer>>(create_ifc2x3_cobie_viewer).await;
}
