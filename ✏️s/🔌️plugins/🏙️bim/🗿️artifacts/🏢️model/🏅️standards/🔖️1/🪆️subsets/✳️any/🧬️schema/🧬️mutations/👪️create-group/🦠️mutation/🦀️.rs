//! 👪️ `create-group` payload: names a new group of the given members, which leave the groups they were in; members that no longer exist are left out.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Group;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct CreateGroup {
    pub id: String,
    pub group: Group,
}

impl<Op> MutationKind<ModelSnapshot, Op> for CreateGroup
where
    Op: protocol::Mutation<ModelSnapshot, Diff = ModelDiff> + From<CreateGroup> + From<crate::standards::v1::subsets::any::schema::mutations::set_group::SetGroup> + From<crate::standards::v1::subsets::any::schema::mutations::delete_group::DeleteGroup>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "group", kind: "create-group", record: "CreateGroup" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Group elements", "Elemente gruppieren")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for CreateGroup
where
    Op: protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff> + From<CreateGroup> + From<crate::standards::v1::subsets::any::schema::mutations::set_group::SetGroup> + From<crate::standards::v1::subsets::any::schema::mutations::delete_group::DeleteGroup>,
{
    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {
        crate::standards::v1::subsets::any::schema::mutations::create_group::diff::diff(self, base)
    }
    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(crate::standards::v1::subsets::any::schema::mutations::create_group::inverse::inverse(self, base))
    }
}
