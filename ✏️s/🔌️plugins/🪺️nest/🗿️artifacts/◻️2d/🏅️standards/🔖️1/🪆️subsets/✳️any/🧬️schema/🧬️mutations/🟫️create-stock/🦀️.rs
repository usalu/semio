//! 🟫️ `create-stock`: Adds one stock piece at its canonical position.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dSnapshot, Nest2dStock};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️CreateStock
/// 🟫️ Adds one stock piece at its canonical position.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateStock {
    pub stock: Nest2dStock,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for CreateStock
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<CreateStock>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "stock", kind: "create-stock", record: "CreatedStock" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Add stock \"{}\"", self.stock.id), &format!("Material \"{}\" hinzufügen", self.stock.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.stock.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for CreateStock
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<CreateStock> + From<crate::standards::v1::subsets::any::schema::mutations::delete_stock::DeleteStock>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️CreateStock
