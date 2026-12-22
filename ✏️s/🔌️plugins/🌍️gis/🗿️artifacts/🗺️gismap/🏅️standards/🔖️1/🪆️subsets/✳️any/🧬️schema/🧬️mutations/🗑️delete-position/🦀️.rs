//! 🗑️ `delete-position` mutation payload — removes a position feature from `positions` by id.

use crate::diff::GisMapDiff;
use crate::GisMapSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔹Payload
/// 🗑️ Removes the `positions` entry addressed by `id` (BASE-state, per the taxonomy's index/id
/// addressing law). Diff/inverse delegate to the sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-position")]
pub struct DeletePosition {
    pub id: String,
}

impl<Op> MutationKind<GisMapSnapshot, Op> for DeletePosition
where
    Op: protocol::Mutation<GisMapSnapshot, Diff = GisMapDiff> + From<DeletePosition> + From<crate::standards::v1::subsets::any::schema::mutations::create_position::CreatePosition>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "position", kind: "delete-position", record: "DeletedPosition" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete position \"{}\"", self.id), &format!("Position \"{}\" löschen", self.id))
    }
}

impl<Op> protocol::ColdMutationKind<GisMapSnapshot, Op> for DeletePosition
where
    Op: protocol::ColdMutation<GisMapSnapshot, ReferenceDiff = GisMapDiff> + From<DeletePosition> + From<crate::standards::v1::subsets::any::schema::mutations::create_position::CreatePosition>,
{
    fn diff(&self, base: &GisMapSnapshot) -> protocol::MutationOutcome<GisMapDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &GisMapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔹Payload
