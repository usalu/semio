//! ➕️ Inserts one revision-bound cell into a canonical SpreadsheetML vacancy.

use super::*;

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct InsertCell {
    pub address: cell_address::XlsxCellVacancyAddress,
    pub value: XlsxCellValue,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<XmlNode>,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for InsertCell {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "insert", entity: "cell", kind: "insert-cell", record: "InsertCell" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Insert cell", "Zelle einfügen")
    }
    fn target(&self) -> Vec<String> {
        let mut target = vec!["xmlParts".into(), self.address.worksheet.part_path.clone(), "document".into(), "root".into()];
        target.extend(self.address.worksheet.node_path.iter().map(usize::to_string));
        target.push(self.address.row.to_string());
        target.push(self.address.column.to_string());
        target
    }
}

impl semio_s_artifact_stdio_xlsx_base_retained_store::NumericInsertionInverse for XlsxMutation {
    fn numeric_inverse_frame_demand() -> semio_framework_value::RetirementDemand { retained_inverse::scalar_inverse_frame_demand() }

    fn frame_numeric_insertion_inverse(
        revision: &retained_insert::ScalarInverseRevision, sources: &retained_insert::ScalarNumericInverseSources<'_, '_, '_>,
        parts: &mut retained_insert::ScalarInverseParts<Self>, output: &mut Option<Vec<Self>>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        retained_inverse::frame_scalar_inverse(revision, sources.root, sources.inserted, parts, output, effect)
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for InsertCell {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(canonical_edit::insert_cell_plan(base, &self.address, &self.value, self.node.as_ref()))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(canonical_edit::insert_cell_plan(base, &self.address, &self.value, self.node.as_ref())))
    }
}
