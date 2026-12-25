//! 🔲️ Remodeling mutation — `UpdateRegion`: replaces the oriented box in reconstruction coordinates (before placement) that is worked on; `None` selects the whole scene.

use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RegionBox;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Mutation
/// 🔲️ `update-region` payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[dsl(keyword = "update-region")]
pub struct UpdateRegion {
    #[dsl(block)]
    pub region: Option<RegionBox>,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn update_region<Op: From<UpdateRegion>>(region: Option<RegionBox>) -> Op {
    Op::from(UpdateRegion { region })
}

impl<Op> protocol::MutationKind<RemodelingSnapshot, Op> for UpdateRegion
where
    Op: protocol::Mutation<RemodelingSnapshot, Diff = RemodelingDiff> + From<UpdateRegion>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "update", entity: "region", kind: "update-region", record: "UpdatedRegion" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Update region", "Arbeitsbereich aktualisieren")
    }
    fn target(&self) -> Vec<String> {
        vec!["region".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<RemodelingSnapshot, Op> for UpdateRegion
where
    Op: protocol::ColdMutation<RemodelingSnapshot, ReferenceDiff = RemodelingDiff> + From<UpdateRegion>,
{
    fn diff(&self, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
