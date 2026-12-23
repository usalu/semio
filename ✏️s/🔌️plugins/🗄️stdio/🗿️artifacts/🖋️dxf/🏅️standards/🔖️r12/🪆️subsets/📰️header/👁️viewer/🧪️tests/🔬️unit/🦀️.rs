use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
#[allow(unused_imports)]
use crate::standards::v_r12::subsets::any::schema::mutations::DxfMutation;
#[allow(unused_imports)]
use crate::standards::v_r12::subsets::any::schema::snapshot::DxfSnapshot;
#[allow(unused_imports)]
use crate::viewer::dxf::modes::view;
#[allow(unused_imports)]
use crate::viewer::dxf::modes::view::windows::main;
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
use crate::viewer::dxf::*;

#[semio_framework_async_macros::async_test]
async fn create_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_dxf_any_viewer();
    assert_eq!(def.role, semio_plugin::AppRole::Viewer);
    assert_eq!(def.dialect, DXF_ANY_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<DxfAnyViewer as ArtifactViewer>::DIALECT, DXF_ANY_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_never_mutates_the_document_or_draft_store() {
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::assert_viewer_never_mutates::<DxfAnyViewer>(semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
}

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<DxfAnyViewer>>(create_dxf_any_viewer).await;
}
