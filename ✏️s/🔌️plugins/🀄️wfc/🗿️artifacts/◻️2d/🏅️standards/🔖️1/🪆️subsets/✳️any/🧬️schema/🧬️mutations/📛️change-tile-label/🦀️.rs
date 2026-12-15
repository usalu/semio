//! 📛 Renames one tile's display label — the id, weight, media, rules and pins stay untouched; an absent label clears it.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeTileLabel
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeTileLabel {
    pub tile_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_tile_label<Op>(tile_id: String, label: Option<String>) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_label::ChangeTileLabel>,
{
    Op::from(ChangeTileLabel { tile_id, label })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for ChangeTileLabel
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<ChangeTileLabel>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "tile-label", kind: "change-tile-label", record: "ChangedTileLabel" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match &self.label {
            Some(label) => semio_ui_locale::LocalizedLabel::native(&format!("Rename tile \"{}\" to \"{label}\"", self.tile_id), &format!("Kachel \"{}\" in \"{label}\" umbenennen", self.tile_id)),
            None => semio_ui_locale::LocalizedLabel::native(&format!("Clear the label of tile \"{}\"", self.tile_id), &format!("Bezeichnung der Kachel \"{}\" entfernen", self.tile_id)),
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.tile_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for ChangeTileLabel
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<ChangeTileLabel>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeTileLabel
