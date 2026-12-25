//! 📌️ `pin-placements`: Pins placed copies so no solver moves them.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️PinPlacements
/// 📌️ Pins placed copies so no solver moves them.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PinPlacements {
    pub keys: Vec<Nest2dInstanceKey>,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for PinPlacements
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<PinPlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "fix", entity: "placements", kind: "pin-placements", record: "PinnedPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Pin {} placements", self.keys.len()), &format!("{} Platzierungen fixieren", self.keys.len()))
    }

    fn target(&self) -> Vec<String> {
        self.keys.iter().map(ToString::to_string).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for PinPlacements
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<PinPlacements> + From<crate::standards::v1::subsets::any::schema::mutations::unpin_placements::UnpinPlacements>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️PinPlacements
