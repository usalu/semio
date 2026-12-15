//! ↩️ Inverse for `DragSlots` — ONE absolute `set-slot-positions` putting every moved slot back at its BASE position
//! (never a negated offset, which rounding would not restore exactly); nothing when the drag moves nothing.

use crate::mutations::Wfc2dSlotPosition;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_positions::set_slot_positions;
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn inverse<Op>(payload: &super::DragSlots, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_positions::SetSlotPositions>,
{
    if !payload.holds_invariants() || (payload.dx, payload.dy) == (0.0, 0.0) {
        return Ok(Vec::new());
    }
    let targeted: std::collections::HashSet<&str> = payload.targets.iter().map(String::as_str).collect();
    let positions: Vec<Wfc2dSlotPosition> = base.slots.iter().filter(|slot| targeted.contains(slot.id.as_str())).map(|slot| Wfc2dSlotPosition { id: slot.id.clone(), x: slot.x, y: slot.y }).collect();
    Ok(if positions.is_empty() { Vec::new() } else { vec![set_slot_positions(positions)] })
}
