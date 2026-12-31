//! ↩️ Inverse of a newly inserted binding.

use super::component::{classify, BindPlan, BindThumbnail};
use crate::standards::v1::subsets::any::schema::mutations::unbind_thumbnail::{unbind_thumbnail, UnbindThumbnail};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

/// ↩️ Removes only the exact inserted binding; rejected and unchanged operations have no inverse.
pub fn inverse<Op: From<UnbindThumbnail>>(payload: &BindThumbnail, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(if classify(payload, base) == BindPlan::Insert { vec![unbind_thumbnail(payload.asset_id.clone(), payload.binding.clone())] } else { Vec::new() })
}
