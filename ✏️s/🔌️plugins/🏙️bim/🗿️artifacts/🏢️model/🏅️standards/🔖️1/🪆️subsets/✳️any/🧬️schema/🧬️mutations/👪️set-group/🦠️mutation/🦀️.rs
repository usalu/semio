//! 👪️ `set-group` payload: renames a group and adds and removes members as deltas, so two edits of one group merge. A group left without members is removed.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetGroup {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub add: Vec<String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub remove: Vec<String>,
}

impl<Op> MutationKind<ModelSnapshot, Op> for SetGroup
where
    Op: protocol::Mutation<ModelSnapshot, Diff = ModelDiff> + From<SetGroup> + From<crate::standards::v1::subsets::any::schema::mutations::create_group::CreateGroup>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "group", kind: "set-group", record: "SetGroup" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Edit group", "Gruppe bearbeiten")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for SetGroup
where
    Op: protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff> + From<SetGroup> + From<crate::standards::v1::subsets::any::schema::mutations::create_group::CreateGroup>,
{
    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {
        crate::standards::v1::subsets::any::schema::mutations::set_group::diff::diff(self, base)
    }
    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(crate::standards::v1::subsets::any::schema::mutations::set_group::inverse::inverse(self, base))
    }
}
