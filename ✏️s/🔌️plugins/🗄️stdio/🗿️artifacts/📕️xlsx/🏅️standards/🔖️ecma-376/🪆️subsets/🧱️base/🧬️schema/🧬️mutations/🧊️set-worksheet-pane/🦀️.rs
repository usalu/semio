//! 🧊️ Revision-bound worksheet pane edits and their exact inverse.

use super::*;
use semio_s_artifact_stdio_xml::schema::diff::XmlDiff;
use semio_s_artifact_stdio_xlsx_base_worksheet_cells::{pane_view_revision, worksheet_pane_patch, PaneEdit};
use xlsx_model::diff::{XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct PaneUndo { pub revision: String, pub document: XmlDiff }

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetWorksheetPane {
    pub worksheet: cell_address::XlsxWorksheetAddress,
    pub workbook_view_id: u32,
    pub revision: String,
    pub freeze: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub restore: Option<PaneUndo>,
}

fn part_diff(path: &str, document: XmlDiff) -> XlsxDiff {
    XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified: vec![XlsxXmlPartModification { id: path.into(), patch: XlsxXmlPartDiff { content_type: None, document: Some(document) } }], ..Default::default() }), ..Default::default() }
}

fn readdress(snapshot: &XlsxSnapshot, original: &cell_address::XlsxWorksheetAddress) -> Result<cell_address::XlsxWorksheetAddress, String> {
    let root = xlsx_inferences::inventory::part_root(snapshot, &original.part_path)?;
    let XmlNode::Element { children, .. } = root else { return Err("worksheet root is not an element".into()); };
    let mut found = None;
    for index in 0..children.len() {
        if let Ok(address) = cell_address::worksheet_address_in(snapshot, &original.part_path, root, vec![index]) {
            if address.namespace_uri == original.namespace_uri && address.local_name == original.local_name {
                if found.replace(address).is_some() { return Err("worksheet sheetData is ambiguous".into()); }
            }
        }
    }
    found.ok_or_else(|| "worksheet sheetData is missing".into())
}

impl SetWorksheetPane {
    /// 🪪️ Binds a gesture to its worksheet and selected view revision.
    pub fn minted(base: &XlsxSnapshot, sheet: &str, freeze: bool) -> Result<Self, String> {
        let worksheet = cell_address::xlsx_worksheet_address(base, sheet)?;
        let revision = pane_view_revision(base, &worksheet.part_path, 0)?;
        Ok(Self { worksheet, workbook_view_id: 0, revision, freeze, restore: None })
    }

    /// ↔️ Builds the scoped patch and, when requested, its validated exact inverse.
    pub fn plan(&self, base: &XlsxSnapshot, undo: bool) -> Result<(XlsxDiff, Option<Self>), String> {
        cell_address::resolve_xlsx_worksheet_address(base, &self.worksheet)?;
        let path = &self.worksheet.part_path;
        let edit = if self.freeze { PaneEdit::FreezeTopRow } else { PaneEdit::Unfreeze };
        if let Some(restore) = &self.restore {
            let diff = part_diff(path, restore.document.clone());
            let candidate = protocol::apply_diff_cold(&diff, base).map_err(|error| error.to_string())?;
            if pane_view_revision(&candidate, path, self.workbook_view_id)? != restore.revision { return Err("worksheet pane inverse has an unexpected original revision".into()); }
            let patch = worksheet_pane_patch(&candidate, path, self.workbook_view_id, &restore.revision, edit)?.ok_or("worksheet pane inverse has no forward edit")?;
            if patch.after_revision != self.revision || patch.undo(base, path)? != restore.document { return Err("worksheet pane inverse changes unrelated content".into()); }
            let inverse = if undo { Some(Self { worksheet: readdress(&candidate, &self.worksheet)?, workbook_view_id: self.workbook_view_id, revision: restore.revision.clone(), freeze: self.freeze, restore: None }) } else { None };
            return Ok((diff, inverse));
        }
        let Some(patch) = worksheet_pane_patch(base, path, self.workbook_view_id, &self.revision, edit)? else { return Ok((XlsxDiff::default(), None)); };
        let diff = part_diff(path, patch.document.clone());
        let inverse = if undo {
            let candidate = protocol::apply_diff_cold(&diff, base).map_err(|error| error.to_string())?;
            Some(Self { worksheet: readdress(&candidate, &self.worksheet)?, workbook_view_id: self.workbook_view_id, revision: patch.after_revision.clone(), freeze: self.freeze, restore: Some(PaneUndo { revision: self.revision.clone(), document: patch.undo(&candidate, path)? }) })
        } else { None };
        Ok((diff, inverse))
    }
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for SetWorksheetPane {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "worksheet-pane", kind: "set-worksheet-pane", record: "SetWorksheetPane" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set worksheet pane", "Arbeitsblattfixierung setzen") }
    fn target(&self) -> Vec<String> { Vec::new() }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for SetWorksheetPane {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        match self.plan(base, false) { Ok((diff, _)) => protocol::MutationOutcome::new(diff), Err(error) => protocol::MutationOutcome::error("mutation.target-mismatch", error, ["xmlParts"]) }
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(self.plan(base, true).ok().and_then(|(_, inverse)| inverse).map(XlsxMutation::SetWorksheetPane).into_iter().collect())
    }
}
