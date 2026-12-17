//! 🪞️ Marks one tile's symmetry class — the id, label, weight, media, rules and pins stay untouched; `none` clears the class. The solver derives the rotated and mirrored adjacencies from it (`Grid2dSnapshot::derived_rules`).

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::{Grid2dSnapshot, WfcTileSymmetry2d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeTileSymmetry
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeTileSymmetry {
    pub id: String,
    pub symmetry: WfcTileSymmetry2d,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_tile_symmetry<Op>(id: String, symmetry: WfcTileSymmetry2d) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_symmetry::ChangeTileSymmetry>,
{
    Op::from(ChangeTileSymmetry { id, symmetry })
}

impl<Op> MutationKind<Grid2dSnapshot, Op> for ChangeTileSymmetry
where
    Op: protocol::Mutation<Grid2dSnapshot, Diff = Grid2dDiff> + From<ChangeTileSymmetry>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "tile-symmetry", kind: "change-tile-symmetry", record: "ChangedTileSymmetry" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let class = self.symmetry.label();
        semio_ui_locale::LocalizedLabel::native(&format!("Mark tile \"{}\" as symmetry {class}", self.id), &format!("Kachel \"{}\" als Symmetrie {class} markieren", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Grid2dSnapshot, Op> for ChangeTileSymmetry
where
    Op: protocol::ColdMutation<Grid2dSnapshot, ReferenceDiff = Grid2dDiff> + From<ChangeTileSymmetry>,
{
    fn diff(&self, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeTileSymmetry
