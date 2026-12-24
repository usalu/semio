//! ↩️ Inverse for `DeleteGlazingMaterial`, always computed from BASE.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::DeleteGlazingMaterial, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::DeleteGlazingMaterial> + From<crate::CreateGlazingMaterial>,
{
    Ok((|| {
    let Some(index) = base.model.glazing_materials.iter().position(|item| item.id == payload.id) else {
        return Vec::new();
    };
    if base.model.constructions.iter().any(|construction| construction.layer_material_ids.contains(&payload.id)) {
        return Vec::new();
    }
    let existing = &base.model.glazing_materials[index];
    vec![vocabulary::create_glazing_material(
        index as u32,
        existing.id,
        existing.name.clone(),
        existing.thickness_m,
        existing.conductivity_w_m_k,
        existing.solar_transmittance,
        existing.solar_reflectance_front,
        existing.solar_reflectance_back,
        existing.visible_transmittance,
        existing.visible_reflectance_front,
        existing.visible_reflectance_back,
        existing.infrared_transmittance,
        existing.infrared_emissivity_front,
        existing.infrared_emissivity_back,
    )]
    })())
}
//#endregion 🔖️Inverse
