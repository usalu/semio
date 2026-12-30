//! 📚 Bounded selection of a workbook relationship and its indexed XML part.

use semio_s_artifact_stdio_xlsx_base_vocabulary::{REL_TYPE_OFFICE_DOCUMENT_STRICT, R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [R_NS, R_NS_STRICT];
use semio_s_artifact_stdio_zip_opc::opc::{OpcPackage, REL_TYPE_OFFICE_DOCUMENT};

#[path = "../../append-metadata.rs"]
pub mod append_metadata;

#[path = "../../override-path.rs"]
pub mod override_path;

#[path = "../../relationship-owner.rs"]
mod relationship_owner;
pub use relationship_owner::{WorkbookRelationshipOwnerCursor, WorksheetRelationshipCursor};

#[path = "../../workbook-children.rs"]
pub mod workbook_children;

#[path = "../../workbook-source.rs"]
pub mod workbook_source;

#[path = "../../worksheet-cells.rs"]
pub mod worksheet_cells;

#[path = "../../sheet-inert.rs"]
pub mod sheet_inert;

#[path = "../../workbook-entries.rs"]
pub mod workbook_entries;

#[path = "../../workbook-discovery.rs"]
pub mod workbook_discovery;

#[path = "../../exact-attribute.rs"]
pub mod exact_attribute;

#[path = "../../hyperlink-area.rs"]
pub mod hyperlink_area;

#[path = "../../hyperlink-entries.rs"]
pub mod hyperlink_entries;

#[path = "../../hyperlink-id.rs"]
pub mod hyperlink_id;

#[path = "../../hyperlink-relationship.rs"]
pub mod hyperlink_relationship;

#[path = "../../sheet-visibility.rs"]
pub mod sheet_visibility;

#[path = "../../active-tab.rs"]
pub mod active_tab;

#[path = "../../exact-text.rs"]
pub mod exact_text;

#[cfg(test)]
#[path = "../../🧪️tests/🔬️discovery/🦀️.rs"]
mod discovery_laws;

/// 📂 Lends the original path at one XML part index.
pub trait XmlPartPaths {
    fn part_path_at(&self, index: usize) -> Option<&str>;
}

/// 🔗️ Incremental package-root office-document relationship selection.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookRelationshipCursor { next: usize, strict: Option<usize>, selected: Option<usize>, complete: bool }

impl WorkbookRelationshipCursor {
    /// ⏭️ Examines at most `maximum_items` relationships, preserving Transitional-first selection.
    pub fn advance(&mut self, package: &OpcPackage, maximum_items: usize) -> (usize, bool) {
        if self.complete { return (0, true); }
        let Some((owner, relationships)) = package.relationships.groups().next() else { self.complete = true; return (0, true) };
        if !owner.is_empty() { self.complete = true; return (0, true); }
        let mut used = 0;
        while used < maximum_items {
            let Some(relationship) = relationships.get(self.next) else { self.selected = self.strict; self.complete = true; return (used, true) };
            let index = self.next;
            self.next += 1; used += 1;
            if relationship.rel_type == REL_TYPE_OFFICE_DOCUMENT { self.selected = Some(index); self.complete = true; return (used, true); }
            if self.strict.is_none() && relationship.rel_type == REL_TYPE_OFFICE_DOCUMENT_STRICT { self.strict = Some(index); }
        }
        (used, false)
    }

    /// 🔢 Returns the selected package-root relationship index.
    pub fn relationship_index(&self) -> Option<usize> { self.selected }

    /// 📍️ Borrows the selected relationship target after completion without copying it.
    pub fn target<'a>(&self, package: &'a OpcPackage) -> Option<&'a str> {
        if !self.complete { return None; }
        let (owner, relationships) = package.relationships.groups().next()?;
        if !owner.is_empty() { return None; }
        relationships.get(self.selected?) .map(|relationship| relationship.target.as_str())
    }
}

/// 📚️ Resumable selection of the first SpreadsheetML `sheets` child of a workbook.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookSheetsCursor { index: usize, matched: usize, phase: u8, name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, selected: Option<usize>, complete: bool }

impl WorkbookSheetsCursor {
    /// 📍️ Current child index for bounded progress diagnostics.
    pub fn index(&self) -> usize { self.index }

    /// ⏭️ Scans child names and namespace declarations using at most `maximum_work` units.
    pub fn advance(&mut self, root: &XmlNode, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_for(root, "sheets", &SPREADSHEETML_NAMESPACES, maximum_work)
    }

    /// 🎯 Finds the first child of the given expanded name.
    pub fn advance_for(&mut self, root: &XmlNode, expected: &str, namespaces: &[&str], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_nth(root, expected, namespaces, 0, maximum_work)
    }

