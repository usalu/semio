//! 🔺️ Sparse diff builder for `ChangeEdge` — one id-keyed patch of the edge's endpoints and relation, only where they differ.
//! Guard order: target-missing → invariant → no-op → apply.

use crate::diff::{Wfc3dDiff, Wfc3dEdgePatch, Wfc3dEdgesDelta, Wfc3dEdgesModification};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::ChangeEdge, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(edge) = base.edges.iter().find(|edge| edge.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Edge \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    for slot_id in [&payload.from_slot_id, &payload.to_slot_id] {
        if !base.slots.iter().any(|slot| &slot.id == slot_id) {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Slot \"{slot_id}\" does not exist."), [slot_id.clone()]);
        }
    }
    if payload.from_slot_id == payload.to_slot_id {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" cannot connect to itself.", payload.from_slot_id), [payload.from_slot_id.clone()]);
    }
    if edge.from_slot_id == payload.from_slot_id && edge.to_slot_id == payload.to_slot_id && edge.relation == payload.relation {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Edge \"{}\" already states that.", payload.id));
    }
    let patch = Wfc3dEdgePatch {
        from_slot_id: (edge.from_slot_id != payload.from_slot_id).then(|| payload.from_slot_id.clone()),
        to_slot_id: (edge.to_slot_id != payload.to_slot_id).then(|| payload.to_slot_id.clone()),
        relation: (edge.relation != payload.relation).then(|| payload.relation.clone()),
    };
    protocol::MutationOutcome::new(Wfc3dDiff { edges: Wfc3dEdgesDelta { modified: vec![Wfc3dEdgesModification { id: edge.id.clone(), patch }], ..Default::default() }, ..Default::default() })
}
