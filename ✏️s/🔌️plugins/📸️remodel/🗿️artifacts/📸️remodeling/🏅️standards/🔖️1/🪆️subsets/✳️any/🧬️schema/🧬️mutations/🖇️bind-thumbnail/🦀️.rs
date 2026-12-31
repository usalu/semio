//! 🖇️ Guarded cold thumbnail binding; image decoding is admitted separately before publication.

#[path = "🔍️identity.rs"]
mod identity;
#[path = "🔎️asset-source.rs"]
mod asset_source;
#[path = "🔏️retained-identity.rs"]
mod retained_identity;
#[path = "🔑️key-birth.rs"]
mod key_birth;
pub use key_birth::{thumbnail_key_birth_demand, birth_thumbnail_key_into, ThumbnailKeyAdmission};
pub use retained_identity::{thumbnail_retained_identity_demand, classify_thumbnail_retained_identity};
pub use asset_source::{thumbnail_asset_source_demand, thumbnail_asset_source_with_effect};
pub use identity::{classify_thumbnail_identity_with_effect, thumbnail_identity_demand, ThumbnailIdentityPlan, THUMBNAIL_IDENTITY_WORK};

use crate::standards::v1::subsets::any::schema::mutations::unbind_thumbnail::UnbindThumbnail;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{plan_thumbnail_binding_identity, read_thumbnail_blob, thumbnail_binding_key, RemodelingSnapshot, ThumbnailBinding, ThumbnailBindingPlan, THUMBNAIL_RECIPE};
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

/// 🖇️ Binds an admitted thumbnail result to the frame's current source content.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[dsl(keyword = "bind-thumbnail")]
pub struct BindThumbnail {
    pub asset_id: String,
    #[dsl(block)]
    pub binding: ThumbnailBinding,
}

/// 🏗️ Creates the typed binding mutation.
pub fn bind_thumbnail<Op: From<BindThumbnail>>(asset_id: String, binding: ThumbnailBinding) -> Op {
    Op::from(BindThumbnail { asset_id, binding })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BindPlan { Insert, Unchanged, Conflict, Stale, Invalid, ContentMissing }
#[cfg(test)]
impl BindPlan {
    fn name(self) -> &'static str { match self { Self::Insert => "insert", Self::Unchanged => "no-op", Self::Conflict => "conflict", Self::Stale => "stale", Self::Invalid => "invalid", Self::ContentMissing => "content-missing" } }
}

pub(crate) fn classify(payload: &BindThumbnail, base: &RemodelingSnapshot) -> BindPlan {
    let binding = &payload.binding;
    if binding.recipe != THUMBNAIL_RECIPE || !binding.within_limits() { return BindPlan::Invalid; }
    let Some(key) = thumbnail_binding_key(&binding.source_content_id, &binding.recipe) else { return BindPlan::Invalid };
    let source = base.assets.get(&payload.asset_id).map(|child| child.child_id.as_str());
    let identity = plan_thumbnail_binding_identity(source, base.thumbnail_bindings.get(&key), binding);
    match identity {
        ThumbnailBindingPlan::Stale => return BindPlan::Stale,
        ThumbnailBindingPlan::Conflict => return BindPlan::Conflict,
        ThumbnailBindingPlan::Invalid => return BindPlan::Invalid,
        _ => {}
    }
    if !base.durable_artifacts.get(&binding.source_content_id).is_some_and(|content| content.kind == "image") { return BindPlan::Stale; }
    if binding.blob.as_ref().is_some_and(|blob| read_thumbnail_blob(&base.durable_artifacts, blob).is_none()) { return BindPlan::ContentMissing; }
    match identity { ThumbnailBindingPlan::Insert => BindPlan::Insert, ThumbnailBindingPlan::Unchanged => BindPlan::Unchanged, _ => unreachable!() }
}

impl<Op> protocol::MutationKind<RemodelingSnapshot, Op> for BindThumbnail
where Op: protocol::Mutation<RemodelingSnapshot, Diff = RemodelingDiff> + From<UnbindThumbnail> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "bind", entity: "thumbnail", kind: "bind-thumbnail", record: "BoundThumbnail" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Bind photo thumbnail", "Foto-Miniaturbild zuordnen") }
    fn target(&self) -> Vec<String> { vec![self.asset_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<RemodelingSnapshot, Op> for BindThumbnail
where Op: protocol::ColdMutation<RemodelingSnapshot, ReferenceDiff = RemodelingDiff> + From<UnbindThumbnail> {
    fn diff(&self, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> { super::diff::diff(self, base) }
    fn inverse(&self, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { super::inverse::inverse(self, base) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🔏️identity.rs"]
mod identity_tests;

#[cfg(test)]
#[path = "🧪️tests/🔗️retained-lookup.rs"]
mod retained_lookup_tests;
