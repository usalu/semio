//! 🔺️ Sparse diff builder for `ChangeEdgeRelation` — an in-place patch at the row's EXISTING index.

use crate::diff::{Wfc2dDiff, Wfc2dEdgePatch, Wfc2dEdgesDelta, Wfc2dEdgesModification};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::ChangeEdgeRelation, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let Some(edge) = base.edges.iter().find(|edge| edge.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Edge \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if payload.relation.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Edge \"{}\" needs a non-blank relation.", payload.id), [payload.id.clone()]);
    }
    let declared = base.edges.iter().map(|edge| edge.relation.as_str()).chain(base.rules.iter().filter_map(|rule| rule.relation.as_deref())).chain([crate::schema::snapshot::WFC_2D_DEFAULT_RELATION]).any(|class| class == payload.relation);
    if !declared {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Relation \"{}\" is not a declared relation class of this document (edges and rules name the classes).", payload.relation), [payload.id.clone()]);
    }
    if edge.relation == payload.relation {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Edge \"{}\" already has that relation.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc2dDiff { edges: Wfc2dEdgesDelta { modified: vec![Wfc2dEdgesModification { id: payload.id.clone(), patch: Wfc2dEdgePatch { relation: Some(payload.relation.clone()), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
