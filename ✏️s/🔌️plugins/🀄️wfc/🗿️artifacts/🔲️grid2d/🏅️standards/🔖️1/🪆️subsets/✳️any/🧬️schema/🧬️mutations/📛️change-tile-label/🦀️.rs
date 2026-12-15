//! 📛 Renames one tile's display label — the id, weight, media, rules and pins stay untouched; an absent label clears it.

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::Grid2dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeTileLabel
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeTileLabel {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_tile_label<Op>(id: String, label: Option<String>) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_label::ChangeTileLabel>,
{
    Op::from(ChangeTileLabel { id, label })
}

impl<Op> MutationKind<Grid2dSnapshot, Op> for ChangeTileLabel
where
    Op: protocol::Mutation<Grid2dSnapshot, Diff = Grid2dDiff> + From<ChangeTileLabel>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "tile-label", kind: "change-tile-label", record: "ChangedTileLabel" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match &self.label {
            Some(label) => semio_ui_locale::LocalizedLabel::native(&format!("Rename tile \"{}\" to \"{label}\"", self.id), &format!("Kachel \"{}\" in \"{label}\" umbenennen", self.id)),
            None => semio_ui_locale::LocalizedLabel::native(&format!("Clear the label of tile \"{}\"", self.id), &format!("Bezeichnung der Kachel \"{}\" entfernen", self.id)),
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Grid2dSnapshot, Op> for ChangeTileLabel
where
    Op: protocol::ColdMutation<Grid2dSnapshot, ReferenceDiff = Grid2dDiff> + From<ChangeTileLabel>,
{
    fn diff(&self, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeTileLabel
