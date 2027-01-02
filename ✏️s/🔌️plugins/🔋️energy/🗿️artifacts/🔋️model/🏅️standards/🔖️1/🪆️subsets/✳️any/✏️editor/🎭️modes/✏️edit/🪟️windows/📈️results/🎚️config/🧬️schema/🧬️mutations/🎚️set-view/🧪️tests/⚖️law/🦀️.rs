//! ⚖️ `set-view` (energy results window): the inverse diffs sum to the negative of the forward diff (L3).

use super::*;

/// ⚖️ Changing the view restates the slot and the inverse reads the previous view back from `base`.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let base = EnergyResultsWindowConfig::default();
    let view = ResultsViewState { section: "peaks".into(), electricity_per_kwh: 0.0, price_presence: 1, currency: "CHF".into(), parametric_journal: format!("q~{}~1~|r~0", "07".repeat(32)), ..base.view.clone() };
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&EnergyResultsWindowConfigMutation::SetView(SetView { view }), &base).await;
}

#[test]
fn oversized_journal_has_no_admitted_diff() {
    use protocol::ColdMutationKind;
    let base = EnergyResultsWindowConfig::default();
    let view = ResultsViewState { parametric_journal: "é".repeat(4097), ..base.view.clone() };
    let outcome = SetView { view }.diff(&base);
    assert!(matches!(outcome.admit(), protocol::MutationAdmission::Refused(_)));
}
