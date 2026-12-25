//! ⚖️ `restore-view` (editor 3d window) — the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ A restore restates camera and view state and the inverse reads both from `base`.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let pose = EnergyModelCameraPose::default();
    let base = EnergyModelWindowConfig { camera: Some(pose), view: EnergyModelViewState { plan: true, revision: 3, saved: Some(pose), ..Default::default() }, ..Default::default() };
    for (camera, view) in [(None, EnergyModelViewState::default()), (base.camera, base.view)] {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelWindowConfigMutation::RestoreView(RestoreView { camera, view }), &base).await;
    }
}
