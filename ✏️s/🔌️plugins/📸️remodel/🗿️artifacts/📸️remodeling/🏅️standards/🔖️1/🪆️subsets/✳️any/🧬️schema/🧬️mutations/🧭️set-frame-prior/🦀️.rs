//! 🧭️ Remodeling mutation — `SetFramePrior`: states what the capture says about one frame.

use crate::standards::v1::subsets::any::schema::mutations::discard_frame_prior::DiscardFramePrior;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FramePrior;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Mutation
/// 🧭️ `set-frame-prior` payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[dsl(keyword = "set-frame-prior")]
pub struct SetFramePrior {
    #[dsl(block)]
    pub prior: FramePrior,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn set_frame_prior<Op: From<SetFramePrior>>(prior: FramePrior) -> Op {
    Op::from(SetFramePrior { prior })
}

impl<Op> protocol::MutationKind<RemodelingSnapshot, Op> for SetFramePrior
where
    Op: protocol::Mutation<RemodelingSnapshot, Diff = RemodelingDiff> + From<DiscardFramePrior> + From<SetFramePrior>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "frame-prior", kind: "set-frame-prior", record: "SetFramePrior" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set capture facts of frame \"{}\"", self.prior.asset_id), &format!("Aufnahmedaten eines Bildes festlegen \"{}\"", self.prior.asset_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.prior.asset_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RemodelingSnapshot, Op> for SetFramePrior
where
    Op: protocol::ColdMutation<RemodelingSnapshot, ReferenceDiff = RemodelingDiff> + From<DiscardFramePrior> + From<SetFramePrior>,
{
    fn diff(&self, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
