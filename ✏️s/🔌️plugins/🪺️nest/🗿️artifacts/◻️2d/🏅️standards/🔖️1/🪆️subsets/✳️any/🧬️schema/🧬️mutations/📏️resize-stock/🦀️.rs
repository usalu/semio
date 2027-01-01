//! 📏️ A conditional change to a rectangular stock outline.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_stock, Nest2dRectangle, Nest2dRefusal, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪵️ Resizes the affected axes of rectangular stock while those axes match what was seen at grab.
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
    /// 🧩️ Applies changed axes while retaining unrelated stock edits.
    pub fn resized(&self, stock: &Nest2dStock) -> Result<Nest2dStock, Nest2dRefusal> {
        self.resized_on(stock, stock)
    }

    /// 👁️ Overlays held axes on a preview, with conflicts checked against the authored stock.
    pub fn resized_on(&self, authored: &Nest2dStock, displayed: &Nest2dStock) -> Result<Nest2dStock, Nest2dRefusal> {
        let conflict = || Nest2dRefusal::new("mutation.conflict", "stock outline changed", "Materialkontur wurde geändert", &self.id);
        let (Nest2dStockOutline::Rectangle(before), Nest2dStockOutline::Rectangle(visible)) = (&authored.outline, &displayed.outline) else {
            return Err(conflict());
        };
        if authored.id != self.id || displayed.id != self.id { return Err(conflict()); }

        let mut next = *visible;
        if self.expected.width != self.rectangle.width {
            if before.width != self.expected.width { return Err(conflict()); }
            next.width = self.rectangle.width;
        }
        if self.expected.height != self.rectangle.height {
            if before.height != self.expected.height { return Err(conflict()); }
            next.height = self.rectangle.height;
        }
        let mut resized = displayed.clone();
        resized.outline = Nest2dStockOutline::Rectangle(next);
        validate_stock(&resized)?;
        Ok(resized)
    }

    /// ↩️ Captures an inverse across the actual axes changed against this head.
    pub fn undo_at(&self, stock: &Nest2dStock) -> Option<Self> {
        let next = self.resized(stock).ok()?;
        let (Nest2dStockOutline::Rectangle(before), Nest2dStockOutline::Rectangle(after)) = (&stock.outline, next.outline) else { return None };
        (*before != after).then(|| Self { id: self.id.clone(), expected: after, rectangle: *before })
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
        Ok(base.stock.iter().find(|row| row.id == self.id)
            .and_then(|row| self.undo_at(row)).into_iter().map(Into::into).collect())
    }
}
