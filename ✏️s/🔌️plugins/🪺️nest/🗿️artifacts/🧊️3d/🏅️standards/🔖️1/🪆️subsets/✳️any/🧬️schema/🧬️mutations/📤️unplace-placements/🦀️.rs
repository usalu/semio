//! 📤️ `unplace-placements`: Removes placements by key.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, PlacementKey};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📤️ Removes placements by key.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct UnplacePlacements {
    pub keys: Vec<PlacementKey>,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for UnplacePlacements
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::unplace_placements::UnplacePlacements> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "remove", entity: "placements", kind: "unplace-placements", record: "UnplacedPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Unplace {} parts", self.keys.len()), &format!("{} Teile zurücknehmen", self.keys.len()))
    }

    fn target(&self) -> Vec<String> {
        self.keys.iter().map(|key| format!("{}#{}", key.part_id, key.copy)).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for UnplacePlacements
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::unplace_placements::UnplacePlacements> + From<crate::schema::mutations::move_placements::MovePlacements>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
