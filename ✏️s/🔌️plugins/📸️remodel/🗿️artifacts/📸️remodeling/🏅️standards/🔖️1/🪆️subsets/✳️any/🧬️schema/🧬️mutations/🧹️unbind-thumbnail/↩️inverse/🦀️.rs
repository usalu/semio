//! ↩️ Inverse of an exact thumbnail unbinding.

use super::component::UnbindThumbnail;
use crate::standards::v1::subsets::any::schema::mutations::bind_thumbnail::{bind_thumbnail, BindThumbnail, component::{classify, BindPlan}};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

/// ↩️ Restores a removed binding without altering its durable content.
pub fn inverse<Op: From<BindThumbnail>>(payload: &UnbindThumbnail, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    let proposed = BindThumbnail { asset_id: payload.asset_id.clone(), binding: payload.binding.clone() };
    Ok(if classify(&proposed, base) == BindPlan::Unchanged { vec![bind_thumbnail(payload.asset_id.clone(), payload.binding.clone())] } else { Vec::new() })
}
