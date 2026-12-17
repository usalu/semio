//! ✂️ Clears bounded worksheet cells with an exact validated inverse.

use super::*;
use xlsx_model::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ClearCell { pub row: u32, pub column: u32 }

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ClearedCellsRestore { pub revision: String, pub document: XmlDiff }

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct ClearCells {
    pub worksheet: XlsxWorksheetAddress,
    pub cells: Vec<ClearCell>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<ClearedCellsRestore>,
}


fn part_diff(path: &str, document: XmlDiff) -> XlsxDiff {
    XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified: vec![XlsxXmlPartModification { id: path.into(), patch: XlsxXmlPartDiff { content_type: None, document: Some(document) } }], ..Default::default() }), ..Default::default() }
}
impl ClearCells {
    pub fn plan(&self, base: &XlsxSnapshot, undo: bool) -> Result<(XlsxDiff, Option<Self>), String> {
        let cells: Vec<_> = self.cells.iter().map(|cell| (cell.row, cell.column)).collect();
        let (document, inverse) = if let Some(restore) = &self.restore {
            xlsx_inferences::cell_address::resolve_xlsx_worksheet_address(base, &self.worksheet)?;
            let diff = part_diff(&self.worksheet.part_path, restore.document.clone());
            let candidate = protocol::apply_diff_cold(&diff, base).map_err(|error| error.to_string())?;
            let root = xlsx_inferences::inventory::part_root(&candidate, &self.worksheet.part_path)?;
            let original = xlsx_inferences::cell_address::worksheet_address_in(&candidate, &self.worksheet.part_path, root, self.worksheet.node_path.clone())?;
            if original.revision != restore.revision { return Err("bulk clear inverse has an unexpected original revision".into()); }
            let checked = clear_cell_patch(&candidate, &original, &cells)?;
            if checked.inverse != restore.document || checked.after.as_ref() != Some(&self.worksheet) { return Err("bulk clear inverse changes unrelated worksheet content".into()); }
            let inverse = undo.then(|| Self { worksheet: original, cells: self.cells.clone(), restore: None });
            (restore.document.clone(), inverse)
        } else {
            let patch = clear_cell_patch(base, &self.worksheet, &cells)?;
            let inverse = if undo { patch.after.map(|worksheet| Self { worksheet, cells: self.cells.clone(), restore: Some(ClearedCellsRestore { revision: self.worksheet.revision.clone(), document: patch.inverse }) }) } else { None };
            (patch.document, inverse)
        };
        let diff = if document.root.is_none() { XlsxDiff::default() } else { part_diff(&self.worksheet.part_path, document) };
        Ok((diff, inverse))
    }
}

