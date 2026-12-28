//! 🔗️ Grant-driven validation of merged-cell overlap with a worksheet rectangle.

use super::{Rectangle, ArrayRangeCursor, WorksheetAttributeCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XmlNode};

/// 🔎️ Scans every merge before exposing a validated overlap result.
#[derive(Default)]
pub(super) struct MergeOverlapCursor {
    root_name: WorksheetQualifiedNameCursor,
    root_namespace: WorksheetNamespaceCursor,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    attribute: WorksheetAttributeCursor,
    range: ArrayRangeCursor,
    container: usize,
    child: usize,
    compared: usize,
    phase: u8,
    hit: bool,
    complete: bool,
}

impl MergeOverlapCursor {
    fn next_container(&mut self) {
        self.container += 1;
        self.child = 0;
        self.reset_name();
        self.phase = 2;
    }

    fn next_child(&mut self) {
        self.child += 1;
        self.reset_name();
        self.attribute = WorksheetAttributeCursor::default();
        self.range = ArrayRangeCursor::default();
        self.phase = 5;
    }

    fn reset_name(&mut self) {
        self.name = WorksheetQualifiedNameCursor::default();
        self.namespace = WorksheetNamespaceCursor::default();
        self.compared = 0;
    }

    /// ⏭️ Advances by at most the grant and reports completion only after all merges validate.
    pub(super) fn advance(&mut self, root: &XmlNode, target: Rectangle, grant: usize) -> Result<(usize, bool), &'static str> {
        let mut hit = false;
        let result = self.advance_ranges(root, grant, |bounds| hit |= super::rectangle_intersects(target, bounds));
        self.hit |= hit;
        result
    }

    fn advance_ranges(&mut self, root: &XmlNode, grant: usize, mut visit: impl FnMut(Rectangle)) -> Result<(usize, bool), &'static str> {
        if self.complete || grant == 0 { return Ok((0, self.complete)); }
        let XmlNode::Element { name: root_name, children, .. } = root else { return Err("invalid worksheet root") };
        let root_ancestors = [root];
        let mut used = 0;
        while used < grant && !self.complete {
            match self.phase {
                0 => {
                    let (work, done) = self.root_name.advance(root_name, grant - used);
                    used += work;
                    if done { self.phase = 1; }
                }
                1 => {
                    let (prefix, local) = self.root_name.parts(root_name).ok_or("invalid worksheet root")?;
                    let (work, done) = self.root_namespace.advance(&root_ancestors, prefix, grant - used);
                    used += work;
                    if done {
                        if self.root_namespace.namespace(&root_ancestors).is_none() && !prefix.is_empty() {
                            return Err("unbound XML namespace prefix in worksheet root");
                        }
                        if local != "worksheet" { return Err("invalid worksheet root"); }
                        self.phase = 2;
                    }
                }
                2 | 5 => {
                    let node = if self.phase == 2 {
                        let Some(node) = children.get(self.container) else { self.complete = true; break };
                        node
                    } else {
                        let Some(XmlNode::Element { children: merges, .. }) = children.get(self.container) else { return Err("merge container changed") };
                        let Some(node) = merges.get(self.child) else { self.next_container(); used += 1; continue };
                        node
                    };
                    let XmlNode::Element { name, .. } = node else {
                        if self.phase == 2 { self.next_container(); } else { self.next_child(); }
                        used += 1;
                        continue;
                    };
                    let (work, done) = self.name.advance(name, grant - used);
                    used += work;
                    if done { self.phase += 1; }
                }
                3 | 4 | 6 | 7 => {
                    let container = children.get(self.container).ok_or("merge container changed")?;
                    let is_child = self.phase >= 6;
                    let node = if is_child {
                        let XmlNode::Element { children: merges, .. } = container else { return Err("merge container changed") };
                        merges.get(self.child).ok_or("merge cell changed")?
                    } else { container };
                    let XmlNode::Element { name, .. } = node else { return Err("merge element changed") };
                    let (prefix, local) = self.name.parts(name).ok_or("merge element name changed")?;
                    let ancestors = [root, container, node];
                    let ancestors = if is_child { &ancestors[..] } else { &ancestors[..2] };
                    let expected = self.root_namespace.namespace(&root_ancestors).unwrap_or("");
                    if self.phase == 3 || self.phase == 6 {
                        let (work, done) = self.namespace.advance(ancestors, prefix, grant - used);
                        used += work;
                        if !done { continue; }
                        let uri = self.namespace.namespace(ancestors).or_else(|| prefix.is_empty().then_some(""))
                            .ok_or("unbound XML namespace prefix in merge element")?;
                        let wanted = if is_child { "mergeCell" } else { "mergeCells" };
                        if local != wanted || uri.len() != expected.len() {
                            if is_child { self.next_child(); } else { self.next_container(); }
                        } else { self.phase += 1; }
                    } else {
                        let uri = self.namespace.namespace(ancestors).unwrap_or("");
                        let end = self.compared + (grant - used).min(uri.len() - self.compared);
                        let equal = uri.as_bytes()[self.compared..end] == expected.as_bytes()[self.compared..end];
                        used += end - self.compared;
                        self.compared = end;
                        if !equal {
                            if is_child { self.next_child(); } else { self.next_container(); }
                        } else if end == uri.len() {
                            if is_child { self.phase = 8; } else { self.phase = 5; self.reset_name(); }
                        }
                    }
                }
                8 | 9 => {
                    let container = children.get(self.container).ok_or("merge container changed")?;
                    let XmlNode::Element { children: merges, .. } = container else { return Err("merge container changed") };
                    let node = merges.get(self.child).ok_or("merge cell changed")?;
                    let XmlNode::Element { .. } = node else { return Err("merge cell changed") };
                    if self.phase == 8 {
                        let (work, done) = self.attribute.advance_for(&[root, container, node], "ref", &[""], grant - used)
?;
                        used += work;
                        if done {
                            if self.attribute.value(node).is_none() { return Err("merged cell has no range"); }
                            self.phase = 9;
                        }
                    } else {
                        let reference = self.attribute.value(node).ok_or("merged cell has no range")?;
                        let (work, done) = self.range.advance(reference, grant - used);
                        used += work;
                        if done {
                            visit(self.range.bounds().ok_or("invalid merged cell range")?);
                            self.next_child();
                        }
                    }
                }
                _ => return Err("invalid merge overlap cursor"),
            }
        }
        Ok((used, self.complete))
    }

    /// ✅️ Reports overlap only once all merge ranges have passed validation.
    pub(super) fn overlaps(&self) -> bool { self.complete && self.hit }
}

