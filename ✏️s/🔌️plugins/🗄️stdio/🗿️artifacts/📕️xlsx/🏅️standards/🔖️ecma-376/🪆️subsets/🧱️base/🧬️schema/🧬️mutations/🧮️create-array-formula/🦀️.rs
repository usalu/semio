//! 🧮️ Atomic creation of a new array-formula group.

use super::*;


/// ➕️ Creates an array group on a vacant revision-bound worksheet rectangle.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct CreateArrayFormula {
    pub worksheet: cell_address::XlsxWorksheetAddress,
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
    pub dynamic: bool,
    pub formula: String,
}

/// 🔎️ Checks bounds, worksheet revision, vacancy, and array overlap without applying a mutation.
pub fn validate_create_array_formula(snapshot: &XlsxSnapshot, creation: &CreateArrayFormula) -> Result<(), String> {
    canonical_edit::validate_array_creation(snapshot, creation)
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for CreateArrayFormula {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "create", entity: "array-formula", kind: "create-array-formula", record: "CreateArrayFormula" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Create array formula", "Matrixformel erstellen") }
    fn target(&self) -> Vec<String> { vec!["xmlParts".into(), self.worksheet.part_path.clone(), "document".into(), "root".into()] }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for CreateArrayFormula {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> { plan_outcome(canonical_edit::create_array_formula_plan(base, self, canonical_edit::ArrayCreationPlanMode::Forward)) }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> { Ok(plan_inverse(canonical_edit::create_array_formula_plan(base, self, canonical_edit::ArrayCreationPlanMode::WithInverse))) }
}
