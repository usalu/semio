//! ↩️ Inverse for `ChangeShwSystemLossCoefficient` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::ChangeShwSystemLossCoefficient, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::ChangeShwSystemLossCoefficient>,
{
    Ok(match base.model.shw_systems.iter().find(|item| item.id == payload.id) {
        Some(item) if item.ua_w_per_k != payload.new_ua_w_per_k && !super::diff::inadmissible(payload.new_ua_w_per_k) => vec![vocabulary::change_shw_system_loss_coefficient(payload.id, item.ua_w_per_k)],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
