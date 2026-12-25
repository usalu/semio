use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
use crate::viewer::*;

#[semio_framework_async_macros::async_test]
async fn create_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_semio_presentation_viewer();
    assert_eq!(def.role, semio_plugin::AppRole::Viewer);
    assert_eq!(def.dialect, SEMIO_PRESENTATION_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<SemioPresentationViewer as ArtifactViewer>::DIALECT, SEMIO_PRESENTATION_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_never_mutates_the_document_or_draft_store() {
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::assert_viewer_never_mutates::<SemioPresentationViewer>(semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
}

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<SemioPresentationViewer>>(create_semio_presentation_viewer).await;
}
