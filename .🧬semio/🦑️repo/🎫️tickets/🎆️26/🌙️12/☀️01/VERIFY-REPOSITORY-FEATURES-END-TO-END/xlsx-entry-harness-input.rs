#[derive(Clone, Debug)] struct XmlAttr { name: String, value: String }
#[derive(Clone, Debug)] enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String }, CData { text: String }, Comment { text: String }, ProcessingInstruction { target: String, data: String } }
const SPREADSHEETML_NAMESPACES: [&str; 2] = ["s", "t"];
struct Document { root: Option<XmlNode> }
struct XmlPart { document: Document }
struct XlsxSnapshot { opc: bool, xml_parts: Vec<XmlPart> }
#[derive(Clone, Copy, Debug, Default)] struct WorksheetRelationshipCursor;
impl WorksheetRelationshipCursor {
    fn advance_type_suffix(&mut self, _: &bool, _: &[u8], _: &str, _: usize) -> (usize, bool) { (1, true) }
    fn target<'a>(&self, opc: &'a bool) -> Option<&'a [u8]> { if *opc { Some(b"path") } else { None } }
}
#[derive(Clone, Copy, Debug, Default)] struct RelationshipTargetCursor;
impl RelationshipTargetCursor {
    fn required_capacity(_: &[u8], _: &[u8]) -> usize { 4 }
    fn advance(&mut self, _: &[u8], _: &[u8], buffer: &mut [u8], remaining: &mut usize) -> bool { buffer[..4].copy_from_slice(b"path"); *remaining -= 1; true }
    fn result_range(&self, _: usize) -> Option<std::ops::Range<usize>> { Some(0..4) }
}
#[derive(Clone, Copy, Debug, Default)] struct WorksheetPartCursor { selected: bool }
impl WorksheetPartCursor {
    fn advance(&mut self, _: &XlsxSnapshot, path: &[u8], _: usize) -> (usize, bool) { assert_eq!(path, b"path"); self.selected = true; (1, true) }
    fn part_index(&self) -> Option<usize> { self.selected.then_some(0) }
}
#[derive(Clone, Copy, Debug, Default)] struct WorkbookSheetsCursor { index: usize, selected: Option<usize> }
impl WorkbookSheetsCursor {
    fn advance_nth(&mut self, root: &XmlNode, _: &str, _: &[&str], nth: usize, _: usize) -> Result<(usize, bool), &'static str> {
        let XmlNode::Element { children, .. } = root else { unreachable!() };
        self.selected = (nth < children.len()).then_some(nth); Ok((1, true))
    }
    fn child_index(&self) -> Option<usize> { self.selected }
}
/* CORE */
mod table { /* TABLE */ }
#[cfg(test)] mod tests {
    use super::*;
    use table::*;
    fn element(children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: "si".into(), attrs: vec![], children } }
    fn snapshot(present: bool) -> XlsxSnapshot { XlsxSnapshot { opc: present, xml_parts: vec![XmlPart { document: Document { root: Some(element(vec![element(vec![element(vec![XmlNode::Text { text: "hello".into() }])])])) } }] } }
    fn reference(entry: Option<&XmlNode>) -> String {
        let mut hash = RevisionHashStream::default(); hash.advance(b"prefix", 6);
        if let Some(entry) = entry { let mut cursor = RevisionTreeCursor::new(true); let mut frames = [RevisionTreeFrame::default(); 8]; assert_eq!(cursor.advance(&mut hash, entry, &mut frames, 10000).unwrap().1, RevisionTreeStatus::Complete); }
        hash.revision()
    }
    #[test] fn selection_hash_resumes_with_small_resources() {
        for (present, index) in [(true, 0), (true, 2), (false, 0)] {
            let data = snapshot(present);
            let expected = if present && index == 0 { let XmlNode::Element { children, .. } = data.xml_parts[0].document.root.as_ref().unwrap() else { unreachable!() }; reference(children.first()) } else { reference(None) };
            let mut cursor = RevisionSharedStringEntryCursor::default(); let mut hash = RevisionHashStream::default(); hash.advance(b"prefix", 6);
            let mut path = vec![]; let mut frames = vec![]; let mut grant = 1; let mut path_requested = false; let mut frames_requested = false;
            for _ in 0..10000 {
                let (used, status) = cursor.advance(&data, b"owner", index, &mut hash, RevisionSharedStringEntryStorage { path: &mut path, frames: &mut frames }, grant).unwrap(); assert!(used <= grant);
                match status {
                    RevisionSharedStringEntryStatus::Progress => {},
                    RevisionSharedStringEntryStatus::NeedPathBytes(n) => { path_requested = true; path.resize(n, 0); },
                    RevisionSharedStringEntryStatus::NeedFrames(n) => { frames_requested = true; frames.resize(n, RevisionTreeFrame::default()); },
                    RevisionSharedStringEntryStatus::NeedBudget(n) => grant = n,
                    RevisionSharedStringEntryStatus::Complete => break,
                }
            }
            assert_eq!(hash.revision(), expected); assert_eq!(path_requested, present); assert_eq!(frames_requested, present && index == 0);
            assert_eq!(cursor.advance(&data, b"owner", index, &mut hash, RevisionSharedStringEntryStorage { path: &mut path, frames: &mut frames }, grant).unwrap().1, RevisionSharedStringEntryStatus::Complete);
        }
    }
}
