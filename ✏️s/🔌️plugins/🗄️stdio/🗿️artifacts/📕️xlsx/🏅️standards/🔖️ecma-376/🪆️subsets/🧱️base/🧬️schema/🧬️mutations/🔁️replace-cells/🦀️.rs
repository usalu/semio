//! 🔁️ Replaces a worksheet's occupied scalar cells in one reversible patch.

use super::*;
use xlsx_model::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta};
use xlsx_model::snapshot::XlsxCell;

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceCells {
    pub worksheet: XlsxWorksheetAddress,
    pub cells: Vec<XlsxCell>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<Vec<XmlNode>>,
}

impl ReplaceCells {
    /// 🔁️ Returns the worksheet patch and, when requested, its exact reverse.
    pub fn plan(&self, base: &XlsxSnapshot, undo: bool) -> Result<(XlsxDiff, Option<Self>), String> {
        let patch = replacement_cell_patch(base, &self.worksheet, &self.cells, self.restore.as_deref(), undo)?;
        let diff = if patch.document.root.is_none() { XlsxDiff::default() } else {
            let modified = vec![XlsxXmlPartModification {
                id: self.worksheet.part_path.clone(),
                patch: XlsxXmlPartDiff { content_type: None, document: Some(patch.document) },
            }];
            XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified, ..Default::default() }), ..Default::default() }
        };
        let inverse = patch.inverse.map(|(worksheet, nodes)| Self {
            worksheet, cells: self.cells.clone(), restore: Some(nodes),
        });
        Ok((diff, inverse))
    }
}
