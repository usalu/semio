//! 🔧️ Changes the shape of the observed container.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{ContainerShape3d, Nest3dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🛠️ Changes a container shape independently of its other fields.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeContainer {
    pub id: String,
    pub expected: ContainerShape3d,
    pub shape: ContainerShape3d,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangeContainer
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::change_container::ChangeContainer>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "container", kind: "change-container", record: "ChangedContainer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change container \"{}\"", self.id), &format!("Behälter \"{}\" ändern", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangeContainer
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::change_container::ChangeContainer>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
