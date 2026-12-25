//! ↩️ Inverse for `CreateFenestration` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateFenestration, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateFenestration> + From<crate::DeleteFenestration>,
{
    Ok((|| {
    if base.model.fenestrations.iter().any(|item| item.id == payload.id)
        || payload.name.trim().is_empty()
        || !base.model.surfaces.iter().any(|item| item.id == payload.surface_id)
        || payload.glazing_construction_id.is_some_and(|glazing| !base.model.constructions.iter().any(|item| item.id == glazing))
        || !payload.u_value_w_m2k.is_finite()
        || payload.u_value_w_m2k <= 0.0
        || !payload.shgc.is_finite()
        || !(0.0..=1.0).contains(&payload.shgc)
        || !payload.vlt.is_finite()
        || !(0.0..=1.0).contains(&payload.vlt)
        || !payload.area_m2.is_finite()
        || payload.area_m2 <= 0.0
        || !payload.height_m.is_finite()
        || payload.height_m <= 0.0
        || !payload.sill_height_m.is_finite()
        || payload.sill_height_m < 0.0
        || ![payload.frame_conductance_w_k, payload.divider_conductance_w_k, payload.overhang_depth_m, payload.overhang_offset_m, payload.fin_depth_m, payload.fin_offset_m].iter().all(|value| value.is_finite() && *value >= 0.0)
    {
        return Vec::new();
    }
    if payload.index.is_some_and(|index| index as usize > base.model.fenestrations.len()) {
        return Vec::new();
    }
    vec![vocabulary::delete_fenestration(payload.id)]

    })())
}
//#endregion 🔖️Inverse
