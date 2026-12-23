//! 🔁️ `grid2d` mutation — `ReplaceContent`: replaces everything the document holds in one row, so loading an example is one
//! undo step whatever the size of the document it replaces. It is its own exact undo.

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::{Grid2dSnapshot, WfcAdjacencyRule2d, WfcCell2d, WfcPinnedCell2d, WfcRestrictedCell2d, WfcSolver2d, WfcTile2d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ReplaceContent
/// 📦️ Everything a document holds besides its schema, in the document's own list order.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid2dContent {
    pub seed: u64,
    pub solver: WfcSolver2d,
    pub width: u32,
    pub height: u32,
    pub cell_width: f64,
    pub cell_height: f64,
    pub periodic_x: bool,
    pub periodic_y: bool,
    pub tiles: Vec<WfcTile2d>,
    pub rules: Vec<WfcAdjacencyRule2d>,
    pub pinned: Vec<WfcPinnedCell2d>,
    pub masked: Vec<WfcCell2d>,
    pub restricted: Vec<WfcRestrictedCell2d>,
}

impl Grid2dContent {
    /// 📸️ The content `document` holds.
    pub fn of(document: &Grid2dSnapshot) -> Self {
        Self { seed: document.seed, solver: document.solver, width: document.width, height: document.height, cell_width: document.cell_width, cell_height: document.cell_height, periodic_x: document.periodic_x, periodic_y: document.periodic_y, tiles: document.tiles.clone(), rules: document.rules.clone(), pinned: document.pinned.clone(), masked: document.masked.clone(), restricted: document.restricted.clone() }
    }

    /// ⚖️ Whether `document` already holds exactly this content.
    pub fn is_held_by(&self, document: &Grid2dSnapshot) -> bool {
        self.seed == document.seed && self.solver == document.solver && self.width == document.width && self.height == document.height && self.cell_width == document.cell_width && self.cell_height == document.cell_height && self.periodic_x == document.periodic_x && self.periodic_y == document.periodic_y && self.tiles == document.tiles && self.rules == document.rules && self.pinned == document.pinned && self.masked == document.masked && self.restricted == document.restricted
    }
}

/// 🧱️ The replaced content travels whole, so the forward operation must fit one sync message.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceContent {
    pub content: Grid2dContent,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn replace_content<Op>(content: Grid2dContent) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Op::from(ReplaceContent { content })
}

impl<Op> MutationKind<Grid2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::Mutation<Grid2dSnapshot, Diff = Grid2dDiff> + From<ReplaceContent>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "replace", entity: "content", kind: "replace-content", record: "ReplaceContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Replace document content", "Dokumentinhalt ersetzen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Grid2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::ColdMutation<Grid2dSnapshot, ReferenceDiff = Grid2dDiff> + From<ReplaceContent>,
{
    fn diff(&self, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ReplaceContent
