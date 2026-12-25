//! 🔺️ Sparse diff builder for `CreateSolarThermalSystem` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateSolarThermalSystem, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.solar_thermal_systems.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Solar thermal system {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.solar_thermal_systems.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} solar_thermal_systems.", payload.index, base.model.solar_thermal_systems.len()), [payload.id.0.to_string()]);
    }
    if !((payload.collector_area_m2.is_finite() && payload.collector_area_m2 > 0.0) && (payload.efficiency > 0.0 && payload.efficiency <= 1.0) && (payload.storage_volume_m3.is_finite() && payload.storage_volume_m3 > 0.0) && (0.0..=90.0).contains(&payload.tilt_deg) && (0.0..=360.0).contains(&payload.azimuth_deg)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Solar thermal system {}: area and volume must be positive and finite, efficiency in (0, 1], tilt in [0, 90] and azimuth in [0, 360] degrees.", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { solar_thermal_systems: Rows::inserting(payload.index as usize, crate::model::SolarThermalConfig { id: payload.id, collector_area_m2: payload.collector_area_m2, efficiency: payload.efficiency, storage_volume_m3: payload.storage_volume_m3, tilt_deg: payload.tilt_deg, azimuth_deg: payload.azimuth_deg }), ..Default::default() }))
}
//#endregion 🔖️Diff
