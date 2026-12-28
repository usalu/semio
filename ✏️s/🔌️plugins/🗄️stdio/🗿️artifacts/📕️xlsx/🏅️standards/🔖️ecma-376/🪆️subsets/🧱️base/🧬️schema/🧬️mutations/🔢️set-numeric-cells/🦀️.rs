//! 🔢 Typed numeric text updates for one revision-bound worksheet.

use super::*;

/// 📍 One existing worksheet cell and its replacement numeric lexeme.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct NumericCellLexeme {
    pub row: u32,
    pub column: u32,
    pub lexeme: String,
}

/// 🔢 A batch of numeric text replacements on one worksheet.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetNumericCells {
    pub worksheet: cell_address::XlsxWorksheetAddress,
    pub cells: Vec<NumericCellLexeme>,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for SetNumericCells {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "numeric-cells", kind: "set-numeric-cells", record: "SetNumericCells" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set numeric cells", "Numerische Zellen setzen") }
    fn target(&self) -> Vec<String> { vec!["xmlParts".into(), self.worksheet.part_path.clone(), "document".into(), "root".into()] }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for SetNumericCells {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> { plan_outcome(canonical_edit::set_numeric_cells_plan(base, self, false)) }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> { Ok(plan_inverse(canonical_edit::set_numeric_cells_plan(base, self, true))) }
}
