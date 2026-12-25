//! ⚖️ `change-parametric-hold` — the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ Holding and releasing diff only `parametricHold`; the inverse reads the old holder back.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let held = EnergyModelConfig { parametric_hold: "results".into(), ..EnergyModelConfig::default() };
    for (window, base) in [("", &held), ("results", &held), ("other", &EnergyModelConfig::default())] {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelConfigMutation::ChangeParametricHold(ChangeParametricHold { window: window.into() }), base).await;
    }
}
