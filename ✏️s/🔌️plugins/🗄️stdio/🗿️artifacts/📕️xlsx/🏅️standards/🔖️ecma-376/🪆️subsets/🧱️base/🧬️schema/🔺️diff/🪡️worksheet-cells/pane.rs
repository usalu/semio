//! 🪟️ Revision-bound worksheet pane edits and exact inverse XML patches.

use super::*;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff, diff_at_path}, snapshot::XmlAttr};
use xlsx_inferences::{cell_address::worksheet_pane::{PaneState, WorksheetPaneCursor, WorksheetPaneStatus}, inventory::qualified_like};
use xlsx_model::vocabulary::{attribute_value, element_matches, expanded_element_name, namespace_scope, SML_NS, SML_NS_STRICT, revision::{MaterializedRevisionView, RevisionHashStream, XmlRevisionView}};

const MAX_NODES: usize = 16_384;
const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;
const NO_VIEW: &str = "missing";

/// 🧊️ The supported worksheet-view gestures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneEdit { FreezeTopRow, Unfreeze }

/// 🔧 The exact scoped operations used to undo a worksheet pane edit.
#[derive(Clone, Debug, PartialEq)]
pub enum PaneRestore {
    Set { index: usize, node: XmlNode },
    Remove,
    RemoveView { container: bool },
}

/// ↔️ The forward diff and a source-bound exact inverse for the selected view.
pub struct PanePatch {
    pub document: XmlDiff,
    pub after_revision: String,
    pub restore: PaneRestore,
    inverse: XmlDiff,
    before_revision: String,
    container_revision: Option<String>,
    part_path: String,
    workbook_view_id: u32,
}

impl PanePatch {
    /// ♻️ Returns the exact reverse diff only against the view produced by this patch.
    pub fn undo(&self, snapshot: &XlsxSnapshot, part_path: &str) -> Result<XmlDiff, String> {
        if part_path != self.part_path { return Err("worksheet pane undo source changed".into()); }
        let (root, namespace) = root(snapshot, part_path)?;
        let (path, _, _, _) = selected(root, namespace, self.workbook_view_id)?.ok_or("worksheet pane undo view missing")?;
        let view = MaterializedRevisionView::new(root);
        if let Some(expected) = &self.container_revision {
            if revision(&view, &path[..1])? != *expected { return Err("worksheet pane undo container is stale".into()); }
        }
        if revision(&view, &path)? != self.after_revision { return Err("worksheet pane undo is stale".into()); }
        let overlay = XmlPatchView::new(root, self.inverse.root.as_ref().ok_or("worksheet pane inverse missing root")?).map_err(|error| error.to_string())?;
        if self.before_revision != NO_VIEW && revision(&overlay, &path)? != self.before_revision { return Err("worksheet pane undo changes its original view".into()); }
        Ok(self.inverse.clone())
    }
}

fn admit_header(node: &XmlNode, count: &mut usize, bytes: &mut usize) -> Result<(), String> {
    *count += 1;
    match node {
        XmlNode::Element { name, attrs, .. } => {
            *count = count.saturating_add(attrs.len());
            *bytes = bytes.saturating_add(name.len());
            if *count > MAX_NODES { return Err("worksheet view metadata exceeds the cold node limit".into()); }
            for attr in attrs { *bytes = bytes.saturating_add(attr.name.len()).saturating_add(attr.value.len()); }
        }
        XmlNode::Text { text } | XmlNode::CData { text } | XmlNode::Comment { text } => *bytes = bytes.saturating_add(text.len()),
        XmlNode::ProcessingInstruction { target, data } => *bytes = bytes.saturating_add(target.len()).saturating_add(data.len()),
    }
    if *count > MAX_NODES { return Err("worksheet view metadata exceeds the cold node limit".into()); }
    if *bytes > MAX_TEXT_BYTES { return Err("worksheet view metadata exceeds the cold text limit".into()); }
    Ok(())
}

fn bounded(root: &XmlNode) -> Result<(), String> {
    let (mut count, mut bytes) = (0, 0);
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        admit_header(node, &mut count, &mut bytes)?;
        if let XmlNode::Element { children, .. } = node {
            if count.saturating_add(stack.len()).saturating_add(children.len()) > MAX_NODES {
                return Err("worksheet view metadata exceeds the cold node limit".into());
            }
            stack.extend(children);
        }
    }
    Ok(())
}

