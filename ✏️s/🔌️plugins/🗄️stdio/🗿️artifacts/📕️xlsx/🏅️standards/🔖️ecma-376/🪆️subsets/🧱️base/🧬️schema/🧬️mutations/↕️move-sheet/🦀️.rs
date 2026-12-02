//! ↕️ `move-sheet` — authored as its own mutation leaf. It reorders the `sheets` of the workbook part and re-points the positional references (`definedName@localSheetId`, `workbookView@activeTab`); its concrete inverse moves the sheet back.

use super::*;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct MoveSheet {
    pub name: String,
    pub index: usize,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for MoveSheet {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "move", entity: "sheet", kind: "move-sheet", record: "MoveSheet" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Move sheet", "Arbeitsblatt verschieben")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for MoveSheet {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(recalculation::sheet_plan(base, recalculation::SheetChange::Move { name: self.name.clone(), index: self.index }, false))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(recalculation::sheet_plan(base, recalculation::SheetChange::Move { name: self.name.clone(), index: self.index }, true)))
    }
}
//#endregion 🔖️Payload
