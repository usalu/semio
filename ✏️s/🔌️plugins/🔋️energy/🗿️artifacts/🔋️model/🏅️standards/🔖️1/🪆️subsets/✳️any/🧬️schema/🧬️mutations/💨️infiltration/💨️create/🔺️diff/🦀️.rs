//! 🔺️ Sparse diff builder for `CreateInfiltration` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateInfiltration, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.infiltrations.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Infiltration {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.infiltrations.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} infiltrations.", payload.index, base.model.infiltrations.len()), [payload.id.0.to_string()]);
    }
    if !base.model.zones.iter().any(|zone| zone.id == payload.zone_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone {} does not exist.", payload.zone_id.0), [payload.zone_id.0.to_string()]);
    }
    if !(base.model.schedules.constants.iter().any(|schedule| schedule.id == payload.schedule_id)
        || base.model.schedules.daily.iter().any(|schedule| schedule.id == payload.schedule_id)
        || base.model.schedules.weekly.iter().any(|schedule| schedule.id == payload.schedule_id)
        || base.model.schedules.annual.iter().any(|schedule| schedule.id == payload.schedule_id)
        || base.model.schedules.time_series.iter().any(|schedule| schedule.id == payload.schedule_id))
    {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Schedule {} does not exist.", payload.schedule_id.0), [payload.schedule_id.0.to_string()]);
    }
    if !(payload.design_flow_ach.is_finite() && payload.design_flow_ach >= 0.0)
        || !(payload.flow_per_exterior_area_m3_s_m2.is_finite() && payload.flow_per_exterior_area_m3_s_m2 >= 0.0)
        || !(payload.effective_leakage_area_m2.is_finite() && payload.effective_leakage_area_m2 >= 0.0)
        || !(payload.stack_height_m.is_finite() && payload.stack_height_m >= 0.0)
        || !(payload.constant_term_coefficient.is_finite() && payload.constant_term_coefficient >= 0.0)
        || !(payload.temperature_term_coefficient.is_finite() && payload.temperature_term_coefficient >= 0.0)
        || !(payload.velocity_term_coefficient.is_finite() && payload.velocity_term_coefficient >= 0.0)
        || !(payload.velocity_squared_term_coefficient.is_finite() && payload.velocity_squared_term_coefficient >= 0.0)
        || !(payload.discharge_coefficient.is_finite() && payload.discharge_coefficient > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Infiltration {}: coefficients must be finite non-negative values and the discharge coefficient must be positive.", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { infiltrations: Rows::inserting(payload.index as usize, crate::model::Infiltration {
            id: payload.id,
            zone_id: payload.zone_id,
            schedule_id: payload.schedule_id,
            method: payload.method,
            design_flow_ach: payload.design_flow_ach,
            flow_per_exterior_area_m3_s_m2: payload.flow_per_exterior_area_m3_s_m2,
            effective_leakage_area_m2: payload.effective_leakage_area_m2,
            discharge_coefficient: payload.discharge_coefficient,
            stack_height_m: payload.stack_height_m,
            constant_term_coefficient: payload.constant_term_coefficient,
            temperature_term_coefficient: payload.temperature_term_coefficient,
            velocity_term_coefficient: payload.velocity_term_coefficient,
            velocity_squared_term_coefficient: payload.velocity_squared_term_coefficient,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
