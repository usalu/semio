//! 📏️ A conditional change to a rectangular stock outline.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_stock, Nest2dRectangle, Nest2dRefusal, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪵️ Resizes stock only while its outline matches the shape seen at grab.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResizeStock {
    pub id: String,
    pub expected: Nest2dRectangle,
    pub rectangle: Nest2dRectangle,
}

impl ResizeStock {
    /// 🧩️ Applies the outline while retaining concurrent changes to the other stock fields.
    pub fn resized(&self, stock: &Nest2dStock) -> Result<Nest2dStock, Nest2dRefusal> {
        if stock.id != self.id || !matches!(&stock.outline, Nest2dStockOutline::Rectangle(size) if size == &self.expected) {
            return Err(Nest2dRefusal::new("mutation.conflict", "stock outline changed", "Materialkontur wurde geändert", &self.id));
        }
        let mut next = stock.clone();
        next.outline = Nest2dStockOutline::Rectangle(self.rectangle.clone());
        validate_stock(&next)?;
        Ok(next)
    }
}

/// 🔮️ Projects one resize against the current document.
pub fn successor(payload: &ResizeStock, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let mut next = base.clone();
    let stock = next.stock.iter_mut().find(|row| row.id == payload.id)
        .ok_or_else(|| Nest2dRefusal::new("mutation.conflict", "stock was removed", "Material wurde entfernt", &payload.id))?;
    *stock = payload.resized(stock)?;
    Ok(next)
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ResizeStock
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ResizeStock> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "resize", entity: "stock", kind: "resize-stock", record: "ResizedStock" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Resize stock {}", self.id), &format!("Material {} skalieren", self.id))
    }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ResizeStock
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ResizeStock> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        crate::schema::mutations::support::outcome(base, successor(self, base))
    }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.expected == self.rectangle || !base.stock.iter().find(|row| row.id == self.id).is_some_and(|row| self.resized(row).is_ok()) {
            return Ok(Vec::new());
        }
        Ok(vec![ResizeStock { id: self.id.clone(), expected: self.rectangle.clone(), rectangle: self.expected.clone() }.into()])
    }
}
