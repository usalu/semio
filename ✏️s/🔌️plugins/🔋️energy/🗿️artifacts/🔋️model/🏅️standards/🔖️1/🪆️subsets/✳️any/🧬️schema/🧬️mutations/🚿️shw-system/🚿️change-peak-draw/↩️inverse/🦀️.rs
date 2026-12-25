//! ↩️ Inverse for `ChangeShwSystemPeakDraw` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::ChangeShwSystemPeakDraw, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::ChangeShwSystemPeakDraw>,
{
    Ok(match base.model.shw_systems.iter().find(|item| item.id == payload.id) {
        Some(item) if item.peak_draw_l_s != payload.new_peak_draw_l_s && !super::diff::inadmissible(payload.new_peak_draw_l_s) => vec![vocabulary::change_shw_system_peak_draw(payload.id, item.peak_draw_l_s)],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