/// 🧷 Reads SpreadsheetML merge rectangles in authored order after every range validates.
pub fn worksheet_merge_ranges(root: &XmlNode) -> Result<Vec<Rectangle>, &'static str> {
    let mut scan = MergeOverlapCursor::default();
    let mut ranges = Vec::new();
    if !scan.advance_ranges(root, usize::MAX, |bounds| ranges.push(bounds))?.1 {
        return Err("worksheet merge scan incomplete");
    }
    Ok(ranges)
}

/// 🧭 Returns the anchor of the first merge that covers a non-anchor coordinate.
pub fn covered_merge_anchor(ranges: &[Rectangle], row: u32, column: u32) -> Option<(u32, u32)> {
    ranges.iter().find_map(|&bounds| covered_by(bounds, (row, column)))
}

fn covered_by((top, left, bottom, right): Rectangle, (row, column): (u32, u32)) -> Option<(u32, u32)> {
    let anchor = (top, left);
    let covered = (top..=bottom).contains(&row) && (left..=right).contains(&column);
    (covered && (row, column) != anchor).then_some(anchor)
}

/// 🧮 Validates authored merges in bounded steps while resolving one coordinate's anchor.
pub struct WorksheetMergeAnchorCursor {
    scan: MergeOverlapCursor,
    coordinate: (u32, u32),
    anchor: Option<(u32, u32)>,
    has_merges: bool,
}

impl WorksheetMergeAnchorCursor {
    /// 🎯 Creates a query for a one-based row and zero-based column.
    pub fn new(row: u32, column: u32) -> Self {
        Self { scan: MergeOverlapCursor::default(), coordinate: (row, column), anchor: None, has_merges: false }
    }

    /// ⏭️ Advances the query against its unchanged worksheet root.
    pub fn advance(&mut self, root: &XmlNode, grant: usize) -> Result<(usize, bool), &'static str> {
        self.scan.advance_ranges(root, grant, |bounds| {
            self.has_merges = true;
            if self.anchor.is_none() {
                self.anchor = covered_by(bounds, self.coordinate);
            }
        })
    }

    /// 📍 Returns the completed coverage result and whether the sheet has authored merges.
    pub fn result(&self) -> Option<(Option<(u32, u32)>, bool)> {
        self.scan.complete.then_some((self.anchor, self.has_merges))
    }
}
