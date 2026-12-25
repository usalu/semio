//! ⚖️ `set-hidden-zones` (editor 3d window) — the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ Hiding, isolating and showing all restate the hidden set and the inverse reads the previous one from `base`.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let base = EnergyModelWindowConfig { hidden_zones: vec![2], ..Default::default() };
    for (hidden_zones, base) in [(vec![2, 3], &base), (Vec::new(), &base), (vec![1], &EnergyModelWindowConfig::default())] {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyModelWindowConfigMutation::SetHiddenZones(SetHiddenZones { hidden_zones }), base).await;
    }
}
