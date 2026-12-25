//! ↩️ Inverse for `DeleteDoor` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::DeleteDoor, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::DeleteDoor> + From<crate::CreateDoor>,
{
    Ok((|| {
    let Some((index, existing)) = base.model.doors.iter().enumerate().find(|(_, item)| item.id == payload.id) else {
        return Vec::new();
    };
    vec![vocabulary::create_door(existing.id, existing.name.clone(), existing.surface_id, existing.construction_id, existing.area_m2, existing.height_m, existing.sill_height_m, existing.vertices_m.clone(), Some(index as u32))]
    })())
}
//#endregion 🔖️Inverse
