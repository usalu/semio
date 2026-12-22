use crate::SHOOTING_DIALECT;
use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
#[allow(unused_imports)]
use crate::viewer::shooting::modes::view;
#[allow(unused_imports)]
use crate::viewer::shooting::modes::view::windows::scene;
#[allow(unused_imports)]
use crate::{ShootingSnapshot, SHOOTING_DOCUMENT_SCHEMA};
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
use semio_plugin::ViewEmit;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::viewer::shooting::*;

#[semio_framework_async_macros::async_test]
async fn create_shooting_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_shooting_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, SHOOTING_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<ShootingViewer as ArtifactViewer>::DIALECT, SHOOTING_DIALECT);
}

#[test]
fn viewer_replay_catalog_requires_funding_and_retires_its_shared_semantic_issuer() {
    use semio_plugin::__value::retained_clone::RetainedCloneGrant;
    let demand = ShootingViewer::document_store_owners_source_demands().unwrap();
    let denied = match ShootingViewer::build_document_store_owners(RetainedCloneGrant::default()) {
        Some(Err(error)) => error,
        _ => panic!("unfunded viewer catalog must refuse without constructing owners"),
    };
    assert!(denied.owners.is_none());
    assert_eq!(denied.progress, Default::default());
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    assert!(demand.capacity_bytes <= grant.maximum_capacity_bytes && demand.copy_bytes <= grant.maximum_copy_bytes && demand.depth <= grant.maximum_depth);
    let (mut owners, progress) = match ShootingViewer::build_document_store_owners(grant) {
        Some(Ok(value)) => value,
        _ => panic!("funded viewer catalog must admit its original semantic issuer"),
    };
    assert_eq!(progress.retained_capacity_bytes, demand.capacity_bytes);
    assert!(owners.original_semantic_issuer_is_shared());
    for _ in 0..512 {
        if owners.uninstalled_owners_terminal_is_empty() { break; }
        owners.close_uninstalled_owners_step_cold(grant).unwrap();
    }
    assert!(owners.uninstalled_owners_terminal_is_empty());
}
