//! 🔺️ Cold source-guarded thumbnail binding diff.

use super::component::{classify, BindPlan, BindThumbnail};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{thumbnail_binding_key, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::{RemodelingDiff, RemodelingRow, RemodelingRows, RemodelingThumbnailBindingEntry};

/// 🖇️ Inserts one validated identity binding, or reports why it cannot be committed.
pub fn diff(payload: &BindThumbnail, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let target = [payload.asset_id.clone()];
    match classify(payload, base) {
        BindPlan::Insert => {
            let key = thumbnail_binding_key(&payload.binding.source_content_id, &payload.binding.recipe).expect("classified key");
            let entity = RemodelingThumbnailBindingEntry { key, binding: payload.binding.clone() };
            protocol::MutationOutcome::new(RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Insert { entity }] }), ..Default::default() })
        }
        BindPlan::Unchanged => protocol::MutationOutcome::empty().warning("mutation.no-op", "The thumbnail binding already exists."),
        BindPlan::Conflict => protocol::MutationOutcome::error("mutation.target-mismatch", "Another thumbnail result is already bound to this source and recipe.", target),
        BindPlan::Stale => protocol::MutationOutcome::error("mutation.target-mismatch", "The photo source changed or is no longer available.", target),
        BindPlan::Invalid => protocol::MutationOutcome::error("mutation.invariant", "The thumbnail binding or recipe is invalid.", target),
        BindPlan::ContentMissing => protocol::MutationOutcome::error("mutation.target-missing", "The staged thumbnail content is missing or does not match its identity.", target),
    }
}
