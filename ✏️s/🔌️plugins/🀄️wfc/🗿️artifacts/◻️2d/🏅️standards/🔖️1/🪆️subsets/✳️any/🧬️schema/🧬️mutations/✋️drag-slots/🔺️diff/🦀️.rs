//! 🔺️ Sparse diff builder for `DragSlots` — every addressed slot moved by the offset read off its BASE position,
//! one field patch of its coordinates.

use crate::diff::{Wfc2dDiff, Wfc2dSlotPatch, Wfc2dSlotsDelta, Wfc2dSlotsModification};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::DragSlots, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    if !payload.holds_invariants() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "a drag names at least one slot, never one twice, by a finite offset", payload.targets.clone());
    }
    let held: std::collections::HashSet<&str> = base.slots.iter().map(|slot| slot.id.as_str()).collect();
    let missing: Vec<String> = payload.targets.iter().filter(|id| !held.contains(id.as_str())).cloned().collect();
    if missing.len() == payload.targets.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("none of the {} target(s) is a slot of this document", payload.targets.len()), payload.targets.clone());
    }
    let partial: Vec<protocol::MutationMessage> =
        (!missing.is_empty()).then(|| protocol::MutationMessage::warning("mutation.partial", format!("{} of {} target(s) skipped (not in this document): {}", missing.len(), payload.targets.len(), missing.join(", "))).at(missing)).into_iter().collect();
    if (payload.dx, payload.dy) == (0.0, 0.0) {
        return protocol::MutationOutcome::new(Wfc2dDiff::default()).absorb_messages(partial.into_iter().chain([protocol::MutationMessage::warning("mutation.no-op", "a zero offset moves nothing").at(payload.targets.clone())]));
    }
    let targeted: std::collections::HashSet<&str> = payload.targets.iter().map(String::as_str).collect();
    let patched: Vec<Wfc2dSlotsModification> = base
        .slots
        .iter()
        .filter(|slot| targeted.contains(slot.id.as_str()))
        .map(|slot| Wfc2dSlotsModification { id: slot.id.clone(), patch: Wfc2dSlotPatch { x: Some(slot.x + payload.dx), y: Some(slot.y + payload.dy), ..Default::default() } })
        .collect();
    protocol::MutationOutcome::new(Wfc2dDiff { slots: Wfc2dSlotsDelta { modified: patched, ..Default::default() }, ..Default::default() }).absorb_messages(partial)
}
