//! 🏷️ `s.wfc.grid3d` mutation — `RenameTile`: gives one tile a new id and cascades it into every rule and pin that names it; the tile re-lands at its canonical sorted position.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️RenameTile
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RenameTile {
    pub id: String,
    pub new_id: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn rename_tile<Op>(id: String, new_id: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::rename_tile::RenameTile>,
{
    Op::from(RenameTile { id, new_id })
}

impl<Op> MutationKind<Grid3dSnapshot, Op> for RenameTile
where
    Op: protocol::Mutation<Grid3dSnapshot, Diff = Grid3dDiff> + From<RenameTile>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "rename", entity: "tile", kind: "rename-tile", record: "RenamedTile" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Rename tile \"{}\" to \"{}\"", self.id, self.new_id), &format!("Kachel \"{}\" in \"{}\" umbenennen", self.id, self.new_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone(), self.new_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Grid3dSnapshot, Op> for RenameTile
where
    Op: protocol::ColdMutation<Grid3dSnapshot, ReferenceDiff = Grid3dDiff> + From<RenameTile>,
{
    fn diff(&self, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️RenameTile
