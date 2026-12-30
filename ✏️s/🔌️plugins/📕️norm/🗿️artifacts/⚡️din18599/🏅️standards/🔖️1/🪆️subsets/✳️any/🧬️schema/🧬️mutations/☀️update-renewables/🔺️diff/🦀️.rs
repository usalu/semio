//! 🔺️ `update-renewables` sparse diff.

use crate::update_renewables::UpdateRenewables;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599RenewablesPatch, Din18599RenewablesPatchPvMonthlyValue, Din18599RenewablesPatchHeatLedCogenerationValue, Din18599RenewablesPatchWindProductionValue};

pub fn diff(payload: &UpdateRenewables, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {

    if base.renewables == payload.new_renewables {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "renewables already has this value.");
    }
    let (old, new) = (&base.renewables, &payload.new_renewables);
    protocol::MutationOutcome::new(Din18599Diff {
        renewables: Some(Din18599RenewablesPatch {
            pv_monthly: (old.pv_monthly != new.pv_monthly).then(|| Din18599RenewablesPatchPvMonthlyValue { value: new.pv_monthly.clone() }),
            heat_led_cogeneration: (old.heat_led_cogeneration != new.heat_led_cogeneration).then(|| Din18599RenewablesPatchHeatLedCogenerationValue { value: new.heat_led_cogeneration.clone() }),
            wind_production: (old.wind_production != new.wind_production).then(|| Din18599RenewablesPatchWindProductionValue { value: new.wind_production.clone() }),
            pv_area_m2: (old.pv_area_m2 != new.pv_area_m2).then(|| new.pv_area_m2.clone()),
            pv_efficiency: (old.pv_efficiency != new.pv_efficiency).then(|| new.pv_efficiency.clone()),
            solar_thermal_kwh_a: (old.solar_thermal_kwh_a != new.solar_thermal_kwh_a).then(|| new.solar_thermal_kwh_a.clone()),
        }),
        ..Default::default()
    })
}
