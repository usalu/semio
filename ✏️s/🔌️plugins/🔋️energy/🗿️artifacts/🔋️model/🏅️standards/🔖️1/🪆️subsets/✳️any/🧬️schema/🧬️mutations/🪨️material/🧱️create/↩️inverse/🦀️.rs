//! ↩️ Inverse for `CreateMaterial` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateMaterial, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateMaterial> + From<crate::DeleteMaterial>,
{
    Ok((|| {
    if base.model.materials.iter().any(|item| item.id == payload.id) || payload.index as usize > base.model.materials.len() || !((payload.thickness_m.is_finite() && payload.thickness_m > 0.0) && (payload.conductivity_w_m_k.is_finite() && payload.conductivity_w_m_k > 0.0) && (payload.density_kg_m3.is_finite() && payload.density_kg_m3 > 0.0) && (payload.specific_heat_j_kg_k.is_finite() && payload.specific_heat_j_kg_k > 0.0) && (0.0..=1.0).contains(&payload.thermal_absorptance) && (0.0..=1.0).contains(&payload.solar_absorptance) && (0.0..=1.0).contains(&payload.visible_absorptance)) {
        return Vec::new();
    }
    vec![vocabulary::delete_material(payload.id)]

    })())
}
//#endregion 🔖️Inverse
