//! 🏷️ `rename-sheet` — authored as its own mutation leaf. It builds its own sparse diff and concrete inverse from its payload and reads of `base`.

use super::*;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RenameSheet {
    pub name: String,
    pub new_name: String,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for RenameSheet {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "rename", entity: "sheet", kind: "rename-sheet", record: "RenameSheet" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Rename sheet", "Arbeitsblatt umbenennen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for RenameSheet {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(recalculation::sheet_plan(base, recalculation::SheetChange::Rename { name: self.name.clone(), new_name: self.new_name.clone() }, false))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(recalculation::sheet_plan(base, recalculation::SheetChange::Rename { name: self.name.clone(), new_name: self.new_name.clone() }, true)))
    }
}
//#endregion 🔖️Payload