    /// 🔢 Finds the given zero-based occurrence of this expanded child name.
    pub fn advance_nth(&mut self, root: &XmlNode, expected: &str, namespaces: &[&str], nth: usize, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        let XmlNode::Element { children, .. } = root else { return Err("workbook root is not an element") };
        let mut used = 0;
        while used < maximum_work && !self.complete {
            let Some(node) = children.get(self.index) else { self.complete = true; break };
            let XmlNode::Element { name, .. } = node else { self.index += 1; used += 1; continue };
            if self.phase == 0 {
                let (work, done) = self.name.advance(name, maximum_work - used);
                used += work;
                if !done { break; }
                self.phase = 1;
            }
            let (prefix, local) = self.name.parts(name).ok_or("workbook child name changed")?;
            let ancestors = [root, node];
            let (work, done) = self.namespace.advance(&ancestors, prefix, maximum_work - used);
            used += work;
            if !done { break; }
            let uri = match self.namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound XML namespace prefix in workbook child") };
            if local == expected && namespaces.contains(&uri) {
                if self.matched == nth { self.selected = Some(self.index); self.complete = true; break; }
                self.matched += 1;
            }
            self.index += 1; self.phase = 0; self.name = WorksheetQualifiedNameCursor::default(); self.namespace = WorksheetNamespaceCursor::default();
        }
        Ok((used, self.complete))
    }

    /// 📍️ Returns the first matching child index after completion.
    pub fn child_index(&self) -> Option<usize> { self.selected }

    /// ⏩ Continues from the held match towards a later occurrence or restarts for any other; `false` when `nth` is already held.
    pub fn retarget(&mut self, nth: usize) -> bool {
        match self.selected {
            Some(_) if self.matched == nth => return false,
            Some(_) if self.matched < nth => { self.selected = None; self.complete = false; }
            _ => *self = Self::default(),
        }
        true
    }

    /// 🏷️ Borrows the prefix already parsed for the selected child.
    pub fn selected_prefix<'a>(&self, child: &'a XmlNode) -> Option<&'a str> {
        self.selected?;
        let XmlNode::Element { name, .. } = child else { return None };
        self.name.parts(name).map(|(prefix, _)| prefix)
    }
}

/// 🏷️ Resumable selection of a sheet's unqualified name or relationship-qualified ID.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAttributeCursor { relationship_id: bool, index: usize, phase: u8, name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, selected: Option<usize>, complete: bool }

impl WorksheetAttributeCursor {
    /// 📍️ Current attribute index for bounded progress diagnostics.
    pub fn index(&self) -> usize { self.index }

    /// 🌱️ Selects `name` when false and a relationship namespace `id` when true.
    pub fn new(relationship_id: bool) -> Self { Self { relationship_id, ..Default::default() } }

    /// ⏭️ Resolves attribute names and declarations under caller-owned immutable ancestors.
    pub fn advance(&mut self, ancestors: &[&XmlNode], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if self.relationship_id {
            self.advance_for(ancestors, "id", &OFFICE_RELATIONSHIP_NAMESPACES, maximum_work)
        } else {
            self.advance_for(ancestors, "name", &[""], maximum_work)
        }
    }

    /// 🔗 Resolves a relationship ID without changing or restarting the selected cursor.
    pub fn advance_relationship_id(&mut self, ancestors: &[&XmlNode], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_for(ancestors, "id", &OFFICE_RELATIONSHIP_NAMESPACES, maximum_work)
    }

    /// 🆔 Resolves the selected sheet's exact unqualified sheetId field under the work grant.
    pub fn advance_sheet_id(&mut self, ancestors: &[&XmlNode], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_for(ancestors, "sheetId", &[""], maximum_work)
    }

    /// 🎯 Finds an attribute of the given expanded name in a borrowed ancestor list.
    pub fn advance_for(&mut self, ancestors: &[&XmlNode], expected: &str, namespaces: &[&str], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_for_in(ancestors.len(), |index| ancestors.get(index).copied(), expected, namespaces, maximum_work)
    }

    /// 📎 Finds a namespaced attribute under indexed immutable ancestors.
    pub fn advance_for_in<'a>(&mut self, ancestor_count: usize, ancestor: impl Fn(usize) -> Option<&'a XmlNode>, expected: &str, namespaces: &[&str], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        let Some(XmlNode::Element { attrs, .. }) = ancestor_count.checked_sub(1).and_then(&ancestor) else { return Err("sheet is not an element") };
        let mut used = 0;
        while used < maximum_work && !self.complete {
            let Some(attribute) = attrs.get(self.index) else { self.complete = true; break };
            if self.phase == 0 {
                let (work, done) = self.name.advance(&attribute.name, maximum_work - used);
                used += work;
                if !done { break; }
                self.phase = 1;
            }
            if self.phase == 1 {
                if used == maximum_work { break; }
                used += 1; self.phase = 2;
            }
            let (prefix, local) = self.name.parts(&attribute.name).ok_or("sheet attribute name changed")?;
            let uri = match prefix {
                "" if self.name.is_unprefixed() => "",
                "xml" => "http://www.w3.org/XML/1998/namespace",
                "xmlns" => "http://www.w3.org/2000/xmlns/",
                _ => {
                    let (work, done) = self.namespace.advance_in(ancestor_count, &ancestor, prefix, maximum_work - used);
                    used += work;
                    if !done { break; }
                    self.namespace.namespace_in(&ancestor).ok_or("unbound XML namespace prefix in sheet attribute")?
                }
            };
            if local == expected && namespaces.contains(&uri) { self.selected = Some(self.index); self.complete = true; break; }
            self.index += 1; self.phase = 0; self.name = WorksheetQualifiedNameCursor::default(); self.namespace = WorksheetNamespaceCursor::default();
        }
        Ok((used, self.complete))
    }

    /// 🔁 Starts another paid scan immediately after the selected attribute.
    pub fn after_match(&self) -> Option<Self> {
        Some(Self { relationship_id: self.relationship_id, index: self.selected?.checked_add(1)?, ..Default::default() })
    }

    /// 📍️ Borrows the first matching attribute value after completion.
    pub fn value<'a>(&self, sheet: &'a XmlNode) -> Option<&'a str> {
        let XmlNode::Element { attrs, .. } = sheet else { return None };
        attrs.get(self.selected?).map(|attribute| attribute.value.as_str())
    }
}

/// 📄️ Resumable selection of the first named SpreadsheetML sheet.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookSheetCursor { index: usize, ordinal: usize, phase: u8, offset: usize, name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, attribute: WorksheetAttributeCursor, selected: Option<usize>, complete: bool }

impl WorkbookSheetCursor {
    /// 📍️ Current child and attribute indices for bounded progress diagnostics.
    pub fn index(&self) -> usize { self.index }
    /// 🏷️ Current sheet attribute index for bounded progress diagnostics.
    pub fn attribute_index(&self) -> usize { self.attribute.index() }

    fn next_sheet(&mut self) {
        if self.phase >= 2 { self.ordinal += 1; }
        self.index += 1; self.phase = 0; self.offset = 0;
        self.name = WorksheetQualifiedNameCursor::default(); self.namespace = WorksheetNamespaceCursor::default(); self.attribute = WorksheetAttributeCursor::new(false);
    }

    /// ⏭️ Resolves sheet element namespaces and compares names within the work grant.
    pub fn advance(&mut self, root: &XmlNode, sheets: &XmlNode, sheet_name: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_matching(root, sheets, &SPREADSHEETML_NAMESPACES, Some(sheet_name), maximum_work)
    }

    fn advance_matching(&mut self, root: &XmlNode, sheets: &XmlNode, namespaces: &[&str], sheet_name: Option<&str>, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        let XmlNode::Element { children, .. } = sheets else { return Err("workbook sheets is not an element") };
        let mut used = 0;
        while used < maximum_work && !self.complete {
            let Some(sheet) = children.get(self.index) else { self.complete = true; break };
            let XmlNode::Element { name, .. } = sheet else { self.next_sheet(); used += 1; continue };
            if self.phase == 0 {
                let (work, done) = self.name.advance(name, maximum_work - used); used += work;
                if !done { break; }
                self.phase = 1;
            }
            let ancestors = [root, sheets, sheet];
            if self.phase == 1 {
                let (prefix, local) = self.name.parts(name).ok_or("sheet element name changed")?;
                let (work, done) = self.namespace.advance(&ancestors, prefix, maximum_work - used); used += work;
                if !done { break; }
                let uri = match self.namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound XML namespace prefix in sheet element") };
                if local != "sheet" || !namespaces.contains(&uri) { self.next_sheet(); continue; }
                self.phase = 2;
            }
            if self.phase == 2 {
                let (work, done) = self.attribute.advance(&ancestors, maximum_work - used)?; used += work;
                if !done { break; }
                if self.attribute.value(sheet).is_none() {
                    if sheet_name.is_none() { return Err("worksheet name missing"); }
                    self.next_sheet();
                    continue;
                }
                self.phase = 3;
            }
            if used == maximum_work { break; }
            let candidate = self.attribute.value(sheet).ok_or("sheet name changed")?;
            used += 1;
            let Some(sheet_name) = sheet_name else {
                self.selected = Some(self.index);
                self.complete = true;
                break;
            };
            if candidate.len() != sheet_name.len() || (self.offset < sheet_name.len() && candidate.as_bytes()[self.offset] != sheet_name.as_bytes()[self.offset]) { self.next_sheet(); continue; }
            if self.offset < sheet_name.len() { self.offset += 1; }
            if self.offset == sheet_name.len() { self.selected = Some(self.index); self.complete = true; }
        }
        Ok((used, self.complete))
    }

