//! ⚖️ `set-view` (energy results window): the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ Changing the view restates the slot and the inverse reads the previous view back from `base`.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let base = EnergyResultsWindowConfig::default();
    let view = ResultsViewState { section: "peaks".into(), electricity_per_kwh: 0.31, currency: "CHF".into(), ..base.view.clone() };
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyResultsWindowConfigMutation::SetView(SetView { view }), &base).await;
}