fn root<'a>(snapshot: &'a XlsxSnapshot, part_path: &str) -> Result<(&'a XmlNode, &'static str), String> {
    if part_path.len() > 512 { return Err("worksheet pane path is too long".into()); }
    let mut parts = snapshot.xml_parts.iter().filter(|part| part.path == part_path);
    let part = parts.next().ok_or("worksheet pane part missing")?;
    if parts.next().is_some() { return Err("worksheet pane part is ambiguous".into()); }
    let root = part.document.root.as_ref().ok_or("worksheet pane part root missing")?;
    let XmlNode::Element { name, children, .. } = root else { return Err("worksheet root is not an element".into()); };
    let (mut count, mut bytes) = (0, 0);
    for node in std::iter::once(root).chain(children) { admit_header(node, &mut count, &mut bytes)?; }
    let scope = namespace_scope(&[], root);
    let (namespace, local) = expanded_element_name(name, &scope)?;
    if local != "worksheet" { return Err("worksheet pane target is not a worksheet".into()); }
    let namespace = match namespace.as_str() {
        SML_NS => SML_NS,
        SML_NS_STRICT => SML_NS_STRICT,
        _ => return Err("worksheet pane namespace is unsupported".into()),
    };
    Ok((root, namespace))
}

fn selected(root: &XmlNode, namespace: &str, workbook_view_id: u32) -> Result<Option<([usize; 2], Option<usize>, WorksheetPaneStatus, WorksheetPaneCursor)>, String> {
    let mut cursor = WorksheetPaneCursor::default();
    let (_, status) = cursor.advance(root, [0; 32], workbook_view_id, MAX_TEXT_BYTES + MAX_NODES).map_err(str::to_string)?;
    if status == WorksheetPaneStatus::Progress { return Err("worksheet view discovery exceeds its cold work limit".into()); }
    let Some((path, pane)) = cursor.paths(root, [0; 32], workbook_view_id).map_err(str::to_string)? else { return Ok(None); };
    let XmlNode::Element { children: roots, .. } = root else { return Err("worksheet root is not an element".into()) };
    let views = roots.get(path[0]).ok_or("worksheet views changed")?;
    bounded(views)?;
    let XmlNode::Element { children: view_nodes, .. } = views else { return Err("worksheet views changed".into()) };
    let root_scope = namespace_scope(&[], root);
    for (index, sibling) in roots.iter().enumerate() {
        if index != path[0] && element_matches(sibling, &namespace_scope(&root_scope, sibling), &[namespace], "sheetViews")? {
            return Err("worksheet views are ambiguous".into());
        }
    }
    let views_scope = namespace_scope(&root_scope, views);
    let mut matches = 0;
    for candidate in view_nodes {
        let scope = namespace_scope(&views_scope, candidate);
        if !element_matches(candidate, &scope, &[namespace], "sheetView")? { continue; }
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
        if element_matches(child, &scope, &[namespace], "pane")? { panes += 1; }
    }
    if panes > 1 { return Err("worksheet view pane is ambiguous".into()); }
    Ok(Some((path, pane, status, cursor)))
}

fn revision<V: XmlRevisionView>(view: &V, path: &[usize]) -> Result<String, String> {
    let mut stream = RevisionHashStream::default();
    stream.append_address_in(view, path).map_err(str::to_string)?;
    Ok(stream.revision())
}

/// 🪪️ Computes a view-subtree revision independently of the sheetData revision.
pub fn pane_view_revision(snapshot: &XlsxSnapshot, part_path: &str, workbook_view_id: u32) -> Result<String, String> {
    let (root, namespace) = root(snapshot, part_path)?;
    match selected(root, namespace, workbook_view_id)? {
        Some((path, _, _, _)) => revision(&MaterializedRevisionView::new(root), &path),
        None => Ok(NO_VIEW.into()),
    }
}

fn branch(children: XmlChildrenDiff) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() }) }

