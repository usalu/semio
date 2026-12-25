//! 🎯️ `set-placements`: Replaces the whole placement list; only accept-run and its own inverse use it.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🎯️ Replaces the whole placement list; only accept-run and its own inverse use it.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetPlacements {
    pub placements: Vec<Placement3d>,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for SetPlacements
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::set_placements::SetPlacements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "placements", kind: "set-placements", record: "SetPlacements" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set layout of {} placements", self.placements.len()), &format!("Anordnung aus {} Platzierungen setzen", self.placements.len()))
    }

    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for SetPlacements
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::set_placements::SetPlacements>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
