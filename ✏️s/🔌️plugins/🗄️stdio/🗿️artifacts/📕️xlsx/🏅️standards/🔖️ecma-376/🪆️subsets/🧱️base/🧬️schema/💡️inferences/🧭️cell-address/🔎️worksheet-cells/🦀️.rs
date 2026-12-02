//! 🔎️ Retained document-order enumeration of physical worksheet cells.

use super::{WorksheetAttributeCursor, WorksheetAxis, WorksheetCoordinateCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XmlNode, SPREADSHEETML_NAMESPACES};

/// 📍️ The raw child path and logical position of a physical worksheet cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetCellPosition { pub path: [usize; 3], pub row: u32, pub col: u32, pub explicit: bool }

/// 🚦️ Outcome of one worksheet enumeration turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetCellStatus { Progress, Row { index: usize, row: u32, explicit: bool }, Cell(WorksheetCellPosition), Complete }

/// 🌳️ Retains positions and parsing cursors without retaining references to the XML tree.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetCellCursor {
    phase: u8,
    stage: u8,
    compared: usize,
    data: usize,
    has_data: bool,
    row_index: usize,
    cell_index: usize,
    row: Option<u32>,
    previous_row: Option<u32>,
    previous_col: Option<u32>,
    root_name: WorksheetQualifiedNameCursor,
    root_namespace: WorksheetNamespaceCursor,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    attribute: WorksheetAttributeCursor,
    coordinate: WorksheetCoordinateCursor,
}

impl WorksheetCellCursor {
    fn next(&mut self) {
        match self.phase { 2 => self.data += 1, 3 => self.row_index += 1, 4 => self.cell_index += 1, _ => {} }
        self.stage = 0;
        self.compared = 0;
        self.name = WorksheetQualifiedNameCursor::default();
        self.namespace = WorksheetNamespaceCursor::default();
        self.attribute = WorksheetAttributeCursor::default();
        self.coordinate = WorksheetCoordinateCursor::default();
    }

