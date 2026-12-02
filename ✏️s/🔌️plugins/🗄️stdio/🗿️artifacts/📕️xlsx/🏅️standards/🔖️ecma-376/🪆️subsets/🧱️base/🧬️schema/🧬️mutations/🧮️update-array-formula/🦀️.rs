//! 🧮️ Atomic array-formula cache invalidation and anchor rewrite.

use super::*;

/// 📄️ One retained array member for an exact inverse.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ArrayFormulaNode {
    pub path: Vec<usize>,
    pub node: XmlNode,
}

/// 🔁️ Updates an existing array group in one revision-bound mutation.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct UpdateArrayFormula {
    pub address: cell_address::XlsxCellAddress,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub cache: Option<Vec<XlsxCellValue>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<Vec<ArrayFormulaNode>>,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for UpdateArrayFormula {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "update", entity: "array-formula", kind: "update-array-formula", record: "UpdateArrayFormula" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Update array formula", "Matrixformel aktualisieren") }
    fn target(&self) -> Vec<String> {
        vec!["xmlParts".into(), self.address.part_path.clone(), "document".into(), "root".into()]
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for UpdateArrayFormula {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> { plan_outcome(canonical_edit::update_array_formula_plan(base, self)) }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> { Ok(plan_inverse(canonical_edit::update_array_formula_plan(base, self))) }
}
