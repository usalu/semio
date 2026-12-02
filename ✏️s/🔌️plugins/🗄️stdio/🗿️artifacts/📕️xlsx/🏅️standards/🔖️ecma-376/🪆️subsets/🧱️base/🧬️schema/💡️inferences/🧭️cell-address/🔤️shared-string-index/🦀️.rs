//! 🔤️ Bounded selection of a worksheet cell's shared-string index.

use super::{MaterializedRevisionView, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XmlRevisionView, SPREADSHEETML_NAMESPACES};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🔢️ Incremental last-value selection over an unchanged cell and its worksheet ancestors.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SharedStringIndexCursor {
    child: usize,
    text_child: usize,
    offset: usize,
    phase: u8,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    namespace_offset: usize,
    namespace_matches: [bool; 2],
    number: usize,
    number_phase: u8,
    selected: Option<usize>,
    complete: bool,
}

impl SharedStringIndexCursor {
    /// ⏭️ Consumes at most `maximum_work` name bytes, namespace work, child visits, or text characters.
    pub(super) fn advance(&mut self, ancestors: &[&XmlNode], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        let Some(&cell) = ancestors.last() else { return Err("shared string ancestors are empty") };
        self.advance_in(&MaterializedRevisionView::new(cell), cell, ancestors.len(), |index| ancestors.get(index).copied(), maximum_work)
    }

