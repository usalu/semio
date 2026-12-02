//! 📘 One-unit workbook relationship, XML part and sheet reference discovery.
use super::*;
use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;

/// 🚦 Caller-owned path buffer is initialized and admitted before advancing.
#[derive(Debug, PartialEq, Eq)]
pub enum WorkbookDiscoveryStatus<'a> {
    Progress,
    NeedPathBytes(usize),
    Sheet { name: &'a str, relationship_id: &'a str },
    Complete,
}

/// 🧭 Cursor is rebound only to the same immutable snapshot and path buffer on every turn.
#[derive(Default)]
pub struct WorkbookDiscoveryCursor {
    phase: u8,
    relationship: WorkbookRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    root_name: WorksheetQualifiedNameCursor,
    root_namespace: WorksheetNamespaceCursor,
    child_name: WorksheetQualifiedNameCursor,
    child_namespace: WorksheetNamespaceCursor,
    attribute: WorksheetAttributeCursor,
    child: usize,
    sheets: usize,
    sheet: usize,
    name_attribute: Option<WorksheetAttributeCursor>,
}

impl WorkbookDiscoveryCursor {
    /// 🔗 Borrows the normalized workbook path after target resolution.
    pub fn workbook_path<'a>(&self, path: &'a [u8]) -> Option<&'a [u8]> { path.get(self.target.result_range(path.len())?) }
    fn root<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        snapshot.xml_parts.get(self.part.part_index().ok_or("workbook part missing")?).and_then(|part| part.document.root.as_ref()).ok_or("workbook root missing")
    }
    fn sheets<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        let XmlNode::Element { children, .. } = self.root(snapshot)? else { return Err("workbook root is not an element") };
        children.get(self.sheets).ok_or("workbook sheets missing")
    }
    fn reset_child(&mut self) {
        self.child_name = WorksheetQualifiedNameCursor::default();
        self.child_namespace = WorksheetNamespaceCursor::default();
    }
    /// ⏭ Performs at most one unit, emitting borrowed names in workbook document order.
    pub fn advance<'a>(&mut self, snapshot: &'a XlsxSnapshot, path: &mut [u8], fuel: usize) -> Result<(usize, WorkbookDiscoveryStatus<'a>), &'static str> {
        use WorkbookDiscoveryStatus as S;
        if self.phase == 11 { return Ok((0, S::Complete)); }
        if fuel == 0 { return Ok((0, S::Progress)); }
        match self.phase {
            0 => {
                let (_, done) = self.relationship.advance(&snapshot.opc, 1);
                if done { self.phase = 1; }
            }
            1 => {
                let target = self.relationship.target(&snapshot.opc).ok_or("missing workbook relationship")?;
                let required = RelationshipTargetCursor::required_capacity(b"", target);
                if path.len() < required { return Ok((0, S::NeedPathBytes(required)));  }
                let mut grant = 1;
                if self.target.advance(b"", target, path, &mut grant) { self.phase = 2; }
            }
            2 => {
                let range = self.target.result_range(path.len()).ok_or("workbook path missing")?;
                let (_, done) = self.part.advance(snapshot, &path[range], 1);
                if done { self.phase = 3; }
            }
            3 => {
                let XmlNode::Element { name, .. } = self.root(snapshot)? else { return Err("workbook root is not an element") };
                let (_, done) = self.root_name.advance(name, 1);
                if done { self.phase = 4; }
            }
            4 => {
                let root = self.root(snapshot)?;
                let XmlNode::Element { name, .. } = root else { return Err("workbook root is not an element") };
                let (prefix, local) = self.root_name.parts(name).ok_or("workbook name changed")?;
                let (_, done) = self.root_namespace.advance(&[root], prefix, 1);
                if done {
                    let uri = match self.root_namespace.namespace(&[root]) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound workbook namespace") };
                    if local != "workbook" || !SPREADSHEETML_NAMESPACES.contains(&uri) { return Err("invalid workbook root"); }
                    self.phase = 5;
                }
            }
            5 | 7 => {
                let parent = if self.phase == 5 { self.root(snapshot)? } else { self.sheets(snapshot)? };
                let XmlNode::Element { children, .. } = parent else { return Err("workbook sheets is not an element") };
                let index = if self.phase == 5 { self.child } else { self.sheet };
                let Some(node) = children.get(index) else {
                    if self.phase == 5 { return Err("workbook sheets missing"); }
                    self.phase = 11;
                    return Ok((1, S::Complete));
                };
                if let XmlNode::Element { name, .. } = node {
                    let (_, done) = self.child_name.advance(name, 1);
                    if done { self.phase += 1; }
                } else if self.phase == 5 { self.child += 1; } else { self.sheet += 1; }
            }
            6 | 8 => {
                let root = self.root(snapshot)?;
                let parent = if self.phase == 6 { root } else { self.sheets(snapshot)? };
                let XmlNode::Element { children, .. } = parent else { return Err("workbook sheets is not an element") };
                let index = if self.phase == 6 { self.child } else { self.sheet };
                let node = children.get(index).ok_or("workbook child changed")?;
                let XmlNode::Element { name, .. } = node else { return Err("workbook child changed") };
                let (prefix, local) = self.child_name.parts(name).ok_or("workbook child name changed")?;
                let ancestors = [root, parent, node];
                let scope = if self.phase == 6 { &ancestors[1..] } else { &ancestors[..] };
                let (_, done) = self.child_namespace.advance(scope, prefix, 1);
                if done {
                    let uri = match self.child_namespace.namespace(scope) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound workbook child namespace") };
                    let root_uri = self.root_namespace.namespace(&[root]).unwrap_or("");
                    let matches = uri == root_uri && local == if self.phase == 6 { "sheets" } else { "sheet" };
                    if self.phase == 6 {
                        if matches { self.sheets = self.child; self.phase = 7; } else { self.child += 1; self.phase = 5; }
                    } else if matches { self.attribute = WorksheetAttributeCursor::new(false); self.phase = 9; }
                    else { self.sheet += 1; self.phase = 7; }
                    self.reset_child();
                }
            }
            9 | 10 => {
                let root = self.root(snapshot)?;
                let sheets = self.sheets(snapshot)?;
                let XmlNode::Element { children, .. } = sheets else { return Err("workbook sheets is not an element") };
                let sheet = children.get(self.sheet).ok_or("workbook sheet changed")?;
                let (_, done) = self.attribute.advance(&[root, sheets, sheet], 1)?;
                if done {
                    if self.phase == 9 {
                        self.attribute.value(sheet).ok_or("sheet name missing")?;
                        self.name_attribute = Some(self.attribute);
                        self.attribute = WorksheetAttributeCursor::new(true);
                        self.phase = 10;
                    } else {
                        let id = self.attribute.value(sheet).ok_or("sheet relationship ID missing")?;
                        let name = self.name_attribute.take().and_then(|a| a.value(sheet)).ok_or("sheet name missing")?;
                        self.sheet += 1;
                        self.phase = 7;
                        return Ok((1, S::Sheet { name, relationship_id: id }));
                    }
                }
            }
            _ => return Err("invalid workbook discovery cursor"),
        }
        Ok((1, S::Progress))
    }
}