/// 🧾️ Plans one exact pane edit and its reverse, refusing a stale view revision.
pub fn worksheet_pane_patch(snapshot: &XlsxSnapshot, part_path: &str, workbook_view_id: u32, expected_revision: &str, edit: PaneEdit) -> Result<Option<PanePatch>, String> {
    let (root, namespace) = root(snapshot, part_path)?;
    let Some((path, pane_index, status, cursor)) = selected(root, namespace, workbook_view_id)? else {
        if expected_revision != NO_VIEW { return Err("worksheet pane view is stale".into()); }
        return match edit {
            PaneEdit::FreezeTopRow => create_frozen_view(root, namespace, part_path, workbook_view_id).map(Some),
            PaneEdit::Unfreeze => Ok(None),
        };
    };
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
            attrs.extend(frozen_top_row_attrs());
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
    let restore = match (pane_index, previous) {
        (Some(index), Some(node)) => PaneRestore::Set { index, node: node.clone() },
        _ => PaneRestore::Remove,
    };
    let document = diff_at_path(&path, branch(forward));
    let inverse = diff_at_path(&path, branch(inverse));
    let overlay = XmlPatchView::new(root, document.root.as_ref().ok_or("worksheet pane patch missing root")?).map_err(|error| error.to_string())?;
    let after_revision = revision(&overlay, &path)?;
    Ok(Some(PanePatch { document, inverse, after_revision, restore, before_revision: expected_revision.into(), container_revision: None, part_path: part_path.into(), workbook_view_id }))
}

fn frozen_top_row_attrs() -> impl Iterator<Item = XmlAttr> {
    [("ySplit", "1"), ("topLeftCell", "A2"), ("activePane", "bottomLeft"), ("state", "frozen")]
        .into_iter().map(|(name, value)| XmlAttr { name: name.into(), value: value.into() })
}

fn create_frozen_view(root: &XmlNode, namespace: &str, part_path: &str, workbook_view_id: u32) -> Result<PanePatch, String> {
    let XmlNode::Element { name, children, .. } = root else { return Err("worksheet root changed".into()); };
    let root_scope = namespace_scope(&[], root);
    let namespace = [namespace];
    let mut existing = None;
    let mut insert_at = 0;
    for (index, child) in children.iter().enumerate() {
        let scope = namespace_scope(&root_scope, child);
        if element_matches(child, &scope, &namespace, "sheetViews")? {
            bounded(child)?;
            if existing.replace((index, child)).is_some() { return Err("worksheet views are ambiguous".into()); }
        } else if element_matches(child, &scope, &namespace, "sheetPr")? || element_matches(child, &scope, &namespace, "dimension")? {
            insert_at = index + 1;
        }
    }
    let view = |qualified: &str| authored_frozen_view(qualified, workbook_view_id);
    let (parent, index, item, path) = match existing {
        Some((position, XmlNode::Element { name, children, .. })) =>
            (vec![position], children.len(), view(name), [position, children.len()]),
        Some(_) => return Err("worksheet views changed".into()),
        None => (Vec::new(), insert_at, XmlNode::Element {
            name: qualified_like(name, "sheetViews"), attrs: Vec::new(), children: vec![view(name)],
        }, [insert_at, 0]),
    };
    let document = diff_at_path(&parent, branch(XmlChildrenDiff {
        added: vec![XmlChildAdded { index, item }], ..Default::default()
    }));
    let inverse = diff_at_path(&parent, branch(XmlChildrenDiff { removed: vec![index], ..Default::default() }));
    let overlay = XmlPatchView::new(root, document.root.as_ref().ok_or("worksheet pane patch missing root")?).map_err(|error| error.to_string())?;
    let after_revision = revision(&overlay, &path)?;
    let container_revision = if parent.is_empty() { Some(revision(&overlay, &path[..1])?) } else { None };
    Ok(PanePatch { document, inverse, after_revision, restore: PaneRestore::RemoveView { container: parent.is_empty() }, before_revision: NO_VIEW.into(), container_revision, part_path: part_path.into(), workbook_view_id })
}

fn authored_frozen_view(qualified: &str, workbook_view_id: u32) -> XmlNode {
    XmlNode::Element {
        name: qualified_like(qualified, "sheetView"),
        attrs: vec![XmlAttr { name: "workbookViewId".into(), value: workbook_view_id.to_string() }],
        children: vec![XmlNode::Element {
            name: qualified_like(qualified, "pane"), attrs: frozen_top_row_attrs().collect(), children: Vec::new(),
        }],
    }
}

