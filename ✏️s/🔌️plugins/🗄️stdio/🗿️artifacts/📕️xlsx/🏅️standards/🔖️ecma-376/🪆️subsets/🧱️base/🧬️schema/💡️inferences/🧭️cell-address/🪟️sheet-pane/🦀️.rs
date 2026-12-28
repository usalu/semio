//! 🪟️ Bounded observation of the worksheet view pane declared by SpreadsheetML.

use super::{WorksheetAttributeCursor, WorksheetAxis, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XmlNode, SPREADSHEETML_NAMESPACES};

#[path = "frozen-grid.rs"]
pub mod frozen_grid;
#[cfg(test)]
#[path = "frozen-grid-test.rs"]
mod frozen_grid_test;

/// 🧊️ The three distinct SpreadsheetML pane states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneState { Split, Frozen, FrozenSplit }

/// 🚦️ Reports a yielded traversal, no matching view, an unsplit view, or the pane state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetPaneStatus { Progress, NoView, NoPane, Pane(PaneState) }

/// 📎️ The authored pane attributes, borrowed without parsing split distances as cell counts.
/// Missing split attributes have the schema default zero; a missing active pane defaults to `topLeft`.
/// Present attribute spellings are not validated or coerced by this observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetPaneAttributes<'a> {
    pub x_split: Option<&'a str>,
    pub y_split: Option<&'a str>,
    pub top_left_cell: Option<&'a str>,
    pub active_pane: Option<&'a str>,
}

/// 📍️ Admitted fixed bands and zero-based initial scrolling coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenViewport { pub grid: frozen_grid::FrozenGrid, pub row: usize, pub column: usize }

#[derive(Clone, Copy, Debug, Default)]
struct ElementCursor {
    stage: u8,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    compared: usize,
}

impl ElementCursor {
    fn advance(&mut self, scope: &[&XmlNode], expected: &str, dialect: &str, grant: usize) -> Result<(usize, Option<bool>), &'static str> {
        let mut used = 0;
        if self.stage == 0 {
            if grant == 0 { return Ok((0, None)); }
            used += 1;
            if !matches!(scope.last(), Some(XmlNode::Element { .. })) { return Ok((used, Some(false))); }
            self.stage = 1;
        }
        let Some(XmlNode::Element { name, .. }) = scope.last() else { return Err("worksheet pane element changed") };
        if self.stage == 1 {
            let (work, done) = self.name.advance(name, grant - used);
            used += work;
            if !done || used == grant { return Ok((used, None)); }
            self.stage = 2;
        }
        let (prefix, local) = self.name.parts(name).ok_or("worksheet pane name changed")?;
        if self.stage == 2 {
            let (work, done) = self.namespace.advance(scope, prefix, grant - used);
            used += work;
            if !done || used == grant { return Ok((used, None)); }
            self.stage = 3;
        }
        let uri = match self.namespace.namespace(scope) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound worksheet pane prefix") };
        if local != expected { return Ok((used, Some(false))); }
        if uri.len() != dialect.len() { return Ok((used, Some(false))); }
        let end = self.compared + (grant - used).min(uri.len() - self.compared);
        used += end - self.compared;
        if uri.as_bytes()[self.compared..end] != dialect.as_bytes()[self.compared..end] { return Ok((used, Some(false))); }
        self.compared = end;
        Ok((used, (end == uri.len()).then_some(true)))
    }
}

/// 🔎️ Observes one workbook view against an unchanged worksheet and revision.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetPaneCursor {
    source: Option<(usize, [u8; 32], u32)>,
    phase: u8,
    root_name: WorksheetQualifiedNameCursor,
    root_namespace: WorksheetNamespaceCursor,
    dialect: Option<&'static str>,
    views: usize,
    view: usize,
    pane: usize,
    element: ElementCursor,
    view_id: WorksheetAttributeCursor,
    id_offset: usize,
    id_value: u32,
    id_lexical: u8,
    attrs: [WorksheetAttributeCursor; 5],
    attr_index: usize,
    result: Option<WorksheetPaneStatus>,
}

