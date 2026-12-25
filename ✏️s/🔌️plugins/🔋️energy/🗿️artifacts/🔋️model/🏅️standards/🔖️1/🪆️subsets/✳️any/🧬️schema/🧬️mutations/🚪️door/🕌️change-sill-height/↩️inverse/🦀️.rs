//! ↩️ Inverse for `ChangeDoorSillHeight` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::ChangeDoorSillHeight, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::ChangeDoorSillHeight>,
{
    Ok((|| {
    let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {
        return Vec::new();
    };
    if super::diff::diff(payload, base).diff() == &Default::default() {
        return Vec::new();
    }
    vec![vocabulary::change_door_sill_height(payload.id, existing.sill_height_m)]
    })())
}
//#endregion 🔖️Inverse
