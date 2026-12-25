use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
#[allow(unused_imports)]
use crate::schema::mutations::SemioObjectMutation;
#[allow(unused_imports)]
use crate::schema::snapshot::SemioObjectSnapshot;
#[allow(unused_imports)]
use crate::viewer::modes::view;
#[allow(unused_imports)]
use crate::viewer::modes::view::windows::main;
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_plugin::ArtifactView;
#[allow(unused_imports)]
use semio_plugin::ConfigView;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::Fault;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_plugin::NoConfig;
#[allow(unused_imports)]
use semio_plugin::NoConfigMutation;
#[allow(unused_imports)]
use semio_plugin::NoPresence;
#[allow(unused_imports)]
use semio_plugin::NoPresenceMutation;
#[allow(unused_imports)]
use semio_plugin::NoTransient;
#[allow(unused_imports)]
use semio_plugin::NoTransientMutation;
#[allow(unused_imports)]
use semio_framework_artifact_reference::StandardId;
#[allow(unused_imports)]
use semio_framework_artifact_reference::SubsetId;
#[allow(unused_imports)]
use semio_plugin::ViewEmit;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::viewer::*;

#[semio_framework_async_macros::async_test]
async fn create_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_semio_object_viewer();
    assert_eq!(def.role, semio_plugin::AppRole::Viewer);
    assert_eq!(def.dialect, SEMIO_OBJECT_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<SemioObjectViewer as ArtifactViewer>::DIALECT, SEMIO_OBJECT_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_never_mutates_the_document_or_draft_store() {
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::assert_viewer_never_mutates::<SemioObjectViewer>(semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
}

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<SemioObjectViewer>>(create_semio_object_viewer).await;
}
