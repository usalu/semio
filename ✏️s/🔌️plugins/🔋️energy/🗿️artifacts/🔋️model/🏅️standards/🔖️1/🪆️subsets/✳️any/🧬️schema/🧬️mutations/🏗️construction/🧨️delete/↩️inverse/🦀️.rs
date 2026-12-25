//! ↩️ Inverse for `DeleteConstruction` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::DeleteConstruction, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::DeleteConstruction> + From<crate::CreateConstruction>,
{
    Ok((|| {
    let Some(index) = base.model.constructions.iter().position(|item| item.id == payload.id) else {
        return Vec::new();
    };
    if base.model.surfaces.iter().any(|surface| surface.construction_id == payload.id)
        || base.model.fenestrations.iter().any(|fenestration| fenestration.glazing_construction_id == Some(payload.id))
    {
        return Vec::new();
    }
    let existing = &base.model.constructions[index];
    vec![vocabulary::create_construction(index as u32, existing.id, existing.name.clone(), existing.layer_material_ids.clone())]

    })())
}
//#endregion 🔖️Inverse
