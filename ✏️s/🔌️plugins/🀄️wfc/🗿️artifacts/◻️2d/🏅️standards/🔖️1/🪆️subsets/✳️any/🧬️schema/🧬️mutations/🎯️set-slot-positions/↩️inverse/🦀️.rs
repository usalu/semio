//! ↩️ Inverse for `SetSlotPositions` — ONE `set-slot-positions` putting every slot the row moves back at its BASE
//! position; nothing when it moves nothing.

use crate::mutations::Wfc2dSlotPosition;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_positions::set_slot_positions;
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn inverse<Op>(payload: &super::SetSlotPositions, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_positions::SetSlotPositions>,
{
    if !payload.holds_invariants() {
        return Ok(Vec::new());
    }
    let positioned: std::collections::HashMap<&str, &Wfc2dSlotPosition> = payload.positions.iter().map(|position| (position.id.as_str(), position)).collect();
    let positions: Vec<Wfc2dSlotPosition> = base
        .slots
        .iter()
        .filter(|slot| positioned.get(slot.id.as_str()).is_some_and(|position| (position.x, position.y) != (slot.x, slot.y)))
        .map(|slot| Wfc2dSlotPosition { id: slot.id.clone(), x: slot.x, y: slot.y })
        .collect();
    Ok(if positions.is_empty() { Vec::new() } else { vec![set_slot_positions(positions)] })
}
