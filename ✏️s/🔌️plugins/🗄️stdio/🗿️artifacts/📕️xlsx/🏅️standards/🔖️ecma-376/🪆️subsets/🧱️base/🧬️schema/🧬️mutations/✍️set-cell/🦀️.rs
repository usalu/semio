//! ✍️ `set-cell` — authored as its own mutation leaf. It builds its own sparse diff and concrete inverse from its payload and reads of `base`.

use super::*;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{ReplacementMutationFields, SetCellReplacementSource};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetCell {
    pub address: cell_address::XlsxCellAddress,
    pub value: XlsxCellValue,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<XmlNode>,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for SetCell {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "cell", kind: "set-cell", record: "SetCell" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set cell", "Zelle setzen")
    }
    fn target(&self) -> Vec<String> {
        let mut target = vec!["xmlParts".into(), self.address.part_path.clone(), "document".into(), "root".into()];
        target.extend(self.address.node_path.iter().map(usize::to_string));
        target
    }
}

impl SetCellReplacementSource for SetCell {
    fn replacement_fields(&self) -> Option<ReplacementMutationFields<'_>> {
        Some(ReplacementMutationFields { address: &self.address, value: &self.value, node: &self.node })
    }
}

impl SetCellReplacementSource for XlsxMutation {
    fn replacement_fields(&self) -> Option<ReplacementMutationFields<'_>> {
        match self { Self::SetCell(edit) => edit.replacement_fields(), _ => None }
    }
}

unsafe impl semio_s_artifact_stdio_xlsx_base_retained_inverse::ReplacementInverseRow<XlsxCellValue> for XlsxMutation {
    fn from_replacement_inverse(address: cell_address::XlsxCellAddress, value: XlsxCellValue, original: XmlNode) -> Self {
        Self::SetCell(SetCell { address, value, node: Some(original) })
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for SetCell {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(canonical_edit::set_cell_plan(base, &self.address, &self.value, self.node.as_ref()))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(canonical_edit::set_cell_plan(base, &self.address, &self.value, self.node.as_ref())))
    }
}
//#endregion 🔖️Payload
