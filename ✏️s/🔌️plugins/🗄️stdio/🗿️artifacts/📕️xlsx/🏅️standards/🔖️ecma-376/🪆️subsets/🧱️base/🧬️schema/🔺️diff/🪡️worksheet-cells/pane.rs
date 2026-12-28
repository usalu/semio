//! 🪟️ Revision-bound worksheet pane edits and exact inverse XML patches.

use super::*;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff, diff_at_path}, snapshot::XmlAttr};
use xlsx_inferences::{cell_address::{resolve_xlsx_worksheet_address, worksheet_pane::{PaneState, WorksheetPaneCursor, WorksheetPaneStatus}}, inventory::{part_root, qualified_like}};
use xlsx_model::vocabulary::{attribute_value, element_matches, namespace_scope, revision::{MaterializedRevisionView, RevisionHashStream, XmlRevisionView}};

const MAX_NODES: usize = 16_384;
const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;

/// 🧊️ The supported worksheet-view gestures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneEdit { FreezeTopRow, Unfreeze }

/// ↔️ The forward diff and a source-bound exact inverse for the selected view.
pub struct PanePatch {
    pub document: XmlDiff,
    pub after_revision: String,
    inverse: XmlDiff,
    before_revision: String,
    part_path: String,
    workbook_view_id: u32,
}

impl PanePatch {
    /// ♻️ Returns the exact reverse diff only against the view produced by this patch.
    pub fn undo(&self, snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress) -> Result<XmlDiff, String> {
        if worksheet.part_path != self.part_path { return Err("worksheet pane undo source changed".into()); }
        let root = root(snapshot, worksheet)?;
        let (path, _, _, _) = selected(root, worksheet, self.workbook_view_id)?;
        if revision(&MaterializedRevisionView::new(root), &path)? != self.after_revision { return Err("worksheet pane undo is stale".into()); }
        let overlay = XmlPatchView::new(root, self.inverse.root.as_ref().ok_or("worksheet pane inverse missing root")?).map_err(|error| error.to_string())?;
        if revision(&overlay, &path)? != self.before_revision { return Err("worksheet pane undo changes its original view".into()); }
        Ok(self.inverse.clone())
    }
}

fn bounded(root: &XmlNode) -> Result<(), String> {
    let mut stack = vec![root];
    let mut count = 0usize;
    let mut bytes = 0usize;
    while let Some(node) = stack.pop() {
        count += 1;
        if count > MAX_NODES { return Err("worksheet pane edit exceeds the cold node limit".into()); }
        match node {
            XmlNode::Element { name, attrs, children } => {
                count = count.saturating_add(attrs.len());
                if count.saturating_add(stack.len()).saturating_add(children.len()) > MAX_NODES { return Err("worksheet pane edit exceeds the cold node limit".into()); }
                bytes = bytes.saturating_add(name.len());
                for attr in attrs { bytes = bytes.saturating_add(attr.name.len()).saturating_add(attr.value.len()); }
                stack.extend(children);
            }
            XmlNode::Text { text } | XmlNode::CData { text } | XmlNode::Comment { text } => bytes = bytes.saturating_add(text.len()),
            XmlNode::ProcessingInstruction { target, data } => bytes = bytes.saturating_add(target.len()).saturating_add(data.len()),
        }
        if bytes > MAX_TEXT_BYTES { return Err("worksheet pane edit exceeds the cold text limit".into()); }
    }
    Ok(())
}

fn root<'a>(snapshot: &'a XlsxSnapshot, worksheet: &XlsxWorksheetAddress) -> Result<&'a XmlNode, String> {
    if snapshot.xml_parts.len() > 64 || worksheet.part_path.len() > 512 { return Err("worksheet pane edit exceeds the cold package limit".into()); }
    let root = part_root(snapshot, &worksheet.part_path)?;
    bounded(root)?;
    resolve_xlsx_worksheet_address(snapshot, worksheet)?;
    Ok(root)
}

fn selected<'a>(root: &'a XmlNode, worksheet: &XlsxWorksheetAddress, workbook_view_id: u32) -> Result<([usize; 2], Option<usize>, WorksheetPaneStatus, WorksheetPaneCursor), String> {
    let mut cursor = WorksheetPaneCursor::default();
    let status = loop {
        match cursor.advance(root, [0; 32], workbook_view_id, 256).map_err(str::to_string)?.1 {
            WorksheetPaneStatus::Progress => (),
            status => break status,
        }
    };
    let (path, pane) = cursor.paths(root, [0; 32], workbook_view_id).map_err(str::to_string)?.ok_or("worksheet view does not exist")?;
    let XmlNode::Element { children: roots, .. } = root else { return Err("worksheet root is not an element".into()) };
    let views = roots.get(path[0]).ok_or("worksheet views changed")?;
    let XmlNode::Element { children: view_nodes, .. } = views else { return Err("worksheet views changed".into()) };
    let root_scope = namespace_scope(&[], root);
    let views_scope = namespace_scope(&root_scope, views);
    let mut matches = 0;
    for candidate in view_nodes {
        let scope = namespace_scope(&views_scope, candidate);
        if !element_matches(candidate, &scope, &[worksheet.namespace_uri.as_str()], "sheetView")? { continue; }
        let raw = attribute_value(candidate, &scope, &[""], "workbookViewId")?.ok_or("worksheet view ID missing")?;
        let id = raw.trim().parse::<u32>().map_err(|_| "worksheet view ID invalid")?;
        if id == workbook_view_id { matches += 1; }
    }
    if matches != 1 { return Err("worksheet view ID is ambiguous".into()); }
    let view = view_nodes.get(path[1]).ok_or("worksheet view changed")?;
    let XmlNode::Element { children: children, .. } = view else { return Err("worksheet view changed".into()) };
    let view_scope = namespace_scope(&views_scope, view);
    let mut panes = 0;
    for child in children {
        let scope = namespace_scope(&view_scope, child);
        if element_matches(child, &scope, &[worksheet.namespace_uri.as_str()], "pane")? { panes += 1; }
    }
    if panes > 1 { return Err("worksheet view pane is ambiguous".into()); }
    Ok((path, pane, status, cursor))
}

