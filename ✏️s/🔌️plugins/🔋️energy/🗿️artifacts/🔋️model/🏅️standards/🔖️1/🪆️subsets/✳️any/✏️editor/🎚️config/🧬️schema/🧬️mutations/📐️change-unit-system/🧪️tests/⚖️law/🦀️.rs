//! ⚖️ `change-unit-system` — the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ Switching units diffs only `unitSystem`; the inverse reads the old system back.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let base = EnergyModelConfig { unit_system: "ip".into(), ..EnergyModelConfig::default() };
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelConfigMutation::ChangeUnitSystem(ChangeUnitSystem { system: "si".into() }), &base).await;
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelConfigMutation::ChangeUnitSystem(ChangeUnitSystem { system: "ip".into() }), &base).await;
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelConfigMutation::ChangeUnitSystem(ChangeUnitSystem { system: "ip".into() }), &EnergyModelConfig::default()).await;
}