    /// 🌿️ Traverses borrowed child coordinates with caller-owned ancestor headers including the cell.
    pub(super) fn advance_in<'a, V: XmlRevisionView>(&mut self, view: &'a V, cell: V::Node, ancestor_count: usize, ancestor: impl Fn(usize) -> Option<&'a XmlNode>, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if ancestor_count == 0 { return Err("shared string ancestors are empty"); }
        let (_, Some(children)) = view.header(cell) else { return Err("shared string cell is not an element") };
        let mut used = 0;
        while used < maximum_work && !self.complete {
            if self.child == children { self.complete = true; break; }
            let child = view.child(cell, self.child).ok_or("shared string children changed")?;
            let (header, values) = view.header(child);
            let XmlNode::Element { name, .. } = header else { self.child += 1; used += 1; continue };
            let values = values.ok_or("shared string child count is missing")?;
            if self.phase == 0 {
                let (work, done) = self.name.advance(name, maximum_work - used);
                used += work;
                if !done { break; }
                self.phase = 1;
            }
            let (prefix, local) = self.name.parts(name).ok_or("shared string child name changed")?;
            let scope_count = ancestor_count.checked_add(1).ok_or("shared string ancestor depth overflow")?;
            let scope = |index| if index == ancestor_count { Some(header) } else { ancestor(index) };
            if self.phase == 1 {
                let (work, done) = self.namespace.advance_in(scope_count, &scope, prefix, maximum_work - used);
                used += work;
                if !done { break; }
                let uri = match self.namespace.namespace_in(&scope) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound XML namespace prefix in shared string child") };
                self.namespace_matches = [uri.len() == SPREADSHEETML_NAMESPACES[0].len(), uri.len() == SPREADSHEETML_NAMESPACES[1].len()];
                self.phase = 2;
            }
            if self.phase == 2 {
                let uri = self.namespace.namespace_in(&scope).unwrap_or("");
                while used < maximum_work && self.namespace_offset < uri.len() && self.namespace_matches.iter().any(|matched| *matched) {
                    for (matched, expected) in self.namespace_matches.iter_mut().zip(SPREADSHEETML_NAMESPACES) {
                        if *matched && uri.as_bytes()[self.namespace_offset] != expected.as_bytes()[self.namespace_offset] { *matched = false; }
                    }
                    self.namespace_offset += 1;
                    used += 1;
                }
                if self.namespace_offset < uri.len() && self.namespace_matches.iter().any(|matched| *matched) { break; }
                if local != "v" || !self.namespace_matches.iter().any(|matched| *matched) { self.next_child(); continue; }
                self.phase = 3;
            }
            while used < maximum_work && self.text_child < values {
                let value = view.child(child, self.text_child).ok_or("shared string value children changed")?;
                let (header, _) = view.header(value);
                let XmlNode::Text { text } = header else { self.text_child += 1; used += 1; continue };
                let rest = text.get(self.offset..).ok_or("shared string text changed")?;
                let Some(character) = rest.chars().next() else { self.text_child += 1; self.offset = 0; used += 1; continue };
                self.offset += character.len_utf8();
                used += 1;
                self.consume(character);
            }
            if self.text_child == values {
                self.selected = if self.number_phase == 2 || self.number_phase == 3 { Some(self.number) } else { None };
                self.next_child();
            }
        }
        Ok((used, self.complete))
    }

    /// 📍️ Returns the last parsed index once all direct children have been scanned.
    pub(super) fn index(&self) -> Option<usize> { if self.complete { self.selected } else { None } }

    /// 🏷️ Borrows the current child name for a namespace error diagnostic.
    pub(super) fn child_name<'a>(&self, cell: &'a XmlNode) -> Option<&'a str> {
        let XmlNode::Element { children, .. } = cell else { return None };
        let XmlNode::Element { name, .. } = children.get(self.child)? else { return None };
        Some(name)
    }

    /// 🏷️ Borrows the current child name from an unchanged view for diagnostics.
    pub(super) fn child_name_in<'a, V: XmlRevisionView>(&self, view: &'a V, cell: V::Node) -> Option<&'a str> {
        let child = view.child(cell, self.child)?;
        let (XmlNode::Element { name, .. }, _) = view.header(child) else { return None };
        Some(name)
    }

    fn next_child(&mut self) {
        self.child += 1;
        self.text_child = 0;
        self.offset = 0;
        self.phase = 0;
        self.name = WorksheetQualifiedNameCursor::default();
        self.namespace = WorksheetNamespaceCursor::default();
        self.namespace_offset = 0;
        self.number = 0;
        self.number_phase = 0;
    }

    fn consume(&mut self, character: char) {
        self.number_phase = match (self.number_phase, character) {
            (0, c) if c.is_whitespace() => 0,
            (0, '+') => 1,
            (0..=2, '0'..='9') => {
                match self.number.checked_mul(10).and_then(|n| n.checked_add(character as usize - '0' as usize)) {
                    Some(number) => { self.number = number; 2 },
                    None => 4,
                }
            }
            (2 | 3, c) if c.is_whitespace() => 3,
            _ => 4,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs, children } }
    fn text(value: &str) -> XmlNode { XmlNode::Text { text: value.into() } }
    fn run(values: Vec<XmlNode>, grant: usize) -> Result<Option<usize>, &'static str> {
        let root = element("worksheet", vec![XmlAttr { name: "xmlns".into(), value: SPREADSHEETML_NAMESPACES[0].into() }], vec![]);
        let data = element("sheetData", vec![], vec![]);
        let row = element("row", vec![], vec![]);
        let cell = element("c", vec![], values);
        let mut cursor = SharedStringIndexCursor::default();
        for _ in 0..10000 {
            let (used, done) = cursor.advance(&[&root, &data, &row, &cell], grant)?;
            assert!(used <= grant);
            if done { return Ok(cursor.index()); }
        }
        panic!("cursor did not finish")
    }

    #[test]
    fn selects_last_value_with_streamed_trim_and_parse_semantics() {
        for value in ["\u{2003}+42\u{a0}", "", "+", "1 2", "-1", "184467440737095516160"] {
            let expected = value.trim().parse::<usize>().ok();
            let parts = value.char_indices().map(|(i, c)| text(&value[i..i + c.len_utf8()])).collect();
            assert_eq!(run(vec![element("v", vec![], vec![text("7")]), element("v", vec![], parts)], 1).unwrap(), expected);
        }
        assert_eq!(run(vec![element("v", vec![], vec![text("1"), element("ignored", vec![], vec![text("9")]), text("2")])], 2).unwrap(), Some(12));
    }

    #[test]
    fn accepts_sheet_data_as_the_cell_and_reports_the_offending_name() {
        let root = element("worksheet", vec![XmlAttr { name: "xmlns".into(), value: SPREADSHEETML_NAMESPACES[0].into() }], vec![]);
        let data = element("sheetData", vec![], vec![element("v", vec![], vec![text("+3")]), element("missing:x", vec![], vec![])]);
        let mut cursor = SharedStringIndexCursor::default();
        loop {
            match cursor.advance(&[&root, &data], 1) {
                Ok((_, true)) => panic!("expected unbound prefix"),
                Ok(_) => {},
                Err(_) => break,
            }
        }
        assert_eq!(cursor.child_name(&data), Some("missing:x"));
    }

    #[test]
    fn resolves_shadowing_and_rejects_unbound_prefixes() {
        let foreign = vec![XmlAttr { name: "xmlns".into(), value: "urn:other".into() }];
        assert_eq!(run(vec![element("v", vec![], vec![text("1")]), element("v", foreign, vec![text("2")])], 1).unwrap(), Some(1));
        assert!(run(vec![element("missing:x", vec![], vec![])], 1).is_err());
    }

    struct BorrowedView { headers: Vec<XmlNode>, children: Vec<Vec<usize>> }

    impl XmlRevisionView for BorrowedView {
        type Node = usize;
        fn root(&self) -> usize { 0 }
        fn header(&self, node: usize) -> (&XmlNode, Option<usize>) {
            let header = &self.headers[node];
            (header, if matches!(header, XmlNode::Element { .. }) { Some(self.children[node].len()) } else { None })
        }
        fn child(&self, node: usize, index: usize) -> Option<usize> { self.children[node].get(index).copied() }
    }

    #[test]
    fn borrowed_headers_match_materialized_with_deep_scope_and_small_grants() {
        let root = element("worksheet", vec![XmlAttr { name: "xmlns".into(), value: SPREADSHEETML_NAMESPACES[1].into() }], vec![]);
        let cell = element("c", vec![], vec![element("v", vec![], vec![text("7")]), element("v", vec![], vec![text("\u{2003}+"), text("4"), text("2\u{a0}")])]);
        let view = BorrowedView {
            headers: vec![element("c", vec![], vec![]), element("v", vec![], vec![]), text("7"), element("v", vec![], vec![]), text("\u{2003}+"), text("4"), text("2\u{a0}")],
            children: vec![vec![1, 3], vec![2], vec![], vec![4, 5, 6], vec![], vec![], vec![]],
        };
        for grant in [1, 2, 7] {
            let materialized_scope = [&root, &root, &root, &root, &root, &cell];
            let borrowed_scope = [&root, &root, &root, &root, &root, &view.headers[0]];
            let mut materialized = SharedStringIndexCursor::default();
            let mut borrowed = SharedStringIndexCursor::default();
            for _ in 0..10000 {
                let expected = materialized.advance(&materialized_scope, grant).unwrap();
                let actual = borrowed.advance_in(&view, 0, borrowed_scope.len(), |index| borrowed_scope.get(index).copied(), grant).unwrap();
                assert_eq!(actual, expected);
                assert!(actual.0 <= grant);
                if actual.1 { break; }
            }
            assert_eq!(materialized.index(), Some(42));
            assert_eq!(borrowed.index(), materialized.index());
        }
    }


    #[test]
    fn borrowed_view_clears_invalid_last_value_and_reports_unbound_child() {
        let root = element("worksheet", vec![XmlAttr { name: "xmlns".into(), value: SPREADSHEETML_NAMESPACES[0].into() }], vec![]);
        let mut view = BorrowedView {
            headers: vec![element("c", vec![], vec![]), element("v", vec![], vec![]), text("1"), element("v", vec![], vec![]), text("invalid")],
            children: vec![vec![1, 3], vec![2], vec![], vec![4], vec![]],
        };
        let mut cursor = SharedStringIndexCursor::default();
        loop {
            let (used, done) = cursor.advance_in(&view, 0, 2, |index| [Some(&root), Some(&view.headers[0])].get(index).copied().flatten(), 1).unwrap();
            assert!(used <= 1);
            if done { break; }
        }
        assert_eq!(cursor.index(), None);
        view.headers[3] = element("missing:v", vec![], vec![]);
        let mut cursor = SharedStringIndexCursor::default();
        loop {
            match cursor.advance_in(&view, 0, 2, |index| [Some(&root), Some(&view.headers[0])].get(index).copied().flatten(), 1) {
                Ok((_, true)) => panic!("expected unbound prefix"),
                Ok(_) => {},
                Err(error) => { assert_eq!(error, "unbound XML namespace prefix in shared string child"); break; },
            }
        }
        assert_eq!(cursor.child_name_in(&view, 0), Some("missing:v"));
    }

}
