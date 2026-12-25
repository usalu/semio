//! 🔺️ Sparse diff builder for `CreatePvSystem` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
/// 📏️ Whether any numeric field lies outside its authored bounds.
pub fn inadmissible(payload: &super::CreatePvSystem) -> bool {
    let positive = |value: f64| value.is_finite() && value > 0.0;
    let fraction = |value: f64| value > 0.0 && value <= 1.0;
    !positive(payload.dc_capacity_w) || !positive(payload.area_m2) || !(0.0..=90.0).contains(&payload.tilt_deg) || !(0.0..=360.0).contains(&payload.azimuth_deg) || !fraction(payload.module_efficiency) || !fraction(payload.inverter_efficiency) || !payload.temperature_coefficient.is_finite() || !positive(payload.faiman_heat_loss_constant_w_m2k) || !(payload.faiman_heat_loss_wind_w_s_m3k.is_finite() && payload.faiman_heat_loss_wind_w_s_m3k >= 0.0)
}

pub fn diff(payload: &super::CreatePvSystem, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.pv_systems.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("PV system {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.pv_systems.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} pv_systems.", payload.index, base.model.pv_systems.len()), [payload.id.0.to_string()]);
    }
    if inadmissible(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A PV system needs a positive capacity and area, a tilt of 0 to 90 degrees, an azimuth of 0 to 360 degrees, efficiencies above 0 up to 1 and admissible thermal parameters.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { pv_systems: Rows::inserting(payload.index as usize, crate::model::PvSystemAssignment {
            id: payload.id,
            dc_capacity_w: payload.dc_capacity_w,
            area_m2: payload.area_m2,
            tilt_deg: payload.tilt_deg,
            azimuth_deg: payload.azimuth_deg,
            module_efficiency: payload.module_efficiency,
            inverter_efficiency: payload.inverter_efficiency,
            temperature_coefficient: payload.temperature_coefficient,
            faiman_heat_loss_constant_w_m2k: payload.faiman_heat_loss_constant_w_m2k,
            faiman_heat_loss_wind_w_s_m3k: payload.faiman_heat_loss_wind_w_s_m3k,
            mounting: payload.mounting,

        }), ..Default::default() }))
}
//#endregion 🔖️Diff
