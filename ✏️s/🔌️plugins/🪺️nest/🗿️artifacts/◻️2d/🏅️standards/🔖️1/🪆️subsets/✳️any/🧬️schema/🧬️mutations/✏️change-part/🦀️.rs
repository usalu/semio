//! ✏️ `change-part`: Applies one guarded part field transition.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dContour, Nest2dOrientation, Nest2dPart, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ The observed and desired values of one part field.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum PartFieldEdit {
    Label { expected: Option<String>, replacement: Option<String> },
    Outline { expected: Nest2dContour, replacement: Nest2dContour },
    Holes { expected: Vec<Nest2dContour>, replacement: Vec<Nest2dContour> },
    Priority { expected: i32, replacement: i32 },
    Value { expected: f64, replacement: f64 },
    Orientation { expected: Nest2dOrientation, replacement: Nest2dOrientation },
    Mirrorable { expected: bool, replacement: bool },
    GrainDegrees { expected: Option<f64>, replacement: Option<f64> },
    Material { expected: Option<String>, replacement: Option<String> },
    Thickness { expected: Option<f64>, replacement: Option<f64> },
    Spacing { expected: Option<f64>, replacement: Option<f64> },
    AllowedStockIds { expected: Vec<String>, replacement: Vec<String> },
    Group { expected: Option<String>, replacement: Option<String> },
    MinimumGrade { expected: Option<u32>, replacement: Option<u32> },
 }

impl PartFieldEdit {
    /// ↩️ Swaps the guarded values for undo.
    pub fn inverse(&self) -> Self {
        match self {
            Self::Label { expected, replacement } => Self::Label { expected: replacement.clone(), replacement: expected.clone() },
            Self::Outline { expected, replacement } => Self::Outline { expected: replacement.clone(), replacement: expected.clone() },
            Self::Holes { expected, replacement } => Self::Holes { expected: replacement.clone(), replacement: expected.clone() },
            Self::Priority { expected, replacement } => Self::Priority { expected: replacement.clone(), replacement: expected.clone() },
            Self::Value { expected, replacement } => Self::Value { expected: replacement.clone(), replacement: expected.clone() },
            Self::Orientation { expected, replacement } => Self::Orientation { expected: replacement.clone(), replacement: expected.clone() },
            Self::Mirrorable { expected, replacement } => Self::Mirrorable { expected: replacement.clone(), replacement: expected.clone() },
            Self::GrainDegrees { expected, replacement } => Self::GrainDegrees { expected: replacement.clone(), replacement: expected.clone() },
            Self::Material { expected, replacement } => Self::Material { expected: replacement.clone(), replacement: expected.clone() },
            Self::Thickness { expected, replacement } => Self::Thickness { expected: replacement.clone(), replacement: expected.clone() },
            Self::Spacing { expected, replacement } => Self::Spacing { expected: replacement.clone(), replacement: expected.clone() },
            Self::AllowedStockIds { expected, replacement } => Self::AllowedStockIds { expected: replacement.clone(), replacement: expected.clone() },
            Self::Group { expected, replacement } => Self::Group { expected: replacement.clone(), replacement: expected.clone() },
            Self::MinimumGrade { expected, replacement } => Self::MinimumGrade { expected: replacement.clone(), replacement: expected.clone() },
        }
    }
}

//#region 🔖️ChangePart
/// ✏️ Changes one part field while preserving independent concurrent edits.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangePart {
    pub id: String,
    pub edit: PartFieldEdit,
}

impl ChangePart {
    /// 🧷️ Captures a typed field transition from two versions of the same part.
    pub fn between(before: &Nest2dPart, after: &Nest2dPart, field: &str) -> Option<Self> {
        if before.id != after.id { return None; }
        let edit = match field {
            "label" => PartFieldEdit::Label { expected: before.label.clone(), replacement: after.label.clone() },
            "outline" => PartFieldEdit::Outline { expected: before.outline.clone(), replacement: after.outline.clone() },
            "holes" => PartFieldEdit::Holes { expected: before.holes.clone(), replacement: after.holes.clone() },
            "priority" => PartFieldEdit::Priority { expected: before.priority.clone(), replacement: after.priority.clone() },
            "value" => PartFieldEdit::Value { expected: before.value.clone(), replacement: after.value.clone() },
            "orientation" => PartFieldEdit::Orientation { expected: before.orientation.clone(), replacement: after.orientation.clone() },
            "mirrorable" => PartFieldEdit::Mirrorable { expected: before.mirrorable.clone(), replacement: after.mirrorable.clone() },
            "grainDegrees" => PartFieldEdit::GrainDegrees { expected: before.grain_degrees.clone(), replacement: after.grain_degrees.clone() },
            "material" => PartFieldEdit::Material { expected: before.material.clone(), replacement: after.material.clone() },
            "thickness" => PartFieldEdit::Thickness { expected: before.thickness.clone(), replacement: after.thickness.clone() },
            "spacing" => PartFieldEdit::Spacing { expected: before.spacing.clone(), replacement: after.spacing.clone() },
            "allowedStockIds" => PartFieldEdit::AllowedStockIds { expected: before.allowed_stock_ids.clone(), replacement: after.allowed_stock_ids.clone() },
            "group" => PartFieldEdit::Group { expected: before.group.clone(), replacement: after.group.clone() },
            "minimumGrade" => PartFieldEdit::MinimumGrade { expected: before.minimum_grade.clone(), replacement: after.minimum_grade.clone() },
            _ => return None,
        };
        Some(Self { id: before.id.clone(), edit })
    }
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangePart
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangePart>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "part", kind: "change-part", record: "ChangedPart" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change part \"{}\"", self.id), &format!("Teil \"{}\" ändern", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangePart
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangePart>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangePart
