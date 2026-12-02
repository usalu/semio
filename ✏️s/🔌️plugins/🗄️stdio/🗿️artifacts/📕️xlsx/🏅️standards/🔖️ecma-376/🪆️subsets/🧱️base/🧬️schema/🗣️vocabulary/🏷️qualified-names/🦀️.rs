//! 🏷️ Bounded XML name and namespace selection for SpreadsheetML.

use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🏷️ Incrementally splits one XML qualified name at its first colon.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetQualifiedNameCursor { offset: usize, colon: Option<usize>, complete: bool }

impl WorksheetQualifiedNameCursor {
    /// ⏭️ Scans at most `maximum_work` UTF-8 bytes from an unchanged name.
    pub fn advance(&mut self, name: &str, maximum_work: usize) -> (usize, bool) {
        let mut used = 0;
        while used < maximum_work && !self.complete {
            let Some(&byte) = name.as_bytes().get(self.offset) else { self.complete = true; break };
            used += 1;
            if byte == b':' { self.colon = Some(self.offset); self.complete = true; } else { self.offset += 1; }
        }
        if self.offset == name.len() { self.complete = true; }
        (used, self.complete)
    }

    /// 🔎️ Reports whether a complete name has no prefix separator.
    pub fn is_unprefixed(&self) -> bool { self.complete && self.colon.is_none() }

    /// 📍️ Borrows the completed prefix and local name.
    pub fn parts<'a>(&self, name: &'a str) -> Option<(&'a str, &'a str)> {
        if !self.complete { return None; }
        match self.colon { Some(index) => Some((name.get(..index)?, name.get(index + 1..)?)), None => Some(("", name)) }
    }
}

/// 🧭️ Incremental last-declaration-wins namespace lookup across caller-owned ancestors.
#[derive(Clone, Copy, Debug)]
pub struct WorksheetNamespaceCursor { ancestor: usize, attribute: usize, offset: usize, started: bool, complete: bool, selected: Option<(usize, usize)> }

impl Default for WorksheetNamespaceCursor {
    fn default() -> Self { Self { ancestor: 0, attribute: usize::MAX, offset: 0, started: false, complete: false, selected: None } }
}

impl WorksheetNamespaceCursor {
    /// ⏭️ Examines at most `maximum_work` declarations or prefix bytes without copying them.
    pub fn advance(&mut self, ancestors: &[&XmlNode], prefix: &str, maximum_work: usize) -> (usize, bool) {
        self.advance_in(ancestors.len(), |index| ancestors.get(index).copied(), prefix, maximum_work)
    }

    /// 🧭️ Resolves a namespace over stable indexed ancestors.
    pub fn advance_in<'a>(&mut self, ancestor_count: usize, ancestor: impl Fn(usize) -> Option<&'a XmlNode>, prefix: &str, maximum_work: usize) -> (usize, bool) {
        if !self.started { self.ancestor = ancestor_count; self.started = true; }
        let mut used = 0;
        while used < maximum_work && !self.complete {
            used += 1;
            if self.ancestor == 0 { self.complete = true; break; }
            let Some(XmlNode::Element { attrs, .. }) = ancestor(self.ancestor - 1) else { self.ancestor -= 1; self.attribute = usize::MAX; continue };
            if self.attribute == usize::MAX { self.attribute = attrs.len(); }
            if self.attribute == 0 { self.ancestor -= 1; self.attribute = usize::MAX; self.offset = 0; continue; }
            let Some(attribute) = attrs.get(self.attribute - 1) else { self.complete = true; break };
            let declaration = if attribute.name == "xmlns" { Some("") } else { attribute.name.strip_prefix("xmlns:") };
            let Some(candidate) = declaration else { self.attribute -= 1; self.offset = 0; continue };
            if candidate.len() != prefix.len() || (self.offset < prefix.len() && candidate.as_bytes()[self.offset] != prefix.as_bytes()[self.offset]) { self.attribute -= 1; self.offset = 0; continue; }
            if self.offset < prefix.len() { self.offset += 1; }
            if self.offset == prefix.len() { self.selected = Some((self.ancestor - 1, self.attribute - 1)); self.complete = true; }
        }
        (used, self.complete)
    }

    /// 📍️ Borrows the selected namespace URI after completion.
    pub fn namespace<'a>(&self, ancestors: &[&'a XmlNode]) -> Option<&'a str> {
        self.namespace_in(|index| ancestors.get(index).copied())
    }

    /// 📎️ Borrows the resolved URI through the same ancestry projection.
    pub fn namespace_in<'a>(&self, ancestor: impl Fn(usize) -> Option<&'a XmlNode>) -> Option<&'a str> {
        let (index, attribute) = self.selected?;
        let XmlNode::Element { attrs, .. } = ancestor(index)? else { return None };
        attrs.get(attribute).map(|attribute| attribute.value.as_str())
    }
}
