//! ⚖️ `show-view` (editor 3d window) — the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ Plan and 3d, from a fresh window, a moved one and a plan that remembers a 3d pose.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let preset = EnergyModelCameraPose { position: [4.0, 3.0, 12.7], target: [4.0, 3.0, 0.0], zoom: 50.0 };
    let moved = EnergyModelWindowConfig { camera: Some(EnergyModelCameraPose::default()), ..Default::default() };
    let (camera, view) = ShowView { plan: true, preset }.applied(&moved);
    let planned = EnergyModelWindowConfig { camera: Some(camera), view, ..Default::default() };
    for base in [EnergyModelWindowConfig::default(), moved, planned] {
        for plan in [true, false] {
            protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelWindowConfigMutation::ShowView(ShowView { plan, preset }), &base).await;
        }
    }
}