/// 🧰 Applies a previously authored inverse only inside the addressed worksheet view.
pub fn worksheet_pane_restore(
    snapshot: &XlsxSnapshot, part_path: &str, workbook_view_id: u32, expected_revision: &str, restore: &PaneRestore,
) -> Result<(XmlDiff, String, Option<PaneRestore>), String> {
    let (root, namespace) = root(snapshot, part_path)?;
    let (path, pane_index, _, _) = selected(root, namespace, workbook_view_id)?.ok_or("worksheet pane restore view is missing")?;
    if revision(&MaterializedRevisionView::new(root), &path)? != expected_revision { return Err("worksheet pane restore is stale".into()); }
    let XmlNode::Element { children: rows, .. } = root else { return Err("worksheet root changed".into()); };
    let views = &rows[path[0]];
    let XmlNode::Element { name: views_name, attrs: views_attrs, children: view_items } = views else { return Err("worksheet views changed".into()); };
    let view = &view_items[path[1]];
    let XmlNode::Element { children: view_children, .. } = view else { return Err("worksheet view changed".into()); };
    let previous = pane_index.map(|index| (index, &view_children[index]));

    if let PaneRestore::RemoveView { container } = restore {
        if view != &authored_frozen_view(views_name, workbook_view_id) { return Err("authored worksheet view has changed".into()); }
        let (parent, index) = if *container {
            if view_items.len() != 1 || !views_attrs.is_empty() { return Err("authored worksheet views contain other data".into()); }
            (&path[..0], path[0])
        } else {
            (&path[..1], path[1])
        };
        let document = diff_at_path(parent, branch(XmlChildrenDiff { removed: vec![index], ..Default::default() }));
        return Ok((document, NO_VIEW.into(), None));
    }

    let reverse = previous.map_or(PaneRestore::Remove, |(index, node)| PaneRestore::Set { index, node: node.clone() });
    let changes = match restore {
        PaneRestore::Set { index, node } => {
            bounded(node)?;
            let XmlNode::Element { children, .. } = node else { return Err("worksheet pane restore is not an element".into()); };
            let scope = namespace_scope(&namespace_scope(&namespace_scope(&[], root), views), view);
            let scope = namespace_scope(&scope, node);
            if !children.is_empty() || !element_matches(node, &scope, &[namespace], "pane")? {
                return Err("worksheet pane restore has unsupported content".into());
            }
            if let Some((current, _)) = previous {
                if current != *index { return Err("worksheet pane restore position changed".into()); }
                XmlChildrenDiff { modified: vec![XmlChildModified {
                    index: *index, diff: XmlNodeDiff::Replace { node: Some(node.clone()) },
                }], ..Default::default() }
            } else {
                let preceding = view_children.get(..*index).ok_or("worksheet pane restore position is invalid")?;
                let views_scope = namespace_scope(&namespace_scope(&[], root), views);
                let view_scope = namespace_scope(&views_scope, view);
                for sibling in preceding {
                    let XmlNode::Element { name, .. } = sibling else { continue; };
                    let scope = namespace_scope(&view_scope, sibling);
                    if expanded_element_name(name, &scope)?.0 == namespace {
                        return Err("worksheet pane must precede worksheet view controls".into());
                    }
                }
                XmlChildrenDiff { added: vec![XmlChildAdded { index: *index, item: node.clone() }], ..Default::default() }
            }
        }
        PaneRestore::Remove => {
            let (index, _) = previous.ok_or("worksheet pane removal target is missing")?;
            XmlChildrenDiff { removed: vec![index], ..Default::default() }
        }
        PaneRestore::RemoveView { .. } => unreachable!(),
    };
    let document = diff_at_path(&path, branch(changes));
    let overlay = XmlPatchView::new(root, document.root.as_ref().ok_or("worksheet pane restore patch is empty")?).map_err(|error| error.to_string())?;
    let after_revision = revision(&overlay, &path)?;
    Ok((document, after_revision, Some(reverse)))
}
