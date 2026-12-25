//! 📤️ `unplace-placements`: Takes copies off the sheets.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️UnplacePlacements
/// 📤️ Takes copies off the sheets.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnplacePlacements {
    pub keys: Vec<Nest2dInstanceKey>,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for UnplacePlacements
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<UnplacePlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "remove", entity: "placements", kind: "unplace-placements", record: "UnplacedPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Remove {} placements", self.keys.len()), &format!("{} Platzierungen entfernen", self.keys.len()))
    }

    fn target(&self) -> Vec<String> {
        self.keys.iter().map(ToString::to_string).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for UnplacePlacements
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<UnplacePlacements> + From<crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️UnplacePlacements
