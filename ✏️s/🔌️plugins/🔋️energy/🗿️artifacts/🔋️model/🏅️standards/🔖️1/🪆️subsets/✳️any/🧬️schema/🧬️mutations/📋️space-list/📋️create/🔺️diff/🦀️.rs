//! 🔺️ Sparse diff builder for `CreateSpaceList` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateSpaceList, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.space_lists.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Space list {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.space_lists.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} space_lists.", payload.index, base.model.space_lists.len()), [payload.id.0.to_string()]);
    }
    if let Some(missing) = payload.space_ids.iter().find(|candidate| !base.model.spaces.iter().any(|row| row.id == **candidate)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Space {} does not exist.", missing.0), [missing.0.to_string()]);
    }
    if payload.name.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A space list name must not be blank.", [payload.id.0.to_string()]);
    }
    if base.model.space_lists.iter().any(|item| item.name == payload.name) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Another space list is already named \"{}\".", payload.name), [payload.id.0.to_string()]);
    }
    if payload.space_ids.iter().enumerate().any(|(index, member)| payload.space_ids[..index].contains(member)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A space list names each space once.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { space_lists: Rows::inserting(payload.index as usize, crate::model::SpaceList { id: payload.id, name: payload.name.clone(), space_ids: payload.space_ids.clone() }), ..Default::default() }))
}
//#endregion 🔖️Diff
