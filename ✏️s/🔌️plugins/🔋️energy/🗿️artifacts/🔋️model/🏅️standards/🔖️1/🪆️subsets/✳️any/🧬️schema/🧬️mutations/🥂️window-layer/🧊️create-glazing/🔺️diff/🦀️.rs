//! 🔺️ Sparse diff builder for `CreateGlazingMaterial`, built from the payload and BASE.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
/// 📏️ Whether any numeric field lies outside its authored bounds.
pub fn inadmissible(payload: &super::CreateGlazingMaterial) -> bool {
    let fractions = [payload.solar_transmittance, payload.solar_reflectance_front, payload.solar_reflectance_back, payload.visible_transmittance, payload.visible_reflectance_front, payload.visible_reflectance_back, payload.infrared_transmittance, payload.infrared_emissivity_front, payload.infrared_emissivity_back];
    [payload.thickness_m, payload.conductivity_w_m_k].iter().any(|value| !value.is_finite() || *value <= 0.0) || fractions.iter().any(|value| !(0.0..=1.0).contains(value))
}

pub fn diff(payload: &super::CreateGlazingMaterial, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.glazing_materials.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("GlazingMaterial {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.glazing_materials.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the list of {}.", payload.index, base.model.glazing_materials.len()), [payload.id.0.to_string()]);
    }
    if inadmissible(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A glazing material needs a positive thickness and conductivity and optical fractions of 0 to 1.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { glazing_materials: Rows::inserting(payload.index as usize, crate::model::GlazingMaterial {
            id: payload.id,
            name: payload.name.clone(),
            thickness_m: payload.thickness_m,
            conductivity_w_m_k: payload.conductivity_w_m_k,
            solar_transmittance: payload.solar_transmittance,
            solar_reflectance_front: payload.solar_reflectance_front,
            solar_reflectance_back: payload.solar_reflectance_back,
            visible_transmittance: payload.visible_transmittance,
            visible_reflectance_front: payload.visible_reflectance_front,
            visible_reflectance_back: payload.visible_reflectance_back,
            infrared_transmittance: payload.infrared_transmittance,
            infrared_emissivity_front: payload.infrared_emissivity_front,
            infrared_emissivity_back: payload.infrared_emissivity_back,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
