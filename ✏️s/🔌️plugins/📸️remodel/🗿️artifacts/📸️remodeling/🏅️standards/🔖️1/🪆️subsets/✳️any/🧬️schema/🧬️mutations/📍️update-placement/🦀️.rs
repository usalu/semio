//! 📍️ Remodeling mutation — `UpdatePlacement`: replaces where the reconstruction sits in the world.

use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Placement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Mutation
/// 📍️ `update-placement` payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[dsl(keyword = "update-placement")]
pub struct UpdatePlacement {
    #[dsl(block)]
    pub placement: Placement,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn update_placement<Op: From<UpdatePlacement>>(placement: Placement) -> Op {
    Op::from(UpdatePlacement { placement })
}

impl<Op> protocol::MutationKind<RemodelingSnapshot, Op> for UpdatePlacement
where
    Op: protocol::Mutation<RemodelingSnapshot, Diff = RemodelingDiff> + From<UpdatePlacement>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "update", entity: "placement", kind: "update-placement", record: "UpdatedPlacement" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Update placement", "Platzierung aktualisieren")
    }
    fn target(&self) -> Vec<String> {
        vec!["placement".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<RemodelingSnapshot, Op> for UpdatePlacement
where
    Op: protocol::ColdMutation<RemodelingSnapshot, ReferenceDiff = RemodelingDiff> + From<UpdatePlacement>,
{
    fn diff(&self, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
