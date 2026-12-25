//! 🛠️ `change-container`: Replaces a container record; lowering the quantity drops the placements in the vanished copies.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Container3d, Nest3dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🛠️ Replaces a container record; lowering the quantity drops the placements in the vanished copies.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeContainer {
    pub container: Container3d,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangeContainer
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::change_container::ChangeContainer> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "container", kind: "change-container", record: "ChangedContainer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change container \"{}\"", self.container.id), &format!("Behälter \"{}\" ändern", self.container.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.container.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangeContainer
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::change_container::ChangeContainer> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
