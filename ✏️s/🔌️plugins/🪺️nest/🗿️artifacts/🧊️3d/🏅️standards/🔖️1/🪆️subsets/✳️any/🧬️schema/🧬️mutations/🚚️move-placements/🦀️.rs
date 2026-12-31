//! 🚚️ `move-placements`: Upserts placements by `(partId, copy)` as one history entry; open gesture rows without a target leave no document change.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🚚️ Upserts placements by `(partId, copy)` as one history entry; open gesture rows without a target leave no document change.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct MovePlacements {
    pub placements: Vec<Placement3d>,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for MovePlacements
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::move_placements::MovePlacements> + From<crate::schema::mutations::unplace_placements::UnplacePlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "move", entity: "placements", kind: "move-placements", record: "MovedPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Move {} placements", self.placements.len()), &format!("{} Platzierungen verschieben", self.placements.len()))
    }

    fn target(&self) -> Vec<String> {
        self.placements.iter().map(|row| format!("{}#{}", row.part_id, row.copy)).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for MovePlacements
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::move_placements::MovePlacements> + From<crate::schema::mutations::unplace_placements::UnplacePlacements>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
