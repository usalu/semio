//! 🔺️ The transparent area ratio row patch.

use super::ChangeElementTransparentAreaRatio;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599ElementsPatch, Din18599ElementsPatchTransparentAreaRatioValue, Din18599ElementsRows};
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn diff(payload: &ChangeElementTransparentAreaRatio, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    if payload.new_transparent_area_ratio.is_some_and(|ratio| !(0.0..=1.0).contains(&ratio)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The transparent area ratio must be between zero and one.", Vec::<String>::new());
    }
    let Some(row) = base.elements.iter().find(|row| row.id == payload.element_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Element \"{}\" does not exist.", payload.element_id), [payload.element_id.clone()]);
    };
    if row.transparent_area_ratio == payload.new_transparent_area_ratio {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The transparent area ratio already has this value.");
    }
    let patch = Din18599ElementsPatch {
        transparent_area_ratio: Some(Din18599ElementsPatchTransparentAreaRatioValue { value: payload.new_transparent_area_ratio }),
        ..Default::default()
    };
    protocol::MutationOutcome::new(Din18599Diff {
        elements: Some(Din18599ElementsRows::modification(&payload.element_id, patch)),
        ..Default::default()
    })
}
