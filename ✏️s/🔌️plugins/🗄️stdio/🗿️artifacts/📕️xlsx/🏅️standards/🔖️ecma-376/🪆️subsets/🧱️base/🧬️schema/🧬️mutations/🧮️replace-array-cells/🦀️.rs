//! 🧮️ Atomic replacement of a complete array rectangle.

use super::*;

/// 📍️ One selected matrix coordinate and its new scalar value.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ArrayCellValue {
    pub row: u32,
    pub column: u32,
    pub value: XlsxCellValue,
}

/// 🔁️ Replaces a complete array group with scalar cells, or restores its exact prior XML.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ReplaceArrayCells {
    pub worksheet: cell_address::XlsxWorksheetAddress,
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
    pub cells: Vec<ArrayCellValue>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<XmlNode>,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for ReplaceArrayCells {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "array-cells", kind: "replace-array-cells", record: "ReplaceArrayCells" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Replace array cells", "Matrixzellen ersetzen") }
    fn target(&self) -> Vec<String> { vec!["xmlParts".into(), self.worksheet.part_path.clone(), "document".into(), "root".into()] }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for ReplaceArrayCells {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> { plan_outcome(canonical_edit::replace_array_cells_plan(base, self)) }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> { Ok(plan_inverse(canonical_edit::replace_array_cells_plan(base, self))) }
}