    /// 📍️ Returns the first matching sheet index after completion.
    pub fn child_index(&self) -> Option<usize> { self.selected }
    /// 🔢 Returns the matching sheet ordinal among workbook sheet elements.
    pub fn ordinal(&self) -> Option<usize> { self.selected.map(|_| self.ordinal) }
}

/// 🏷️ One step of the borrowed worksheet-name inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookSheetNameStep<'a> {
    Pending,
    Name { name: &'a str, ordinal: usize },
    Complete,
}

/// 📒 Enumerates sheet names in workbook order from one immutable workbook root.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookSheetNameCursor { sheet: WorkbookSheetCursor }

impl WorkbookSheetNameCursor {
    /// ⏭️ Resolves at most one borrowed name within the supplied lexical work units and holds it until consumed.
    pub fn advance<'a>(&mut self, root: &'a XmlNode, sheets: &'a XmlNode, namespace: &str, maximum_work: usize) -> Result<(usize, WorkbookSheetNameStep<'a>), &'static str> {
        if !SPREADSHEETML_NAMESPACES.contains(&namespace) { return Err("invalid workbook namespace"); }
        let (used, complete) = self.sheet.advance_matching(root, sheets, &[namespace], None, maximum_work)?;
        if !complete { return Ok((used, WorkbookSheetNameStep::Pending)); }
        if self.sheet.child_index().is_none() { return Ok((used, WorkbookSheetNameStep::Complete)); }
        let (name, ordinal) = self.current(sheets).ok_or("sheet name changed")?;
        Ok((used, WorkbookSheetNameStep::Name { name, ordinal }))
    }

    /// 👁️ Borrows a discovered worksheet name until the caller consumes it.
    pub fn current<'a>(&self, sheets: &'a XmlNode) -> Option<(&'a str, usize)> {
        Some((self.sheet.attribute.value(self.current_node(sheets)?)?, self.sheet.ordinal))
    }

    /// 📄 Borrows the exact sheet element held by the completed name step.
    pub fn current_node<'a>(&self, sheets: &'a XmlNode) -> Option<&'a XmlNode> {
        let XmlNode::Element { children, .. } = sheets else { return None };
        children.get(self.current_child_index()?)
    }

    /// 📍 Returns the physical coordinate of the held worksheet element.
    pub fn current_child_index(&self) -> Option<usize> { self.sheet.child_index() }

    /// ⏩ Advances beyond the held name after the current caller finishes reading it.
    pub fn consume(&mut self) -> bool {
        if self.sheet.selected.take().is_none() { return false; }
        self.sheet.next_sheet();
        self.sheet.complete = false;
        true
    }
}

/// 📦️ Incremental first-match XML part lookup, including leading-slash normalization.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetPartCursor { skip: usize, index: usize, offset: usize, phase: u8, selected: Option<usize> }

impl WorksheetPartCursor {
    /// 🎯 Starts at the first part with the exact resolved target bytes.
    pub fn exact() -> Self { Self { phase: 1, ..Default::default() } }

    /// ⏩ Searches only after a previously selected normalized part index.
    pub fn after_index(index: usize) -> Option<Self> {
        Some(Self { index: index.checked_add(1)?, ..Default::default() })
    }

    /// ⏭️ Examines at most `maximum_work` path bytes against an unchanged snapshot.
    pub fn advance(&mut self, snapshot: &impl XmlPartPaths, path: &[u8], maximum_work: usize) -> (usize, bool) {
        let mut used = 0;
        while used < maximum_work && !self.is_complete() {
            used += 1;
            if self.phase == 0 {
                if path.get(self.skip) == Some(&b'/') { self.skip += 1; continue; }
                self.phase = 1;
                continue;
            }
            let Some(part) = snapshot.part_path_at(self.index) else { self.phase = 2; break };
            let Some(expected) = path.get(self.skip..) else { self.phase = 2; break };
            if part.len() != expected.len() || (self.offset < expected.len() && part.as_bytes()[self.offset] != expected[self.offset]) { self.index += 1; self.offset = 0; continue; }
            if self.offset < expected.len() { self.offset += 1; }
            if self.offset == expected.len() { self.selected = Some(self.index); self.phase = 2; }
        }
        (used, self.is_complete())
    }

    /// 🏁️ Reports whether the part search reached a match or exhausted its input.
    pub fn is_complete(&self) -> bool { self.phase == 2 }

    /// 📍️ Returns the selected XML part index after completion.
    pub fn part_index(&self) -> Option<usize> { self.selected }
}

#[path = "../../workbook-epoch.rs"]
pub mod workbook_epoch;
