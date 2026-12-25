//! ↩️ Inverse for `CreateSpace` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateSpace, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateSpace> + From<crate::DeleteSpace>,
{
    Ok((|| {
    if base.model.spaces.iter().any(|item| item.name == payload.name) || base.model.spaces.iter().any(|item| item.id == payload.id) || payload.name.trim().is_empty() || !base.model.zones.iter().any(|item| item.id == payload.zone_id) || !payload.floor_area_m2.is_finite() || payload.floor_area_m2 < 0.0 {
        return Vec::new();
    }
    if payload.index.is_some_and(|index| index as usize > base.model.spaces.len()) {
        return Vec::new();
    }
    vec![vocabulary::delete_space(payload.id)]

    })())
}
//#endregion 🔖️Inverse
