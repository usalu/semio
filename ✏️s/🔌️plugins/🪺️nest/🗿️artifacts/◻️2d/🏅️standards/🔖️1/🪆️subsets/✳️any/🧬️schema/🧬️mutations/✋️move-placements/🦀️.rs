//! ✋️ `move-placements`: Places or moves the listed copies, each upserted by `(partId, copy)`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dPlacement, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️MovePlacements
/// ✋️ Places or moves the listed copies, each upserted by `(partId, copy)`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct MovePlacements {
    pub placements: Vec<Nest2dPlacement>,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for MovePlacements
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<MovePlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "move", entity: "placements", kind: "move-placements", record: "MovedPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Move {} placements", self.placements.len()), &format!("{} Platzierungen verschieben", self.placements.len()))
    }

    fn target(&self) -> Vec<String> {
        self.placements.iter().map(|placement| placement.key().to_string()).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for MovePlacements
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<MovePlacements> + From<crate::standards::v1::subsets::any::schema::mutations::unplace_placements::UnplacePlacements>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️MovePlacements
