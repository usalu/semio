//! 📐️ `change-stock`: Replaces one stock record; lowering the quantity drops the placements on the removed copies.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dSnapshot, Nest2dStock};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeStock
/// 📐️ Replaces one stock record; lowering the quantity drops the placements on the removed copies.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeStock {
    pub stock: Nest2dStock,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangeStock
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangeStock>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "stock", kind: "change-stock", record: "ChangedStock" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change stock \"{}\"", self.stock.id), &format!("Material \"{}\" ändern", self.stock.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.stock.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangeStock
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangeStock> + From<crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeStock
