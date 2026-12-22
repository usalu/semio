//! 🧪️ Exercises the cross-crate duplicate creation admission handoff.

use semio_hub_route_models::artifact_creation::{await_artifact_creation_http_admission_v1,ArtifactCreationHttpAdmissionV1,ArtifactCreationHttpControlV1,ArtifactCreationHttpPendingV1,ArtifactCreationHttpTaskOwnerV1};
use std::sync::Arc;

#[tokio::test]
async fn duplicate_creation_observes_the_original_reservation_retirement() {
    let owner = Arc::new(ArtifactCreationHttpTaskOwnerV1::new());
    let control = Arc::new(ArtifactCreationHttpControlV1::new());
    let first = owner.reserve("same".into(), control.clone());
    let second = owner.reserve("same".into(), control);
    let ArtifactCreationHttpAdmissionV1::Owner(reservation) = first else { panic!("first request must own the reservation") };
    let ArtifactCreationHttpAdmissionV1::Join(pending) = second else { panic!("duplicate request must join") };
    let pending: &ArtifactCreationHttpPendingV1 = pending.as_ref();
    drop(reservation);
    assert_eq!(await_artifact_creation_http_admission_v1(pending).await, Some(2));
}

#[test]
fn admin_route_reexports_the_owned_handler() {
    assert_eq!(crate::admin::admin_overview as *const (), semio_hub_admin_routes::admin_overview as *const ());
}
