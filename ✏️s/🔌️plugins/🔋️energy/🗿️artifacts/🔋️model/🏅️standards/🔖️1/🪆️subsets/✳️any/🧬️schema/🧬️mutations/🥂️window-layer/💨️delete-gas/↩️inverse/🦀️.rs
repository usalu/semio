//! ↩️ Inverse for `DeleteGasMaterial`, always computed from BASE.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::DeleteGasMaterial, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::DeleteGasMaterial> + From<crate::CreateGasMaterial>,
{
    Ok((|| {
    let Some(index) = base.model.gas_materials.iter().position(|item| item.id == payload.id) else {
        return Vec::new();
    };
    if base.model.constructions.iter().any(|construction| construction.layer_material_ids.contains(&payload.id)) {
        return Vec::new();
    }
    let existing = &base.model.gas_materials[index];
    vec![vocabulary::create_gas_material(
        index as u32,
        existing.id,
        existing.name.clone(),
        existing.thickness_m,
        existing.gas,
    )]
    })())
}
//#endregion 🔖️Inverse