    /// 🧭️ Borrows the worksheet root namespace after root resolution, including the empty namespace.
    pub fn namespace<'a>(&self, root: &'a XmlNode) -> Option<&'a str> {
        if self.phase < 2 { return None; }
        Some(self.root_namespace.namespace(&[root]).unwrap_or(""))
    }

    /// 📍️ Returns the canonical sheetData already discovered by the completed scan.
    pub fn sheet_data_index(&self, root: &XmlNode) -> Result<usize, String> {
        if self.phase != 5 { return Err("worksheet cell scan is incomplete".into()); }
        let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element".into()) };
        let (_, local) = self.root_name.parts(name).ok_or("invalid worksheet name")?;
        let namespace = self.root_namespace.namespace(&[root]).unwrap_or("");
        if local != "worksheet" || !SPREADSHEETML_NAMESPACES.contains(&namespace) {
            return Err("worksheet root is not a SpreadsheetML worksheet element".into());
        }
        self.has_data.then_some(self.data).ok_or_else(|| "worksheet has no SpreadsheetML sheetData element".into())
    }

    /// ⏭️ Advances over an unchanged tree, charging name and declaration scans and each raw child.
    /// Explicit coordinate attributes are parsed by byte under the same grant.
    pub fn advance(&mut self, root: &XmlNode, grant: usize) -> Result<(usize, WorksheetCellStatus), String> {
        let mut used = 0;
        while used < grant {
            let XmlNode::Element { name: root_name, children: root_children, .. } = root else { return Err("worksheet root is not an element".into()) };
            if self.phase == 0 {
                let (work, done) = self.root_name.advance(root_name, grant - used);
                used += work;
                if !done { break; }
                self.phase = 1;
            }
            if self.phase == 1 {
                let (prefix, _) = self.root_name.parts(root_name).ok_or("worksheet root name changed")?;
                let (work, done) = self.root_namespace.advance(&[root], prefix, grant - used);
                used += work;
                if !done { break; }
                if self.root_namespace.namespace(&[root]).is_none() && !prefix.is_empty() { return Err(format!("unbound XML namespace prefix in element {root_name}")); }
                self.phase = 2;
            }
            if self.phase == 5 { return Ok((used, WorksheetCellStatus::Complete)); }
            if used == grant { break; }
            let data = root_children.get(self.data);
            let row = match data { Some(XmlNode::Element { children, .. }) => children.get(self.row_index), _ => None };
            let cell = match row { Some(XmlNode::Element { children, .. }) => children.get(self.cell_index), _ => None };
            let node = match self.phase { 2 => data, 3 => row, 4 => cell, _ => return Err("worksheet cursor state is invalid".into()) };
            let Some(node) = node else {
                used += 1;
                match self.phase { 2 | 3 => self.phase = 5, 4 => { self.phase = 3; self.next(); }, _ => unreachable!() }
                continue;
            };
            if self.stage == 0 {
                used += 1;
                if !matches!(node, XmlNode::Element { .. }) { self.next(); continue; }
                self.stage = 1;
                if used == grant { break; }
            }
            let XmlNode::Element { name, attrs, .. } = node else { return Err("worksheet child changed".into()) };
            let data = data.ok_or("worksheet data changed")?;
            let ancestors: &[&XmlNode] = match self.phase {
                2 => &[root, node],
                3 => &[root, data, node],
                4 => &[root, data, row.ok_or("worksheet row changed")?, node],
                _ => unreachable!(),
            };
            if self.stage == 1 {
                let (work, done) = self.name.advance(name, grant - used);
                used += work;
                if !done { break; }
                self.stage = 2;
            }
            if self.stage == 2 {
                let (prefix, local) = self.name.parts(name).ok_or("worksheet child name changed")?;
                let (work, done) = self.namespace.advance(ancestors, prefix, grant - used);
                used += work;
                if !done { break; }
                let uri = match self.namespace.namespace(ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err(format!("unbound XML namespace prefix in element {name}")) };
                let expected = match self.phase { 2 => "sheetData", 3 => "row", 4 => "c", _ => unreachable!() };
                if local != expected || uri.len() != self.namespace(root).ok_or("worksheet namespace missing")?.len() { self.next(); continue; }
                self.stage = 5;
            }
            if self.stage == 5 {
                let uri = self.namespace.namespace(ancestors).unwrap_or("");
                let expected = self.namespace(root).ok_or("worksheet namespace missing")?;
                let start = self.compared;
                let end = start + (grant - used).min(uri.len() - start);
                used += end - start;
                if uri.as_bytes()[start..end] != expected.as_bytes()[start..end] { self.next(); continue; }
                self.compared = end;
                if end != uri.len() { break; }
                self.compared = 0;
                if self.phase == 2 {
                    self.has_data = true; self.phase = 3; self.row_index = 0; self.stage = 0;
                    self.name = WorksheetQualifiedNameCursor::default(); self.namespace = WorksheetNamespaceCursor::default();
                    continue;
                }
                self.stage = 3;
            }
            if self.stage == 3 {
                let (work, done) = self.attribute.advance_for(ancestors, "r", &[""], grant - used).map_err(|error| {
                    if error == "unbound XML namespace prefix in sheet attribute" {
                        let name = attrs.get(self.attribute.index).map_or("", |attr| attr.name.as_str());
                        format!("unbound XML namespace prefix in attribute {name}")
                    } else { error.into() }
                })?;
                used += work;
                if !done { break; }
                self.stage = 4;
            }
            if self.stage == 4 {
                if used == grant { break; }
                let (axis, previous) = if self.phase == 3 {
                    (WorksheetAxis::Rows, self.previous_row)
                } else {
                    (WorksheetAxis::Columns(self.row.ok_or("worksheet row position missing")?), self.previous_col)
                };
                let reference = self.attribute.value(node);
                if let Some(reference) = reference {
                    let (work, done) = self.coordinate.advance(axis, reference, grant - used);
                    used += work;
                    if !done || used == grant { break; }
                }
                used += 1;
                let position = match reference {
                    Some(reference) => self.coordinate.position(axis, reference)?,
                    None => axis.coordinate(None, previous)?,
                };
                let explicit = reference.is_some();
                if self.phase == 3 {
                    self.row = Some(position); self.previous_row = Some(position); self.previous_col = None; self.cell_index = 0;
                    self.phase = 4; self.stage = 0;
                    self.name = WorksheetQualifiedNameCursor::default(); self.namespace = WorksheetNamespaceCursor::default(); self.attribute = WorksheetAttributeCursor::default(); self.coordinate = WorksheetCoordinateCursor::default();
                    return Ok((used, WorksheetCellStatus::Row { index: self.row_index, row: position, explicit }));
                } else {
                    let row = self.row.ok_or("worksheet row position missing")?;
                    let col = position;
                    self.previous_col = Some(col);
                    let position = WorksheetCellPosition { path: [self.data, self.row_index, self.cell_index], row, col, explicit };
                    self.next();
                    return Ok((used, WorksheetCellStatus::Cell(position)));
                }
            }
        }
        Ok((used, if self.phase == 5 { WorksheetCellStatus::Complete } else { WorksheetCellStatus::Progress }))
    }
}
