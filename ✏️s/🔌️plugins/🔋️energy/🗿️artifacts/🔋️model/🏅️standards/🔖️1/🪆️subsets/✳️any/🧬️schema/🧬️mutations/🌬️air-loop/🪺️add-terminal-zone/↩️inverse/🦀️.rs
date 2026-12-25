//! ↩️ Inverse for `AddAirLoopTerminalZone` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::AddAirLoopTerminalZone, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::AddAirLoopTerminalZone> + From<crate::RemoveAirLoopTerminalZone>,
{
    Ok((|| {
    match base.model.air_loops.iter().find(|item| item.id == payload.id) {
        Some(existing) if !((!base.model.zones.iter().any(|zone| zone.id == payload.zone_id)) || (existing.terminal_zone_ids.contains(&payload.zone_id)) || payload.index.is_some_and(|index| index as usize > existing.terminal_zone_ids.len() || (existing.terminal_zone_ids.windows(2).all(|pair| pair[0].0 < pair[1].0) && index as usize != existing.terminal_zone_ids.partition_point(|entry| entry.0 < payload.zone_id.0)))) => vec![vocabulary::remove_air_loop_terminal_zone(payload.id, payload.zone_id)],
        _ => Vec::new(),
    }

    })())
}
//#endregion 🔖️Inverse
