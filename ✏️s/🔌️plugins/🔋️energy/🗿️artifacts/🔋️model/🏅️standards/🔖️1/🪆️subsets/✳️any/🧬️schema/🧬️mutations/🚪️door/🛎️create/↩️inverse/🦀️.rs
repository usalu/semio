//! ↩️ Inverse for `CreateDoor` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateDoor, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateDoor> + From<crate::DeleteDoor>,
{
    Ok((|| {
    let outcome = super::diff::diff(payload, base);
    if outcome.diff() == &Default::default() {
        return Vec::new();
    }
    vec![vocabulary::delete_door(payload.id)]
    })())
}
//#endregion 🔖️Inverse
