//! 🔁️ `s.wfc.grid3d` mutation — `ReplaceContent`: replaces everything the document holds in one row, so loading an example is one
//! undo step whatever the size of the document it replaces. It is its own exact undo.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ReplaceContent
/// 📦️ Everything a document holds besides its schema.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dContent {
    pub seed: u64,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub cell_sizes_x: Vec<f64>,
    pub cell_sizes_y: Vec<f64>,
    pub cell_sizes_z: Vec<f64>,
    pub periodic_x: bool,
    pub periodic_y: bool,
    pub periodic_z: bool,
    pub tiles: Vec<Grid3dTile>,
    pub rules: Vec<Grid3dRule>,
    pub pinned: Vec<Grid3dPinnedCell>,
    pub masked: Vec<Grid3dCell>,
    pub restricted: Vec<Grid3dRestrictedCell>,
    pub solver: Grid3dSolver,
}

impl Grid3dContent {
    /// 📸️ The content `document` holds.
    pub fn of(document: &Grid3dSnapshot) -> Self {
        let document = document.clone();
        Self {
            seed: document.seed,
            width: document.width,
            height: document.height,
            depth: document.depth,
            cell_sizes_x: document.cell_sizes_x,
            cell_sizes_y: document.cell_sizes_y,
            cell_sizes_z: document.cell_sizes_z,
            periodic_x: document.periodic_x,
            periodic_y: document.periodic_y,
            periodic_z: document.periodic_z,
            tiles: document.tiles,
            rules: document.rules,
            pinned: document.pinned,
            masked: document.masked,
            restricted: document.restricted,
            solver: document.solver,
        }
    }

    /// ⚖️ Whether `document` already holds exactly this content.
    pub fn is_held_by(&self, document: &Grid3dSnapshot) -> bool {
        (self.seed, self.width, self.height, self.depth) == (document.seed, document.width, document.height, document.depth)
            && (self.periodic_x, self.periodic_y, self.periodic_z) == (document.periodic_x, document.periodic_y, document.periodic_z)
            && self.cell_sizes_x == document.cell_sizes_x
            && self.cell_sizes_y == document.cell_sizes_y
            && self.cell_sizes_z == document.cell_sizes_z
            && self.tiles == document.tiles
            && self.rules == document.rules
            && self.pinned == document.pinned
            && self.masked == document.masked
            && self.restricted == document.restricted
            && self.solver == document.solver
    }
}

/// 🧱️ The replaced content travels whole, so the forward operation must fit one sync message.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceContent {
    pub content: Grid3dContent,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn replace_content<Op>(content: Grid3dContent) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Op::from(ReplaceContent { content })
}

impl<Op> MutationKind<Grid3dSnapshot, Op> for ReplaceContent
where
    Op: protocol::Mutation<Grid3dSnapshot, Diff = Grid3dDiff> + From<ReplaceContent>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "replace", entity: "content", kind: "replace-content", record: "ReplaceContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Replace document content", "Dokumentinhalt ersetzen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Grid3dSnapshot, Op> for ReplaceContent
where
    Op: protocol::ColdMutation<Grid3dSnapshot, ReferenceDiff = Grid3dDiff> + From<ReplaceContent>,
{
    fn diff(&self, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ReplaceContent
