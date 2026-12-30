//! 🌦️ One typed month of the climate: the edit changes that value and the climate table derived from it and nothing else, and undo restores the document.

use crate::mutation_bridge::{apply_din18599_mutation, inverse_din18599_mutation};
use crate::*;
use semio_framework_value::DslValue;
use semio_s_artifact_norm_din18599_model::{din18599_climate_table_child, Din18599Snapshot};
use semio_s_plugin_norm_app_surface::NormEdit;

fn typed(list: &str, month: usize, value: f64) -> NormEdit {
    NormEdit::SetField { path: format!("climate.{list}[{month}]"), value: DslValue::float(value) }
}

#[semio_framework_async_macros::async_test]
async fn a_typed_month_changes_only_its_own_value_and_undo_restores_it() {
    let base = Din18599Snapshot::default();
    for month in 0..12 {
        for list in ["thetaEC", "gHWM2"] {
            let mut expected = base.clone();
            let held = if list == "thetaEC" { &mut expected.climate.theta_e_c[month] } else { &mut expected.climate.g_h_w_m2[month] };
            *held += 1.25;
            let value = *held;
            expected.climate_table = din18599_climate_table_child(&expected.climate);
            let steps = resolve_edit(&base, &typed(list, month, value)).expect("resolved");
            assert!(matches!(steps.as_slice(), [Din18599Mutation::UpdateClimate(_)]), "{list}[{month}]: {steps:?}");
            let (after, messages) = apply_din18599_mutation(&base, &steps[0]).expect("applied");
            assert_eq!((&after, messages.is_empty()), (&expected, true), "{list}[{month}]");
            let restored = inverse_din18599_mutation(&steps[0], &base).expect("inverse").iter().rev().fold(after, |held, step| apply_din18599_mutation(&held, step).expect("undone").0);
            assert_eq!(restored, base, "{list}[{month}]");
            semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&steps[0], &base).await;
        }
    }
}

#[test]
fn a_month_outside_its_limits_or_beyond_december_is_refused() {
    let base = Din18599Snapshot::default();
    for (list, value) in [("thetaEC", -60.5), ("thetaEC", 60.5), ("gHWM2", -0.5), ("gHWM2", 600.5)] {
        assert!(resolve_edit(&base, &typed(list, 0, value)).is_err(), "{list} = {value}");
    }
    for (list, value) in [("thetaEC", -60.0), ("thetaEC", 60.0), ("gHWM2", 0.0), ("gHWM2", 600.0)] {
        assert!(resolve_edit(&base, &typed(list, 0, value)).is_ok(), "{list} = {value}");
        assert!(resolve_edit(&base, &typed(list, 12, value)).is_err(), "{list} has twelve months");
    }
    assert!(resolve_edit(&base, &NormEdit::InsertItem { path: "climate.thetaEC".into(), index: 0, value: Some(DslValue::float(1.0)) }).is_err());
    assert!(resolve_edit(&base, &NormEdit::RemoveItem { path: "climate.thetaEC".into(), index: 0 }).is_err());
}
