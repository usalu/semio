//! 🪡️ A compact, shape-guarded stock contour anchor transition.

use crate::diff::{ContourAnchorEdit, Nest2dDiff, Nest2dStockDelta, Nest2dStockPatch};
use crate::schema::snapshot::{inventory_row_source, validate_stock, Nest2dRefusal, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪡️ Changes one anchor and its captured adjacent controls while the outline matches.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct MoveStockAnchor { pub id: String, pub source: String, pub edit: ContourAnchorEdit }

impl MoveStockAnchor {
    /// 🧩️ Validates the shape-only guard and applies the compact edit to the current stock.
    pub fn changed(&self, stock: &Nest2dStock) -> Result<Nest2dStock, Nest2dRefusal> {
        if stock.id != self.id || inventory_row_source(&stock.outline) != self.source {
            return Err(Nest2dRefusal::new("mutation.conflict", "stock outline changed", "Materialkontur wurde geändert", &self.id));
        }
        let mut next = stock.clone();
        let Nest2dStockOutline::Contour(contour) = &mut next.outline else { return Err(Nest2dRefusal::new("mutation.conflict", "stock outline is not a contour", "Materialkontur ist keine Kontur", &self.id)); };
        if !self.edit.apply(contour) { return Err(Nest2dRefusal::new("mutation.conflict", "contour anchor changed", "Konturpunkt wurde geändert", &self.id)); }
        validate_stock(&next)?;
        Ok(next)
    }
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for MoveStockAnchor
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<MoveStockAnchor> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "move", entity: "stock", kind: "move-stock-anchor", record: "MovedStockAnchor" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Move stock anchor {}", self.id), &format!("Materialkonturpunkt {} verschieben", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for MoveStockAnchor
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<MoveStockAnchor> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        let edit = base.stock.iter().find(|row| row.id == self.id)
            .ok_or_else(|| Nest2dRefusal::new("mutation.conflict", "stock was removed", "Material wurde entfernt", &self.id))
            .and_then(|stock| self.changed(stock).map(|next| (next != *stock).then(|| Nest2dDiff { stock: Nest2dStockDelta::modification(self.id.clone(), Nest2dStockPatch { contour_edits: vec![self.edit.clone()], ..Default::default() }), ..Default::default() })));
        crate::schema::mutations::support::sparse_outcome(edit)
    }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Some(stock) = base.stock.iter().find(|row| row.id == self.id) else { return Ok(Vec::new()) };
        let Ok(next) = self.changed(stock) else { return Ok(Vec::new()) };
        if next == *stock { return Ok(Vec::new()); }
        Ok(vec![MoveStockAnchor { id: self.id.clone(), source: inventory_row_source(&next.outline), edit: self.edit.inverse() }.into()])
    }
}