fn revision<V: XmlRevisionView>(view: &V, path: &[usize]) -> Result<String, String> {
    let mut stream = RevisionHashStream::default();
    stream.append_address_in(view, path).map_err(str::to_string)?;
    Ok(stream.revision())
}

/// 🪪️ Computes a view-subtree revision independently of the sheetData revision.
pub fn pane_view_revision(snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, workbook_view_id: u32) -> Result<String, String> {
    let root = root(snapshot, worksheet)?;
    let (path, _, _, _) = selected(root, worksheet, workbook_view_id)?;
    revision(&MaterializedRevisionView::new(root), &path)
}

fn branch(children: XmlChildrenDiff) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() }) }

/// 🧾️ Plans one exact pane edit and its reverse, refusing a stale view revision.
pub fn worksheet_pane_patch(snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, workbook_view_id: u32, expected_revision: &str, edit: PaneEdit) -> Result<Option<PanePatch>, String> {
    let root = root(snapshot, worksheet)?;
    let (path, pane_index, status, cursor) = selected(root, worksheet, workbook_view_id)?;
    if revision(&MaterializedRevisionView::new(root), &path)? != expected_revision { return Err("worksheet pane view is stale".into()); }
    let XmlNode::Element { children: roots, .. } = root else { return Err("worksheet root changed".into()) };
    let XmlNode::Element { children: views, .. } = &roots[path[0]] else { return Err("worksheet views changed".into()) };
    let XmlNode::Element { name, children, .. } = &views[path[1]] else { return Err("worksheet view changed".into()) };
    let previous = pane_index.map(|index| &children[index]);
    if let Some(XmlNode::Element { children, .. }) = previous {
        if !children.is_empty() { return Err("worksheet pane has unsupported content".into()); }
    }
    let fields = cursor.attributes(root, [0; 32], workbook_view_id).map_err(str::to_string)?;
    if let Some(fields) = fields {
        for raw in [fields.x_split, fields.y_split].into_iter().flatten() {
            let value = raw.trim().parse::<f64>().map_err(|_| "worksheet pane split is invalid")?;
            if !value.is_finite() || value < 0.0 { return Err("worksheet pane split is invalid".into()); }
        }
        if edit == PaneEdit::FreezeTopRow && status == WorksheetPaneStatus::Pane(PaneState::Frozen)
            && fields.x_split.map_or(true, |v| v.trim().parse::<f64>() == Ok(0.0))
            && fields.y_split.is_some_and(|v| v.trim().parse::<f64>() == Ok(1.0)) { return Ok(None); }
    }
    if edit == PaneEdit::Unfreeze && !matches!(status, WorksheetPaneStatus::Pane(PaneState::Frozen | PaneState::FrozenSplit)) { return Ok(None); }
    let mut forward = XmlChildrenDiff::default();
    let mut inverse = XmlChildrenDiff::default();
    match (edit, pane_index) {
        (PaneEdit::Unfreeze, Some(index)) => {
            forward.removed.push(index);
            inverse.added.push(XmlChildAdded { index, item: previous.expect("pane exists").clone() });
        }
        (PaneEdit::FreezeTopRow, existing) => {
            let (pane_name, mut attrs) = match previous {
                Some(XmlNode::Element { name, attrs, .. }) => (name.clone(), attrs.clone()),
                Some(_) => return Err("worksheet pane is not an element".into()),
                None => (qualified_like(name, "pane"), Vec::new()),
            };
            attrs.retain(|attr| !matches!(attr.name.as_str(), "xSplit" | "ySplit" | "topLeftCell" | "activePane" | "state"));
            attrs.extend([("ySplit", "1"), ("topLeftCell", "A2"), ("activePane", "bottomLeft"), ("state", "frozen")].into_iter().map(|(name, value)| XmlAttr { name: name.into(), value: value.into() }));
            let replacement = XmlNode::Element { name: pane_name, attrs, children: Vec::new() };
            match existing {
                Some(index) => {
                    forward.modified.push(XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(replacement) } });
                    inverse.modified.push(XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(previous.expect("pane exists").clone()) } });
                }
                None => {
                    forward.added.push(XmlChildAdded { index: 0, item: replacement });
                    inverse.removed.push(0);
                }
            }
        }
        (PaneEdit::Unfreeze, None) => return Ok(None),
    }
    let document = diff_at_path(&path, branch(forward));
    let inverse = diff_at_path(&path, branch(inverse));
    let overlay = XmlPatchView::new(root, document.root.as_ref().ok_or("worksheet pane patch missing root")?).map_err(|error| error.to_string())?;
    let after_revision = revision(&overlay, &path)?;
    Ok(Some(PanePatch { document, inverse, after_revision, before_revision: expected_revision.into(), part_path: worksheet.part_path.clone(), workbook_view_id }))
}
