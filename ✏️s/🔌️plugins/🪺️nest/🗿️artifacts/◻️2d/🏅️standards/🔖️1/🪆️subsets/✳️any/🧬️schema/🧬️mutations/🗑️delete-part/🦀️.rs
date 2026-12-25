//! 🗑️ `delete-part`: Deletes one part together with its placements.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️DeletePart
/// 🗑️ Deletes one part together with its placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeletePart {
    pub id: String,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for DeletePart
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<DeletePart>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "part", kind: "delete-part", record: "DeletedPart" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete part \"{}\"", self.id), &format!("Teil \"{}\" löschen", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for DeletePart
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<DeletePart> + From<crate::standards::v1::subsets::any::schema::mutations::create_part::CreatePart> + From<crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️DeletePart
