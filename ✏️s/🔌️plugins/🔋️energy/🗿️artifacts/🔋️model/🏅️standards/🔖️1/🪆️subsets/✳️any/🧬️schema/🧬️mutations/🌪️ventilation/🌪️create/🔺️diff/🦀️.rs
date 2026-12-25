//! 🔺️ Sparse diff builder for `CreateMechanicalVentilation` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateMechanicalVentilation, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.mechanical_ventilations.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Mechanical Ventilation {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.mechanical_ventilations.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} mechanical_ventilations.", payload.index, base.model.mechanical_ventilations.len()), [payload.id.0.to_string()]);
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
    if !(payload.design_flow_m3_s.is_finite() && payload.design_flow_m3_s >= 0.0)
        || !(payload.fan_total_efficiency > 0.0 && payload.fan_total_efficiency <= 1.0)
        || !(payload.fan_delta_pressure_pa.is_finite() && payload.fan_delta_pressure_pa >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Mechanical Ventilation {}: flow and fan pressure rise must be finite non-negative values and the fan efficiency must lie in (0, 1].", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { mechanical_ventilations: Rows::inserting(payload.index as usize, crate::model::MechanicalVentilation {
            id: payload.id,
            zone_id: payload.zone_id,
            schedule_id: payload.schedule_id,
            design_flow_m3_s: payload.design_flow_m3_s,
            fan_total_efficiency: payload.fan_total_efficiency,
            fan_delta_pressure_pa: payload.fan_delta_pressure_pa,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
