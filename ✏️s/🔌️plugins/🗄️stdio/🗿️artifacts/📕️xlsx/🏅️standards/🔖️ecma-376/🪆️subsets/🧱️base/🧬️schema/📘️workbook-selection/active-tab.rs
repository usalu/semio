//! 🧭 Paid discovery of the workbook's first saved active tab.

use crate::{WorkbookSheetsCursor, WorksheetAttributeCursor};
use semio_s_artifact_stdio_xlsx_base_vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 Saved active tab, or the renderer's first-visible fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveTabResult { Fallback, Value(u32) }

/// 📑 Scans only original workbook metadata and holds no XML references.
#[derive(Default)]
pub struct ActiveTabCursor {
    root: usize,
    namespace: usize,
    namespace_len: usize,
    group: WorkbookSheetsCursor,
    name: WorksheetQualifiedNameCursor,
    scope: WorksheetNamespaceCursor,
    attribute: WorksheetAttributeCursor,
    duplicate: Option<WorksheetAttributeCursor>,
    item: usize,
    compared: usize,
    offset: usize,
    number: u32,
    parse: u8,
    negative: bool,
    has_digit: bool,
    phase: u8,
    result: Option<ActiveTabResult>,
}

impl ActiveTabCursor {
    fn children(node: &XmlNode) -> Result<&[XmlNode], &'static str> {
        match node { XmlNode::Element { children, .. } => Ok(children), _ => Err("workbook view parent changed") }
    }

    fn group<'a>(&self, root: &'a XmlNode) -> Result<&'a XmlNode, &'static str> {
        Self::children(root)?.get(self.group.child_index().ok_or("workbook views missing")?).ok_or("workbook views changed")
    }

    fn item<'a>(&self, root: &'a XmlNode) -> Result<(&'a XmlNode, &'a XmlNode), &'static str> {
        let group = self.group(root)?;
        Ok((group, Self::children(group)?.get(self.item).ok_or("workbook view changed")?))
    }

    fn next_item(&mut self) {
        self.item += 1;
        self.name = Default::default();
        self.scope = Default::default();
        self.compared = 0;
        self.phase = 2;
    }

    /// ⏭ Advances the namespace and numeric scans within the supplied work grant.
    pub fn advance(&mut self, root: &XmlNode, namespace: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if self.phase != 0 && (self.root != std::ptr::from_ref(root) as usize || self.namespace != namespace.as_ptr() as usize || self.namespace_len != namespace.len()) {
            return Err("active tab source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if self.phase == 0 {
            self.root = std::ptr::from_ref(root) as usize;
            self.namespace = namespace.as_ptr() as usize;
            self.namespace_len = namespace.len();
            self.phase = 1;
            used += 1;
        }
        while used < maximum_work && self.result.is_none() {
            if self.phase == 1 {
                let (work, done) = self.group.advance_for(root, "bookViews", &[namespace], maximum_work - used)?;
                used += work;
                if !done { break; }
                if self.group.child_index().is_none() { self.result = Some(ActiveTabResult::Fallback); }
                else { self.phase = 2; }
            } else if self.phase == 2 {
                let group = self.group(root)?;
                let Some(item) = Self::children(group)?.get(self.item) else { used += 1; self.result = Some(ActiveTabResult::Fallback); continue; };
                let XmlNode::Element { name, .. } = item else { used += 1; self.item += 1; continue; };
                let (work, done) = self.name.advance(name, maximum_work - used);
                used += work;
                if !done { break; }
                self.phase = 3;
            } else if self.phase == 3 {
                let (group, item) = self.item(root)?;
                let XmlNode::Element { name, .. } = item else { return Err("workbook view changed"); };
                let (prefix, local) = self.name.parts(name).ok_or("workbook view name changed")?;
                let (work, done) = self.scope.advance(&[root, group, item], prefix, maximum_work - used);
                used += work;
                if !done { break; }
                let uri = self.scope.namespace(&[root, group, item]).or_else(|| prefix.is_empty().then_some("")).ok_or("workbook view namespace missing")?;
                if local != "workbookView" || uri.len() != namespace.len() { self.next_item(); }
                else { self.compared = 0; self.phase = 4; }
            } else if self.phase == 4 {
                let (group, item) = self.item(root)?;
                let uri = self.scope.namespace(&[root, group, item]).ok_or("workbook view namespace missing")?;
                if self.compared < uri.len() {
                    used += 1;
                    if uri.as_bytes()[self.compared] != namespace.as_bytes()[self.compared] { self.next_item(); }
                    else { self.compared += 1; }
                } else { used += 1; self.phase = 5; }
            } else if self.phase == 5 {
                let (group, item) = self.item(root)?;
                let (work, done) = self.attribute.advance_for(&[root, group, item], "activeTab", &[""], maximum_work - used)?;
                used += work;
                if !done { break; }
                if self.attribute.value(item).is_none() { self.result = Some(ActiveTabResult::Fallback); }
                else { self.duplicate = self.attribute.after_match(); self.phase = 6; }
            } else if self.phase == 6 {
                let (group, item) = self.item(root)?;
                let duplicate = self.duplicate.as_mut().ok_or("active tab cursor changed")?;
                let (work, done) = duplicate.advance_for(&[root, group, item], "activeTab", &[""], maximum_work - used)?;
                used += work;
                if !done { break; }
                if duplicate.value(item).is_some() { self.result = Some(ActiveTabResult::Fallback); }
                else { self.phase = 7; }
            } else {
                let (_, item) = self.item(root)?;
                let value = self.attribute.value(item).ok_or("active tab changed")?;
                if self.offset == value.len() {
                    used += 1;
                    self.result = Some(if self.has_digit { ActiveTabResult::Value(self.number) } else { ActiveTabResult::Fallback });
                    continue;
                }
                let byte = value.as_bytes()[self.offset];
                self.offset += 1;
                used += 1;
                let whitespace = matches!(byte, b' ' | b'\t' | b'\r' | b'\n');
                match self.parse {
                    0 if whitespace => {}
                    0 if byte == b'+' || byte == b'-' => { self.negative = byte == b'-'; self.parse = 1; }
                    0 | 1 | 2 if byte.is_ascii_digit() => {
                        let digit = u32::from(byte - b'0');
                        if self.negative && digit != 0 { self.result = Some(ActiveTabResult::Fallback); continue; }
                        let Some(value) = self.number.checked_mul(10).and_then(|value| value.checked_add(digit)) else { self.result = Some(ActiveTabResult::Fallback); continue; };
                        self.number = value;
                        self.has_digit = true;
                        self.parse = 2;
                    }
                    2 | 3 if whitespace => { self.parse = 3; }
                    _ => self.result = Some(ActiveTabResult::Fallback),
                }
            }
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed saved-tab result.
    pub fn result(&self) -> Option<ActiveTabResult> { self.result }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xlsx_base_vocabulary::SML_NS;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    #[test]
    fn neutral_active_tabs_use_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/active-tab.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let views: Vec<XmlNode> = case["views"].as_array().unwrap().iter().map(|value| {
                let attrs = value.as_str().map(|value| vec![XmlAttr { name: "activeTab".into(), value: value.into() }]).unwrap_or_default();
                XmlNode::Element { name: "workbookView".into(), attrs, children: vec![] }
            }).collect();
            let children = if views.is_empty() { vec![] } else { vec![XmlNode::Element { name: "bookViews".into(), attrs: vec![], children: views }] };
            let root = XmlNode::Element { name: "workbook".into(), attrs: vec![XmlAttr { name: "xmlns".into(), value: SML_NS.into() }], children };
            let expected = case["result"].as_u64().map_or(ActiveTabResult::Fallback, |value| ActiveTabResult::Value(value as u32));
            let mut cursor = ActiveTabCursor::default();
            for _ in 0..100_000 {
                let (used, done) = cursor.advance(&root, SML_NS, 1).unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result(), Some(expected), "{}", case["name"]);
        }
    }
}
