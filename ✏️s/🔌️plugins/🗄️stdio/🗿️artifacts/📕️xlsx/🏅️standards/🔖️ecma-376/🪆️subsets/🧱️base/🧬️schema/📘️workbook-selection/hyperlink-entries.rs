//! 🔗️ Paid enumeration of authored worksheet hyperlink elements.

use semio_s_artifact_stdio_xlsx_base_vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 One held hyperlink or the outcome of the complete group scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperlinkEntryStatus { Progress, Entry, Complete, Ambiguous }

/// 🧭 Enumerates one original worksheet and detects duplicate hyperlink groups.
#[derive(Default)]
pub struct HyperlinkEntriesCursor {
    root: usize,
    root_name: WorksheetQualifiedNameCursor,
    root_namespace: WorksheetNamespaceCursor,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    group: Option<usize>,
    remembered: Option<usize>,
    child: usize,
    item: usize,
    offset: usize,
    phase: u8,
}

impl HyperlinkEntriesCursor {
    fn reset_name(&mut self) {
        self.name = Default::default();
        self.namespace = Default::default();
        self.offset = 0;
    }

    fn children(node: &XmlNode) -> Result<&[XmlNode], &'static str> {
        match node { XmlNode::Element { children, .. } => Ok(children), _ => Err("hyperlink parent changed") }
    }

    fn group<'a>(&self, root: &'a XmlNode) -> Result<&'a XmlNode, &'static str> {
        Self::children(root)?.get(self.group.ok_or("hyperlink group missing")?).ok_or("hyperlink group changed")
    }

    /// 📍 Borrows a held entry with its original worksheet ancestors.
    pub fn entry<'a>(&self, root: &'a XmlNode) -> Result<Option<(&'a XmlNode, &'a XmlNode, &'a XmlNode)>, &'static str> {
        if self.root != std::ptr::from_ref(root) as usize { return Err("worksheet source changed"); }
        if self.phase != 9 { return Ok(None); }
        let group = self.group(root)?;
        let item = Self::children(group)?.get(self.item).ok_or("hyperlink entry changed")?;
        Ok(Some((root, group, item)))
    }

    /// 🧬 Returns whether the authenticated worksheet uses the Strict relationship namespace.
    pub fn is_strict(&self, root: &XmlNode) -> Option<bool> {
        if self.root != std::ptr::from_ref(root) as usize || self.phase < 3 { return None; }
        self.root_namespace.namespace(&[root]).map(|namespace| namespace == SML_NS_STRICT)
    }

    /// 📌 Remembers one held match and refuses a second match.
    pub fn remember(&mut self, root: &XmlNode) -> Result<(), &'static str> {
        if self.entry(root)?.is_none() { return Err("hyperlink entry missing"); }
        if self.remembered.is_some() { return Err("duplicate hyperlink area"); }
        self.remembered = Some(self.item);
        Ok(())
    }

    /// 🌳 Reborrows the remembered match only after the complete group scan.
    pub fn remembered<'a>(&self, root: &'a XmlNode) -> Result<Option<(&'a XmlNode, &'a XmlNode, &'a XmlNode)>, &'static str> {
        if self.root != std::ptr::from_ref(root) as usize || self.phase != 10 { return Err("hyperlink source is not complete"); }
        let Some(index) = self.remembered else { return Ok(None); };
        let group = self.group(root)?;
        let item = Self::children(group)?.get(index).ok_or("hyperlink entry changed")?;
        Ok(Some((root, group, item)))
    }

    /// ✅ Advances past a held entry after the caller has paid for acknowledgement.
    pub fn acknowledge(&mut self, root: &XmlNode) -> Result<(), &'static str> {
        if self.entry(root)?.is_none() { return Err("hyperlink entry missing"); }
        self.item = self.item.checked_add(1).ok_or("hyperlink entry overflow")?;
        self.phase = 6;
        self.reset_name();
        Ok(())
    }

    /// ⏭ Performs only work covered by the caller's grant on the same immutable source.
    pub fn advance(&mut self, root: &XmlNode, maximum_work: usize) -> Result<(usize, HyperlinkEntryStatus), &'static str> {
        use HyperlinkEntryStatus as S;
        if self.root != 0 && self.root != std::ptr::from_ref(root) as usize { return Err("worksheet source changed"); }
        if self.phase == 9 { return Ok((0, S::Entry)); }
        if self.phase == 10 { return Ok((0, S::Complete)); }
        if self.phase == 11 { return Ok((0, S::Ambiguous)); }
        let mut used = 0;
        while used < maximum_work {
            if self.phase == 0 {
                self.root = std::ptr::from_ref(root) as usize;
                self.phase = 1;
                used += 1;
            } else if self.phase == 1 {
                let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element"); };
                let (work, done) = self.root_name.advance(name, maximum_work - used);
                used += work;
                if !done { break; }
                self.phase = 2;
            } else if self.phase == 2 {
                let XmlNode::Element { name, .. } = root else { return Err("worksheet root changed"); };
                let (prefix, local) = self.root_name.parts(name).ok_or("worksheet name changed")?;
                let (work, done) = self.root_namespace.advance(&[root], prefix, maximum_work - used);
                used += work;
                if !done { break; }
                let uri = self.root_namespace.namespace(&[root]).or_else(|| prefix.is_empty().then_some("")).ok_or("worksheet namespace missing")?;
                if local != "worksheet" || ![SML_NS, SML_NS_STRICT].contains(&uri) { return Err("invalid worksheet root"); }
                self.phase = 3;
            } else if self.phase == 3 || self.phase == 6 {
                let parent = if self.phase == 3 { root } else { self.group(root)? };
                let index = if self.phase == 3 { self.child } else { self.item };
                let Some(node) = Self::children(parent)?.get(index) else {
                    used += 1;
                    if self.phase == 3 { self.phase = 10; return Ok((used, S::Complete)); }
                    self.child = self.group.ok_or("hyperlink group missing")?.checked_add(1).ok_or("hyperlink group overflow")?;
                    self.phase = 3;
                    self.reset_name();
                    continue;
                };
                let XmlNode::Element { name, .. } = node else {
                    used += 1;
                    if self.phase == 3 { self.child += 1; } else { self.item += 1; }
                    continue;
                };
                let (work, done) = self.name.advance(name, maximum_work - used);
                used += work;
                if !done { break; }
                self.phase += 1;
            } else if self.phase == 4 || self.phase == 7 {
                let group_phase = self.phase == 4;
                let parent = if group_phase { root } else { self.group(root)? };
                let index = if group_phase { self.child } else { self.item };
                let node = Self::children(parent)?.get(index).ok_or("hyperlink child changed")?;
                let XmlNode::Element { name, .. } = node else { return Err("hyperlink child changed"); };
                let (prefix, local) = self.name.parts(name).ok_or("hyperlink name changed")?;
                let ancestors = [root, parent, node];
                let scope = if group_phase { &ancestors[1..] } else { &ancestors[..] };
                let (work, done) = self.namespace.advance(scope, prefix, maximum_work - used);
                used += work;
                if !done { break; }
                let uri = self.namespace.namespace(scope).or_else(|| prefix.is_empty().then_some("")).ok_or("hyperlink namespace missing")?;
                let expected = self.root_namespace.namespace(&[root]).ok_or("worksheet namespace missing")?;
                if local != if group_phase { "hyperlinks" } else { "hyperlink" } || uri.len() != expected.len() {
                    if group_phase { self.child += 1; self.phase = 3; } else { self.item += 1; self.phase = 6; }
                    self.reset_name();
                } else { self.phase += 1; self.offset = 0; }
            } else {
                let group_phase = self.phase == 5;
                let parent = if group_phase { root } else { self.group(root)? };
                let index = if group_phase { self.child } else { self.item };
                let node = Self::children(parent)?.get(index).ok_or("hyperlink child changed")?;
                let ancestors = [root, parent, node];
                let scope = if group_phase { &ancestors[1..] } else { &ancestors[..] };
                let uri = self.namespace.namespace(scope).ok_or("hyperlink namespace missing")?;
                let expected = self.root_namespace.namespace(&[root]).ok_or("worksheet namespace missing")?;
                if self.offset < uri.len() {
                    used += 1;
                    if uri.as_bytes()[self.offset] != expected.as_bytes()[self.offset] {
                        if group_phase { self.child += 1; self.phase = 3; } else { self.item += 1; self.phase = 6; }
                        self.reset_name();
                    } else { self.offset += 1; }
                } else if group_phase {
                    used += 1;
                    if self.group.is_some() { self.phase = 11; return Ok((used, S::Ambiguous)); }
                    self.group = Some(self.child);
                    self.item = 0;
                    self.phase = 6;
                    self.reset_name();
                } else {
                    used += 1;
                    self.phase = 9;
                    return Ok((used, S::Entry));
                }
            }
        }
        Ok((used, S::Progress))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    fn node(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode {
        XmlNode::Element { name: name.into(), attrs, children }
    }

    #[test]
    fn neutral_entries_advance_with_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/hyperlink-entries.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let groups = case["groups"].as_array().unwrap().iter().map(|group| {
                let links = group.as_array().unwrap().iter().map(|reference| node("hyperlink", vec![XmlAttr { name: "ref".into(), value: reference.as_str().unwrap().into() }], vec![])).collect();
                node("hyperlinks", vec![], links)
            }).collect();
            let root = node("worksheet", vec![XmlAttr { name: "xmlns".into(), value: case["namespace"].as_str().unwrap().into() }], groups);
            let mut cursor = HyperlinkEntriesCursor::default();
            let mut found = Vec::new();
            let mut terminal = None;
            for _ in 0..100_000 {
                let (used, status) = cursor.advance(&root, 1).unwrap();
                assert!(used <= 1);
                match status {
                    HyperlinkEntryStatus::Progress => {}
                    HyperlinkEntryStatus::Entry => {
                        let (_, _, XmlNode::Element { attrs, .. }) = cursor.entry(&root).unwrap().unwrap() else { panic!("expected hyperlink"); };
                        found.push(attrs[0].value.as_str());
                        cursor.acknowledge(&root).unwrap();
                    }
                    status => { terminal = Some(status); break; }
                }
            }
            let expected: Vec<&str> = case["expected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
            assert_eq!(found, expected, "{}", case["name"]);
            assert_eq!(terminal, Some(if case["ambiguous"].as_bool().unwrap() { HyperlinkEntryStatus::Ambiguous } else { HyperlinkEntryStatus::Complete }));
        }
    }
}
