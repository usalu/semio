//! 🔓️ `unpin-placements`: Releases pinned copies.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️UnpinPlacements
/// 🔓️ Releases pinned copies.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnpinPlacements {
    pub keys: Vec<Nest2dInstanceKey>,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for UnpinPlacements
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<UnpinPlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "clear", entity: "placements", kind: "unpin-placements", record: "UnpinnedPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Unpin {} placements", self.keys.len()), &format!("{} Platzierungen lösen", self.keys.len()))
    }

    fn target(&self) -> Vec<String> {
        self.keys.iter().map(ToString::to_string).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for UnpinPlacements
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<UnpinPlacements> + From<crate::standards::v1::subsets::any::schema::mutations::pin_placements::PinPlacements>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️UnpinPlacements
