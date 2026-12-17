//! ➕️ Inserts a group of vacant worksheet cells, with one exact reversal.

use super::*;
use semio_s_artifact_stdio_xlsx_base_worksheet_cells::vacant_cell_patch;
use xlsx_model::snapshot::XlsxCell;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_cells::MAX_INSERTED_CELLS;

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct InsertedCellsRestore {
    pub revision: String,
    pub rows: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct InsertCells {
    pub worksheet: cell_address::XlsxWorksheetAddress,
    pub cells: Vec<XlsxCell>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<InsertedCellsRestore>,
}

impl InsertCells {
    fn plan(&self, base: &XlsxSnapshot, undo: bool) -> Result<XlsxPlan, String> {
        let restore = self.restore.as_ref().map(|plan| (plan.rows.as_slice(), plan.revision.as_str()));
        let patch = vacant_cell_patch(base, &self.worksheet, &self.cells, restore, undo)?;
        let diff = canonical_edit::modified_parts(vec![(self.worksheet.part_path.clone(), patch.document)]);
        let inverse = patch.after.filter(|_| undo).map(|worksheet| XlsxMutation::InsertCells(Self {
            worksheet, cells: self.cells.clone(), restore: self.restore.is_none().then(|| InsertedCellsRestore {
                revision: self.worksheet.revision.clone(), rows: patch.created_rows,
            }),
        })).into_iter().collect();
        Ok(XlsxPlan { diff, inverse })
    }
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for InsertCells {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "insert", entity: "cells", kind: "insert-cells", record: "InsertCells" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Insert cells", "Zellen einfügen") }
    fn target(&self) -> Vec<String> { vec!["xmlParts".into(), self.worksheet.part_path.clone(), "document".into(), "root".into()] }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for InsertCells {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> { plan_outcome(self.plan(base, false)) }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> { Ok(plan_inverse(self.plan(base, true))) }
}
