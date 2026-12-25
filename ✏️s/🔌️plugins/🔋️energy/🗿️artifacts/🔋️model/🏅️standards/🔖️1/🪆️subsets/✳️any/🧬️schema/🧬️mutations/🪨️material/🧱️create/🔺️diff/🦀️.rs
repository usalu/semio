//! 🔺️ Sparse diff builder for `CreateMaterial` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateMaterial, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.materials.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Material {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.materials.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} materials.", payload.index, base.model.materials.len()), [payload.id.0.to_string()]);
    }
    if !((payload.thickness_m.is_finite() && payload.thickness_m > 0.0) && (payload.conductivity_w_m_k.is_finite() && payload.conductivity_w_m_k > 0.0) && (payload.density_kg_m3.is_finite() && payload.density_kg_m3 > 0.0) && (payload.specific_heat_j_kg_k.is_finite() && payload.specific_heat_j_kg_k > 0.0) && (0.0..=1.0).contains(&payload.thermal_absorptance) && (0.0..=1.0).contains(&payload.solar_absorptance) && (0.0..=1.0).contains(&payload.visible_absorptance)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Material {}: thickness, conductivity, density and specific heat must be positive and finite and every absorptance in [0, 1].", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { materials: Rows::inserting(payload.index as usize, crate::model::Material {
            id: payload.id,
            name: payload.name.clone(),
            roughness: payload.roughness,
            thickness_m: payload.thickness_m,
            conductivity_w_m_k: payload.conductivity_w_m_k,
            density_kg_m3: payload.density_kg_m3,
            specific_heat_j_kg_k: payload.specific_heat_j_kg_k,
            thermal_absorptance: payload.thermal_absorptance,
            solar_absorptance: payload.solar_absorptance,
            visible_absorptance: payload.visible_absorptance,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
