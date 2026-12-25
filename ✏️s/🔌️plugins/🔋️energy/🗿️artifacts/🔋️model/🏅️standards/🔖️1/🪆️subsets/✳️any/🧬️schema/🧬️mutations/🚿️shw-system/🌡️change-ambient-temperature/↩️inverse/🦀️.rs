//! ↩️ Inverse for `ChangeShwSystemAmbientTemperature` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::ChangeShwSystemAmbientTemperature, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::ChangeShwSystemAmbientTemperature>,
{
    Ok(match base.model.shw_systems.iter().find(|item| item.id == payload.id) {
        Some(item) if item.ambient_temperature_c != payload.new_ambient_temperature_c && !super::diff::inadmissible(payload.new_ambient_temperature_c) => vec![vocabulary::change_shw_system_ambient_temperature(payload.id, item.ambient_temperature_c)],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
