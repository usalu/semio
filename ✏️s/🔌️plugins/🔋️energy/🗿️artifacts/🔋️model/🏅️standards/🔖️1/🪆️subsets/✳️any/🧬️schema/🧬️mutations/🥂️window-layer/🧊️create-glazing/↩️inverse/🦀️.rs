//! ↩️ Inverse for `CreateGlazingMaterial`, always computed from BASE.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateGlazingMaterial, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateGlazingMaterial> + From<crate::DeleteGlazingMaterial>,
{
    Ok((|| {
    if base.model.glazing_materials.iter().any(|item| item.id == payload.id) || payload.index as usize > base.model.glazing_materials.len() || super::diff::inadmissible(payload) {
        return Vec::new();
    }
    vec![vocabulary::delete_glazing_material(payload.id)]
    })())
}
//#endregion 🔖️Inverse
