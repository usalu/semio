//! ↩️ Inverse for `CreateSurface` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateSurface, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateSurface> + From<crate::DeleteSurface>,
{
    Ok((|| {
    if base.model.surfaces.iter().any(|item| item.id == payload.id)
        || crate::model::OutsideBoundary::from_parts(payload.boundary, payload.interzone_surface_id).is_none_or(|boundary| !super::diff::encloses(&super::diff::built(payload, boundary)))
        || payload.name.trim().is_empty()
        || !base.model.zones.iter().any(|item| item.id == payload.zone_id)
        || !base.model.constructions.iter().any(|item| item.id == payload.construction_id)
        || payload.vertices_m.len() < 3
        || payload.interzone_surface_id.is_some_and(|partner| partner == payload.id || !base.model.surfaces.iter().any(|item| item.id == partner))
        || payload.multiplier == 0
    {
        return Vec::new();
    }
    if payload.index.is_some_and(|index| index as usize > base.model.surfaces.len()) {
        return Vec::new();
    }
    vec![vocabulary::delete_surface(payload.id)]

    })())
}
//#endregion 🔖️Inverse
