//! 🔺️ Sparse diff builder for `CreateLightingGain` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateLightingGain, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.lighting.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Lighting Gain {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.lighting.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} lighting.", payload.index, base.model.lighting.len()), [payload.id.0.to_string()]);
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
    if !((payload.watts_per_area.is_finite() && payload.watts_per_area >= 0.0) && (0.0..=1.0).contains(&payload.radiant_fraction) && (0.0..=1.0).contains(&payload.visible_fraction) && (0.0..=1.0).contains(&payload.return_air_fraction)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Lighting Gain {}: power density must be finite and non-negative and every fraction in [0, 1].", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { lighting: Rows::inserting(payload.index as usize, crate::model::LightingGain {
            id: payload.id,
            zone_id: payload.zone_id,
            schedule_id: payload.schedule_id,
            watts_per_area: payload.watts_per_area,
            radiant_fraction: payload.radiant_fraction,
            visible_fraction: payload.visible_fraction,
            return_air_fraction: payload.return_air_fraction,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
