//! ↩️ Inverse for `CreateGasMaterial`, always computed from BASE.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateGasMaterial, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateGasMaterial> + From<crate::DeleteGasMaterial>,
{
    Ok((|| {
    if base.model.gas_materials.iter().any(|item| item.id == payload.id) || payload.index as usize > base.model.gas_materials.len() || super::diff::inadmissible(payload) {
        return Vec::new();
    }
    vec![vocabulary::delete_gas_material(payload.id)]
    })())
}
//#endregion 🔖️Inverse
