//! 🔺️ Cold guarded removal of one exact thumbnail binding.

use super::component::UnbindThumbnail;
use crate::standards::v1::subsets::any::schema::mutations::bind_thumbnail::{BindThumbnail, component::{classify, BindPlan}};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{thumbnail_binding_key, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::{RemodelingDiff, RemodelingRow, RemodelingRows};

/// 🧹️ Removes only an unchanged binding while its source identity is still current.
pub fn diff(payload: &UnbindThumbnail, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let proposed = BindThumbnail { asset_id: payload.asset_id.clone(), binding: payload.binding.clone() };
    let target = [payload.asset_id.clone()];
    match classify(&proposed, base) {
        BindPlan::Unchanged => {
            let key = thumbnail_binding_key(&payload.binding.source_content_id, &payload.binding.recipe).expect("classified key");
            protocol::MutationOutcome::new(RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key }] }), ..Default::default() })
        }
        BindPlan::Insert => protocol::MutationOutcome::empty().warning("mutation.no-op", "The thumbnail binding is already absent."),
        _ => protocol::MutationOutcome::error("mutation.target-mismatch", "The source or thumbnail binding no longer matches.", target),
    }
}
