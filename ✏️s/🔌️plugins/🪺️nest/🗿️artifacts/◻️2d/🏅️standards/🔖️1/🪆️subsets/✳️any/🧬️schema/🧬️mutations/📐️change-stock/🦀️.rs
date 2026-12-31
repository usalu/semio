//! 📐️ `change-stock`: Applies one guarded stock field transition.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dContour, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline, Nest2dZone};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ The observed and desired values of one stock field.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum StockFieldEdit {
    Label { expected: Option<String>, replacement: Option<String> },
    Outline { expected: Nest2dStockOutline, replacement: Nest2dStockOutline },
    Holes { expected: Vec<Nest2dContour>, replacement: Vec<Nest2dContour> },
    Zones { expected: Vec<Nest2dZone>, replacement: Vec<Nest2dZone> },
    Cost { expected: f64, replacement: f64 },
    Material { expected: Option<String>, replacement: Option<String> },
    Thickness { expected: Option<f64>, replacement: Option<f64> },
    GrainDegrees { expected: Option<f64>, replacement: Option<f64> },
    Remnant { expected: bool, replacement: bool },
    MarginLeft { expected: f64, replacement: f64 },
    MarginRight { expected: f64, replacement: f64 },
    MarginTop { expected: f64, replacement: f64 },
    MarginBottom { expected: f64, replacement: f64 },
}

impl StockFieldEdit {
    /// ↩️ Swaps the guarded values for undo.
    pub fn inverse(&self) -> Self {
        match self {
            Self::Label { expected, replacement } => Self::Label { expected: replacement.clone(), replacement: expected.clone() },
            Self::Outline { expected, replacement } => Self::Outline { expected: replacement.clone(), replacement: expected.clone() },
            Self::Holes { expected, replacement } => Self::Holes { expected: replacement.clone(), replacement: expected.clone() },
            Self::Zones { expected, replacement } => Self::Zones { expected: replacement.clone(), replacement: expected.clone() },
            Self::Cost { expected, replacement } => Self::Cost { expected: *replacement, replacement: *expected },
            Self::Material { expected, replacement } => Self::Material { expected: replacement.clone(), replacement: expected.clone() },
            Self::Thickness { expected, replacement } => Self::Thickness { expected: *replacement, replacement: *expected },
            Self::GrainDegrees { expected, replacement } => Self::GrainDegrees { expected: *replacement, replacement: *expected },
            Self::Remnant { expected, replacement } => Self::Remnant { expected: *replacement, replacement: *expected },
            Self::MarginLeft { expected, replacement } => Self::MarginLeft { expected: *replacement, replacement: *expected },
            Self::MarginRight { expected, replacement } => Self::MarginRight { expected: *replacement, replacement: *expected },
            Self::MarginTop { expected, replacement } => Self::MarginTop { expected: *replacement, replacement: *expected },
            Self::MarginBottom { expected, replacement } => Self::MarginBottom { expected: *replacement, replacement: *expected },
        }
    }
}

//#region 🔖️ChangeStock
/// 📐️ Changes one stock field while preserving independent concurrent edits.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeStock {
    pub id: String,
    pub edit: StockFieldEdit,
}

impl ChangeStock {
    /// 🧷️ Captures a typed field transition from two versions of the same stock.
    pub fn between(before: &Nest2dStock, after: &Nest2dStock, field: &str) -> Option<Self> {
        if before.id != after.id { return None; }
        let edit = match field {
            "label" => StockFieldEdit::Label { expected: before.label.clone(), replacement: after.label.clone() },
            "outline" => StockFieldEdit::Outline { expected: before.outline.clone(), replacement: after.outline.clone() },
            "holes" => StockFieldEdit::Holes { expected: before.holes.clone(), replacement: after.holes.clone() },
            "zones" => StockFieldEdit::Zones { expected: before.zones.clone(), replacement: after.zones.clone() },
            "cost" => StockFieldEdit::Cost { expected: before.cost, replacement: after.cost },
            "material" => StockFieldEdit::Material { expected: before.material.clone(), replacement: after.material.clone() },
            "thickness" => StockFieldEdit::Thickness { expected: before.thickness, replacement: after.thickness },
            "grainDegrees" => StockFieldEdit::GrainDegrees { expected: before.grain_degrees, replacement: after.grain_degrees },
            "remnant" => StockFieldEdit::Remnant { expected: before.remnant, replacement: after.remnant },
            "marginLeft" => StockFieldEdit::MarginLeft { expected: before.margin.left, replacement: after.margin.left },
            "marginRight" => StockFieldEdit::MarginRight { expected: before.margin.right, replacement: after.margin.right },
            "marginTop" => StockFieldEdit::MarginTop { expected: before.margin.top, replacement: after.margin.top },
            "marginBottom" => StockFieldEdit::MarginBottom { expected: before.margin.bottom, replacement: after.margin.bottom },
            _ => return None,
        };
        Some(Self { id: before.id.clone(), edit })
    }
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangeStock
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangeStock>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "stock", kind: "change-stock", record: "ChangedStock" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change stock \"{}\"", self.id), &format!("Material \"{}\" ändern", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangeStock
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangeStock>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeStock
