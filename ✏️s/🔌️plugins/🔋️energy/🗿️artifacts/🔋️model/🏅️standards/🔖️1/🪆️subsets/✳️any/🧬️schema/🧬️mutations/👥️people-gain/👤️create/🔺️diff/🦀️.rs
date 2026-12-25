//! 🔺️ Sparse diff builder for `CreatePeopleGain` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreatePeopleGain, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.people.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("People Gain {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.people.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} people.", payload.index, base.model.people.len()), [payload.id.0.to_string()]);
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
    if !(base.model.schedules.constants.iter().any(|schedule| schedule.id == payload.activity_schedule_id)
        || base.model.schedules.daily.iter().any(|schedule| schedule.id == payload.activity_schedule_id)
        || base.model.schedules.weekly.iter().any(|schedule| schedule.id == payload.activity_schedule_id)
        || base.model.schedules.annual.iter().any(|schedule| schedule.id == payload.activity_schedule_id)
        || base.model.schedules.time_series.iter().any(|schedule| schedule.id == payload.activity_schedule_id))
    {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Schedule {} does not exist.", payload.activity_schedule_id.0), [payload.activity_schedule_id.0.to_string()]);
    }
    if !payload.people_per_area.is_finite() || payload.people_per_area < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("People Gain {}: occupant density (people/m²) must be a finite non-negative value, got {}.", payload.id.0, payload.people_per_area), [payload.id.0.to_string()]);
    }
    if ![payload.sensible_fraction, payload.latent_fraction, payload.radiant_fraction].iter().all(|fraction| (0.0..=1.0).contains(fraction)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("People Gain {}: sensible, latent and radiant fractions must lie in [0, 1].", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { people: Rows::inserting(payload.index as usize, crate::model::PeopleGain {
            id: payload.id,
            zone_id: payload.zone_id,
            schedule_id: payload.schedule_id,
            activity_schedule_id: payload.activity_schedule_id,
            people_per_area: payload.people_per_area,
            sensible_fraction: payload.sensible_fraction,
            latent_fraction: payload.latent_fraction,
            radiant_fraction: payload.radiant_fraction,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
