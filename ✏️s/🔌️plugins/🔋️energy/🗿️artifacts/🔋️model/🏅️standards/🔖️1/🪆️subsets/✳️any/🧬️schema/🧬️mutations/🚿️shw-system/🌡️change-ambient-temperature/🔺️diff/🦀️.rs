//! 🔺️ Sparse diff builder for `ChangeShwSystemAmbientTemperature` — built straight from the payload and BASE.

use crate::diff::{ModelPatch, ReferenceEnergyModelDiff as EnergyModelDiff, ShwSystemConfigPatch};
use crate::diff_patch::Rows;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
/// 🚫️ Whether the authored value is outside its bounds.
pub fn inadmissible(value: f64) -> bool {
    !value.is_finite()
}

pub fn diff(payload: &super::ChangeShwSystemAmbientTemperature, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.shw_systems.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Service hot water system {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if inadmissible(payload.new_ambient_temperature_c) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Service hot water system {}: temperature around the tank (°C) must be finite, got {}.", payload.id.0, payload.new_ambient_temperature_c), [payload.id.0.to_string()]);
    }
    if existing.ambient_temperature_c == payload.new_ambient_temperature_c {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Service hot water system {} already carries this value: {}.", payload.id.0, payload.new_ambient_temperature_c));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { shw_systems: Rows::modifying(ShwSystemConfigPatch { ambient_temperature_c: Some(payload.new_ambient_temperature_c), ..ShwSystemConfigPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
