//! 🧹️ Guarded removal of an exact thumbnail binding, without deleting content.

use crate::standards::v1::subsets::any::schema::mutations::bind_thumbnail::BindThumbnail;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingSnapshot, ThumbnailBinding};
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

/// 🧹️ Removes precisely the binding and source specified by the original operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[dsl(keyword = "unbind-thumbnail")]
pub struct UnbindThumbnail {
    pub asset_id: String,
    #[dsl(block)]
    pub binding: ThumbnailBinding,
}

/// 🏗️ Creates the typed inverse mutation.
pub fn unbind_thumbnail<Op: From<UnbindThumbnail>>(asset_id: String, binding: ThumbnailBinding) -> Op {
    Op::from(UnbindThumbnail { asset_id, binding })
}

impl<Op> protocol::MutationKind<RemodelingSnapshot, Op> for UnbindThumbnail
where Op: protocol::Mutation<RemodelingSnapshot, Diff = RemodelingDiff> + From<BindThumbnail> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "unbind", entity: "thumbnail", kind: "unbind-thumbnail", record: "UnboundThumbnail" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Unbind photo thumbnail", "Foto-Miniaturbild lösen") }
    fn target(&self) -> Vec<String> { vec![self.asset_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<RemodelingSnapshot, Op> for UnbindThumbnail
where Op: protocol::ColdMutation<RemodelingSnapshot, ReferenceDiff = RemodelingDiff> + From<BindThumbnail> {
    fn diff(&self, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> { super::diff::diff(self, base) }
    fn inverse(&self, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { super::inverse::inverse(self, base) }
}
