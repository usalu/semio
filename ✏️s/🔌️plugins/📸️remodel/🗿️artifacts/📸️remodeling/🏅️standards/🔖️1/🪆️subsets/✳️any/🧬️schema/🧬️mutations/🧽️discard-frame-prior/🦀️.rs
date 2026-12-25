//! 🧭️ Remodeling mutation — `DiscardFramePrior`: forgets what the capture said about one frame.

use crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::SetFramePrior;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Mutation
/// 🧭️ `discard-frame-prior` payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[dsl(keyword = "discard-frame-prior")]
pub struct DiscardFramePrior {
    pub asset_id: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn discard_frame_prior<Op: From<DiscardFramePrior>>(asset_id: String) -> Op {
    Op::from(DiscardFramePrior { asset_id })
}

impl<Op> protocol::MutationKind<RemodelingSnapshot, Op> for DiscardFramePrior
where
    Op: protocol::Mutation<RemodelingSnapshot, Diff = RemodelingDiff> + From<SetFramePrior>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "discard", entity: "frame-prior", kind: "discard-frame-prior", record: "DiscardedFramePrior" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Discard capture facts of frame \"{}\"", self.asset_id), &format!("Aufnahmedaten eines Bildes verwerfen \"{}\"", self.asset_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.asset_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RemodelingSnapshot, Op> for DiscardFramePrior
where
    Op: protocol::ColdMutation<RemodelingSnapshot, ReferenceDiff = RemodelingDiff> + From<SetFramePrior>,
{
    fn diff(&self, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
