//! 🔗️ Grant-driven validation of merged-cell overlap with a worksheet rectangle.

use super::{ArrayRangeCursor, WorksheetAttributeCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XmlNode};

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
    pub(super) fn advance(&mut self, root: &XmlNode, target: (u32, u32, u32, u32), grant: usize) -> Result<(usize, bool), String> {
        if self.complete || grant == 0 { return Ok((0, self.complete)); }
        let XmlNode::Element { name: root_name, children, .. } = root else { return Err("invalid worksheet root".into()) };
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
                            return Err(format!("unbound XML namespace prefix in element {root_name}"));
                        }
                        if local != "worksheet" { return Err("invalid worksheet root".into()); }
                        self.phase = 2;
                    }
                }
                2 | 5 => {
                    let node = if self.phase == 2 {
                        let Some(node) = children.get(self.container) else { self.complete = true; break };
                        node
                    } else {
                        let Some(XmlNode::Element { children: merges, .. }) = children.get(self.container) else { return Err("merge container changed".into()) };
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
                        let XmlNode::Element { children: merges, .. } = container else { return Err("merge container changed".into()) };
                        merges.get(self.child).ok_or("merge cell changed")?
                    } else { container };
                    let XmlNode::Element { name, .. } = node else { return Err("merge element changed".into()) };
                    let (prefix, local) = self.name.parts(name).ok_or("merge element name changed")?;
                    let ancestors = [root, container, node];
                    let ancestors = if is_child { &ancestors[..] } else { &ancestors[..2] };
                    let expected = self.root_namespace.namespace(&root_ancestors).unwrap_or("");
                    if self.phase == 3 || self.phase == 6 {
                        let (work, done) = self.namespace.advance(ancestors, prefix, grant - used);
                        used += work;
                        if !done { continue; }
                        let uri = self.namespace.namespace(ancestors).or_else(|| prefix.is_empty().then_some(""))
                            .ok_or_else(|| format!("unbound XML namespace prefix in element {name}"))?;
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
                    let XmlNode::Element { children: merges, .. } = container else { return Err("merge container changed".into()) };
                    let node = merges.get(self.child).ok_or("merge cell changed")?;
                    let XmlNode::Element { attrs, .. } = node else { return Err("merge cell changed".into()) };
                    if self.phase == 8 {
                        let (work, done) = self.attribute.advance_for(&[root, container, node], "ref", &[""], grant - used)
                            .map_err(|error| if error == "unbound XML namespace prefix in sheet attribute" {
                                let name = attrs.get(self.attribute.index).map_or("", |attr| attr.name.as_str());
                                format!("unbound XML namespace prefix in attribute {name}")
                            } else { error.into() })?;
                        used += work;
                        if done {
                            if self.attribute.value(node).is_none() { return Err("merged cell has no range".into()); }
                            self.phase = 9;
                        }
                    } else {
                        let reference = self.attribute.value(node).ok_or("merged cell has no range")?;
                        let (work, done) = self.range.advance(reference, grant - used);
                        used += work;
                        if done {
                            let (r1, c1, r2, c2) = self.range.bounds().ok_or("invalid merged cell range")?;
                            self.hit |= super::rectangle_intersects(target, (r1, c1, r2, c2));
                            self.next_child();
                        }
                    }
                }
                _ => return Err("invalid merge overlap cursor".into()),
            }
        }
        Ok((used, self.complete))
    }

    /// ✅️ Reports overlap only once all merge ranges have passed validation.
    pub(super) fn overlaps(&self) -> bool { self.complete && self.hit }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
        XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
    }

    fn scan(root: &XmlNode, target: (u32, u32, u32, u32)) -> Result<bool, String> {
        let mut cursor = MergeOverlapCursor::default();
        assert_eq!(cursor.advance(root, target, 0), Ok((0, false)));
        for _ in 0..10000 {
            let (work, done) = cursor.advance(root, target, 1)?;
            assert!(work <= 1);
            if done { return Ok(cursor.overlaps()); }
        }
        panic!("merge scan did not finish")
    }

    #[test]
    fn resumable_scan_preserves_namespaces_and_validates_after_overlap() {
        let merge = |reference| element("p:mergeCell", &[("ref", reference)], vec![]);
        let root = element("p:worksheet", &[("xmlns:p", "urn:sheet")], vec![
            element("p:mergeCells", &[], vec![merge("B2:C3")]),
            element("p:mergeCells", &[("xmlns:p", "urn:other")], vec![merge("bad")]),
            element("p:mergeCells", &[], vec![merge("G7:H8")]),
        ]);
        for (target, expected) in [((1, 0, 2, 1), true), ((3, 2, 4, 3), true), ((4, 3, 6, 5), false), ((8, 7, 8, 7), true)] {
            assert_eq!(scan(&root, target), Ok(expected));
        }
        let malformed = element("p:worksheet", &[("xmlns:p", "urn:sheet")], vec![element("p:mergeCells", &[], vec![merge("B2:C3"), merge("bad")])]);
        assert_eq!(scan(&malformed, (2, 1, 2, 1)).unwrap_err(), "invalid merged cell range");
        let unbound = element("worksheet", &[], vec![element("missing:other", &[], vec![])]);
        assert_eq!(scan(&unbound, (1, 0, 1, 0)).unwrap_err(), "unbound XML namespace prefix in element missing:other");
    }
}
