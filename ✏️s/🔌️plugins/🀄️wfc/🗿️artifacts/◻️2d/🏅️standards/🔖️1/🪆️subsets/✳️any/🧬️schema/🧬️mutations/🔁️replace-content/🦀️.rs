//! 🔁️ `wfc2d` mutation — `ReplaceContent`: replaces everything the document holds in one row, so loading an example is one
//! undo step whatever the size of the document it replaces. It is its own exact undo.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dSnapshot, Wfc2dSolver, Wfc2dTile};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ReplaceContent
/// 📦️ Everything a document holds besides its schema, every list in ascending id order.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dContent {
    pub seed: u64,
    pub solver: Wfc2dSolver,
    pub slots: Vec<Wfc2dSlot>,
    pub edges: Vec<Wfc2dSlotEdge>,
    pub tiles: Vec<Wfc2dTile>,
    pub rules: Vec<Wfc2dRule>,
}

impl Wfc2dContent {
    /// 📸️ The content `document` holds, in canonical order.
    pub fn of(document: &Wfc2dSnapshot) -> Self {
        let mut content = Self { seed: document.seed, solver: document.solver, slots: document.slots.clone(), edges: document.edges.clone(), tiles: document.tiles.clone(), rules: document.rules.clone() };
        content.slots.sort_by(|left, right| left.id.cmp(&right.id));
        content.edges.sort_by(|left, right| left.id.cmp(&right.id));
        content.tiles.sort_by(|left, right| left.id.cmp(&right.id));
        content.rules.sort_by(|left, right| left.id.cmp(&right.id));
        content
    }

    /// ⚖️ Whether `document` already holds exactly this content.
    pub fn is_held_by(&self, document: &Wfc2dSnapshot) -> bool {
        self.seed == document.seed && self.solver == document.solver && self.slots == document.slots && self.edges == document.edges && self.tiles == document.tiles && self.rules == document.rules
    }
}

/// 🧱️ The replaced content travels whole, so the forward operation must fit one sync message.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceContent {
    pub content: Wfc2dContent,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn replace_content<Op>(content: Wfc2dContent) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Op::from(ReplaceContent { content })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<ReplaceContent>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "replace", entity: "content", kind: "replace-content", record: "ReplaceContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Replace document content", "Dokumentinhalt ersetzen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<ReplaceContent>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ReplaceContent
