//! 📚 Bounded selection of a workbook relationship and its indexed XML part.

use semio_s_artifact_stdio_xlsx_base_vocabulary::REL_TYPE_OFFICE_DOCUMENT_STRICT;
use semio_s_artifact_stdio_zip_opc::opc::{OpcPackage, REL_TYPE_OFFICE_DOCUMENT};

#[path = "../../workbook-children.rs"]
pub mod workbook_children;

#[path = "../../workbook-source.rs"]
pub mod workbook_source;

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

    /// 📍️ Borrows the selected relationship target after completion without copying it.
    pub fn target<'a>(&self, package: &'a OpcPackage) -> Option<&'a str> {
        if !self.complete { return None; }
        let (owner, relationships) = package.relationships.groups().next()?;
        if !owner.is_empty() { return None; }
        relationships.get(self.selected?) .map(|relationship| relationship.target.as_str())
    }
}

/// 📦️ Incremental first-match XML part lookup, including leading-slash normalization.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetPartCursor { skip: usize, index: usize, offset: usize, phase: u8, selected: Option<usize> }

impl WorksheetPartCursor {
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