impl WorksheetPaneCursor {
    /// 🧊️ Observes one view within a single grant, returning no frozen grid while discovery is incomplete.
    pub fn bounded_frozen_grid(root: &XmlNode, revision: [u8; 32], workbook_view_id: u32, grant: usize) -> Result<Option<frozen_grid::FrozenGrid>, &'static str> {
        let mut cursor = Self::default();
        if cursor.advance(root, revision, workbook_view_id, grant)?.1 == WorksheetPaneStatus::Progress { return Ok(None); }
        cursor.frozen_grid(root, revision, workbook_view_id)
    }

    /// 📍️ Observes the same bounded view and its authored top-left scrolling cell.
    pub fn bounded_frozen_viewport(root: &XmlNode, revision: [u8; 32], workbook_view_id: u32, grant: usize) -> Result<Option<FrozenViewport>, &'static str> {
        let mut cursor = Self::default();
        if cursor.advance(root, revision, workbook_view_id, grant)?.1 == WorksheetPaneStatus::Progress { return Ok(None); }
        let Some(grid) = cursor.frozen_grid(root, revision, workbook_view_id)? else { return Ok(None) };
        let raw = cursor.attributes(root, revision, workbook_view_id)?.and_then(|attributes| attributes.top_left_cell);
        let (row, column) = match raw {
            None => (0, 0),
            Some(raw) => {
                if raw.len() > 12 { return Err("worksheet pane top-left reference is too long"); }
                let raw = raw.strip_prefix('$').unwrap_or(raw);
                let letters = raw.bytes().take_while(u8::is_ascii_alphabetic).count();
                let digits = raw[letters..].strip_prefix('$').unwrap_or(&raw[letters..]);
                let row = WorksheetAxis::Rows.coordinate(Some(digits), None).map_err(|_| "worksheet pane top-left row is invalid")?;
                let mut reference = [0; 10];
                let length = letters.checked_add(digits.len()).filter(|length| *length <= reference.len()).ok_or("worksheet pane top-left reference is too long")?;
                reference[..letters].copy_from_slice(raw[..letters].as_bytes());
                reference[letters..length].copy_from_slice(digits.as_bytes());
                let reference = std::str::from_utf8(&reference[..length]).map_err(|_| "worksheet pane top-left reference is invalid")?;
                let column = WorksheetAxis::Columns(row).coordinate(Some(reference), None).map_err(|_| "worksheet pane top-left column is invalid")?;
                (row as usize - 1, column as usize)
            }
        };
        Ok(Some(FrozenViewport { grid, row, column }))
    }

    fn child(node: &XmlNode, index: usize) -> Option<&XmlNode> {
        let XmlNode::Element { children, .. } = node else { return None };
        children.get(index)
    }

    fn result(&mut self, used: usize, status: WorksheetPaneStatus) -> (usize, WorksheetPaneStatus) {
        self.result = Some(status);
        (used, status)
    }

    fn next_view(&mut self) {
        self.view += 1;
        self.element = ElementCursor::default();
        self.view_id = WorksheetAttributeCursor::default();
        self.id_offset = 0;
        self.id_value = 0;
        self.id_lexical = 0;
        self.phase = 3;
    }

    /// ⏭️ Examines at most `grant` XML navigation, name, namespace or ID bytes.
    pub fn advance(&mut self, root: &XmlNode, revision: [u8; 32], workbook_view_id: u32, grant: usize) -> Result<(usize, WorksheetPaneStatus), &'static str> {
        let source = (root as *const XmlNode as usize, revision, workbook_view_id);
        if self.source.is_some_and(|original| original != source) { return Err("worksheet pane source changed"); }
        if let Some(result) = self.result { return Ok((0, result)); }
        if grant == 0 { return Ok((0, WorksheetPaneStatus::Progress)); }
        self.source = Some(source);
        let mut used = 0;
        while used < grant {
            let XmlNode::Element { name, .. } = root else { return Err("worksheet pane root is not an element") };
            if self.phase == 0 {
                let (work, done) = self.root_name.advance(name, grant - used);
                used += work;
                if !done || used == grant { break; }
                let (_, local) = self.root_name.parts(name).ok_or("worksheet pane root name changed")?;
                if local != "worksheet" { return Err("worksheet pane root is not a worksheet"); }
                self.phase = 1;
            }
            if self.phase == 1 {
                let (prefix, _) = self.root_name.parts(name).ok_or("worksheet pane root name changed")?;
                let (work, done) = self.root_namespace.advance(&[root], prefix, grant - used);
                used += work;
                if !done || used == grant { break; }
                let namespace = self.root_namespace.namespace(&[root]).ok_or("worksheet pane root namespace missing")?;
                self.dialect = SPREADSHEETML_NAMESPACES.into_iter().find(|candidate| *candidate == namespace);
                if self.dialect.is_none() { return Err("worksheet pane root is outside SpreadsheetML"); }
                self.phase = 2;
            }
            let dialect = self.dialect.ok_or("worksheet pane dialect missing")?;
            let views = Self::child(root, self.views);
            if self.phase == 2 {
                let Some(candidate) = views else { return Ok(self.result(used + 1, WorksheetPaneStatus::NoView)); };
                let (work, found) = self.element.advance(&[root, candidate], "sheetViews", dialect, grant - used)?;
                used += work;
                match found {
                    None => break,
                    Some(false) => { self.views += 1; self.element = ElementCursor::default(); }
                    Some(true) => { self.phase = 3; self.element = ElementCursor::default(); }
                }
                continue;
            }
            let views = views.ok_or("worksheet views changed")?;
            let view = Self::child(views, self.view);
            if self.phase == 3 {
                let Some(candidate) = view else { return Ok(self.result(used + 1, WorksheetPaneStatus::NoView)); };
                let (work, found) = self.element.advance(&[root, views, candidate], "sheetView", dialect, grant - used)?;
                used += work;
                match found {
                    None => break,
                    Some(false) => self.next_view(),
                    Some(true) => self.phase = 4,
                }
                continue;
            }
            let view = view.ok_or("worksheet view changed")?;
            if self.phase == 4 {
                let scope = [root, views, view];
                let (work, done) = self.view_id.advance_for(&scope, "workbookViewId", &[""], grant - used)?;
                used += work;
                if !done || used == grant { break; }
                self.phase = 5;
            }
            if self.phase == 5 {
                let raw = self.view_id.value(view).ok_or("worksheet view ID missing")?;
                while used < grant && self.id_offset < raw.len() {
                    let byte = raw.as_bytes()[self.id_offset];
                    self.id_offset += 1;
                    used += 1;
                    let space = matches!(byte, b' ' | b'\t' | b'\r' | b'\n');
                    if self.id_lexical == 0 && space { continue; }
                    if self.id_lexical == 0 && byte == b'+' { self.id_lexical = 1; continue; }
                    if byte.is_ascii_digit() && self.id_lexical != 3 {
                        self.id_lexical = 2;
                        self.id_value = self.id_value.checked_mul(10).and_then(|n| n.checked_add(u32::from(byte - b'0'))).ok_or("worksheet view ID invalid")?;
                        continue;
                    }
                    if space && matches!(self.id_lexical, 2 | 3) { self.id_lexical = 3; continue; }
                    return Err("worksheet view ID invalid");
                }
                if self.id_offset != raw.len() || used == grant { break; }
                if !matches!(self.id_lexical, 2 | 3) { return Err("worksheet view ID invalid"); }
                used += 1;
                if self.id_value != workbook_view_id { self.next_view(); continue; }
                self.phase = 6;
                self.element = ElementCursor::default();
            }
            if used == grant { break; }
            let pane = Self::child(view, self.pane);
            if self.phase == 6 {
                let Some(candidate) = pane else { return Ok(self.result(used + 1, WorksheetPaneStatus::NoPane)); };
                let (work, found) = self.element.advance(&[root, views, view, candidate], "pane", dialect, grant - used)?;
                used += work;
                match found {
                    None => break,
                    Some(false) => { self.pane += 1; self.element = ElementCursor::default(); }
                    Some(true) => { self.phase = 7; }
                }
                continue;
            }
            let pane = pane.ok_or("worksheet pane changed")?;
            if self.phase == 7 {
                let keys = ["xSplit", "ySplit", "topLeftCell", "activePane", "state"];
                let (work, done) = self.attrs[self.attr_index].advance_for(&[root, views, view, pane], keys[self.attr_index], &[""], grant - used)?;
                used += work;
                if !done || used == grant { break; }
                self.attr_index += 1;
                used += 1;
                if self.attr_index < keys.len() { continue; }
                let state = match self.attrs[4].value(pane) {
                    None | Some("split") => PaneState::Split,
                    Some("frozen") => PaneState::Frozen,
                    Some("frozenSplit") => PaneState::FrozenSplit,
                    Some(_) => return Err("worksheet pane state invalid"),
                };
                return Ok(self.result(used, WorksheetPaneStatus::Pane(state)));
            }
        }
        Ok((used, WorksheetPaneStatus::Progress))
    }

    /// 📎️ Borrows the authored split and location fields after successful pane discovery.
    pub fn attributes<'a>(&self, root: &'a XmlNode, revision: [u8; 32], workbook_view_id: u32) -> Result<Option<WorksheetPaneAttributes<'a>>, &'static str> {
        if self.source != Some((root as *const XmlNode as usize, revision, workbook_view_id)) { return Err("worksheet pane source changed"); }
        match self.result {
            None => Err("worksheet pane observation incomplete"),
            Some(WorksheetPaneStatus::Pane(_)) => {
                let views = Self::child(root, self.views).ok_or("worksheet views changed")?;
                let view = Self::child(views, self.view).ok_or("worksheet view changed")?;
                let pane = Self::child(view, self.pane).ok_or("worksheet pane changed")?;
                Ok(Some(WorksheetPaneAttributes { x_split: self.attrs[0].value(pane), y_split: self.attrs[1].value(pane), top_left_cell: self.attrs[2].value(pane), active_pane: self.attrs[3].value(pane) }))
            }
            Some(_) => Ok(None),
        }
    }

    /// 🧊️ Interprets the observed frozen bands against the same worksheet and view identity.
    pub fn frozen_grid(&self, root: &XmlNode, revision: [u8; 32], workbook_view_id: u32) -> Result<Option<frozen_grid::FrozenGrid>, &'static str> {
        let attributes = self.attributes(root, revision, workbook_view_id)?;
        match (self.result, attributes) {
            (Some(WorksheetPaneStatus::Pane(state)), Some(attributes)) => frozen_grid::frozen_grid(state, attributes),
            (Some(WorksheetPaneStatus::NoView | WorksheetPaneStatus::NoPane), None) => Ok(None),
            _ => Err("worksheet pane observation incomplete"),
        }
    }

    /// 📍️ Identifies the selected existing view and optional pane in the unchanged worksheet.
    pub fn paths(&self, root: &XmlNode, revision: [u8; 32], workbook_view_id: u32) -> Result<Option<([usize; 2], Option<usize>)>, &'static str> {
        if self.source != Some((root as *const XmlNode as usize, revision, workbook_view_id)) { return Err("worksheet pane source changed"); }
        match self.result {
            None => Err("worksheet pane observation incomplete"),
            Some(WorksheetPaneStatus::NoView) => Ok(None),
            Some(WorksheetPaneStatus::NoPane) => Ok(Some(([self.views, self.view], None))),
            Some(WorksheetPaneStatus::Pane(_)) => Ok(Some(([self.views, self.view], Some(self.pane)))),
            Some(WorksheetPaneStatus::Progress) => Err("worksheet pane observation incomplete"),
        }
    }
}
