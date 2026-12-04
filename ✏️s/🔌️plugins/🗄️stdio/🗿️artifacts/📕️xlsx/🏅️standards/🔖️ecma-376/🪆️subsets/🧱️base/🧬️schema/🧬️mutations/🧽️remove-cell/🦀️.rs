//! 🔻️ `remove-cell` — authored as its own mutation leaf. It builds its own sparse diff and concrete inverse from its payload and reads of `base`.

use super::*;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RemoveCell {
    pub address: cell_address::XlsxCellAddress,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_row: bool,
}

impl semio_s_artifact_stdio_xlsx_base_retained_remove::NumericRemoveMutationSource for RemoveCell {
    fn remove_cell_fields(&self) -> (&cell_address::XlsxCellAddress, bool) { (&self.address, self.keep_row) }
}

impl semio_s_artifact_stdio_xlsx_base_retained_store::NumericRemovalMutation for XlsxMutation {
    type Remove = RemoveCell;
    fn numeric_removal(&self) -> Option<&Self::Remove> {
        match self { XlsxMutation::RemoveCell(remove) => Some(remove), _ => None }
    }
    fn numeric_removal_inverse(address: cell_address::XlsxCellVacancyAddress, value: XlsxCellValue) -> Self {
        XlsxMutation::InsertCell(insert_cell::InsertCell { address, value, node: None })
    }
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for RemoveCell {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "cell", kind: "remove-cell", record: "RemoveCell" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Remove cell", "Zelle entfernen")
    }
    fn target(&self) -> Vec<String> {
        let mut target = vec!["xmlParts".into(), self.address.part_path.clone(), "document".into(), "root".into()];
        target.extend(self.address.node_path.iter().map(usize::to_string));
        target
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for RemoveCell {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(canonical_edit::remove_cell_plan(base, &self.address, self.keep_row))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(canonical_edit::remove_cell_plan(base, &self.address, self.keep_row)))
    }
}
//#endregion 🔖️Payload
