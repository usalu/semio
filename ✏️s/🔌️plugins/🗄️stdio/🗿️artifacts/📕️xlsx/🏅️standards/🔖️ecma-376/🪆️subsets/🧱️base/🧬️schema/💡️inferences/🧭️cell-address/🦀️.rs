//! 🧭️ Namespace-aware, lineage-bound addresses for authoritative SpreadsheetML cells.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{CanonicalPartPathCursor, column_letter};
#[cfg(test)]
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::element_matches;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::expanded_element_name;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::namespace_scope;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::positioned_worksheet_children;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetAxis, WorksheetCoordinateCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::REL_TYPE_OFFICE_DOCUMENT_STRICT;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::R_NS;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::R_NS_STRICT;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS_STRICT;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeCursor, RevisionTreeFrame, RevisionTreeStatus, XmlRevisionView, RevisionPollTurn, poll_original_revision_seeded_guarded};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target, OpcPackage, REL_TYPE_OFFICE_DOCUMENT};

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{XLSX_MAX_COLUMN, XLSX_MAX_ROW};
const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [R_NS, R_NS_STRICT];

#[path = "🧭️worksheet-identity/🦀️.rs"]
pub mod worksheet_identity;
#[path = "🔤️shared-string-index/🦀️.rs"]
mod shared_string_index;
#[path = "🔤️shared-string-table/🦀️.rs"]
mod shared_string_table;
pub use shared_string_table::{RevisionSharedStringEntryCursor, RevisionSharedStringEntryStatus, RevisionSharedStringEntryStorage};
#[path = "🧭️worksheet-output/🦀️.rs"]
pub mod worksheet_output;
#[path = "🔎️worksheet-cells/🦀️.rs"]
mod worksheet_cells;
#[path = "🧮️array-groups/🦀️.rs"]
pub mod array_groups;

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XlsxCellAddress {
    pub part_path: String,
    pub node_path: Vec<usize>,
    pub namespace_uri: String,
    pub local_name: String,
    pub revision: String,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XlsxWorksheetAddress {
    pub part_path: String,
    pub node_path: Vec<usize>,
    pub namespace_uri: String,
    pub local_name: String,
    pub revision: String,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XlsxCellVacancyAddress {
    pub worksheet: XlsxWorksheetAddress,
    pub row: u32,
    pub column: u32,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<XlsxCellPlacement>,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XlsxCellPlacement {
    pub index: usize,
    pub unanchor_next: bool,
}

pub struct ResolvedXlsxCellAddress<'a> {
    pub part_index: usize,
    pub node: &'a XmlNode,
}

pub struct ResolvedXlsxWorksheetAddress<'a> {
    pub part_index: usize,
    pub node: &'a XmlNode,
}

fn validate_coordinates(row: u32, column: u32) -> Result<(), String> {
    if !(1..=XLSX_MAX_ROW).contains(&row) {
        return Err(format!("XLSX row {row} is outside 1..={XLSX_MAX_ROW}"));
    }
    if column > XLSX_MAX_COLUMN {
        return Err(format!("XLSX column {column} is outside 0..={XLSX_MAX_COLUMN}"));
    }
    Ok(())
}

fn validate_part_path(path: &str, kind: &str) -> Result<(), String> {
    if CanonicalPartPathCursor::default().advance(path.as_bytes(), usize::MAX).1 != Some(true) {
        return Err(format!("XLSX {kind} address partPath is not canonical"));
    }
    Ok(())
}

fn validate_node_path(path: &[usize], kind: &str) -> Result<(), String> {
    if path.iter().any(|index| *index as u64 > MAX_SAFE_INTEGER) {
        return Err(format!("XLSX {kind} address nodePath exceeds the cross-language safe integer range"));
    }
    Ok(())
}

fn validate_revision(revision: &str, kind: &str) -> Result<(), String> {
    if revision.len() != 16 || !revision.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
        return Err(format!("XLSX {kind} address revision is invalid"));
    }
    Ok(())
}

pub fn scoped_node_at_path<'a>(root: &'a XmlNode, path: &[usize]) -> Result<(&'a XmlNode, Vec<(String, String)>), String> {
    let mut node = root;
    let mut bindings = namespace_scope(&[], node);
    for &index in path {
        let XmlNode::Element { children, .. } = node else { return Err(format!("node path descends through non-element at child {index}")) };
        node = children.get(index).ok_or_else(|| format!("node path child {index} is outside {} children", children.len()))?;
        bindings = namespace_scope(&bindings, node);
    }
    Ok((node, bindings))
}

fn node_mut_at_path<'a>(node: &'a mut XmlNode, path: &[usize]) -> Option<&'a mut XmlNode> {
    let Some((&index, rest)) = path.split_first() else { return Some(node) };
    let XmlNode::Element { children, .. } = node else { return None };
    node_mut_at_path(children.get_mut(index)?, rest)
}

/// 🔤️ Progress for selecting the shared-string index at a revision address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevisionSharedStringIndexStatus { Progress, NeedAncestors(usize), Complete(Option<usize>) }

/// 🧭️ Discovers the shared-string index through the effective XML child coordinates of a revision view.
#[derive(Clone, Copy, Debug, Default)]
pub struct RevisionSharedStringIndexCursor {
    filled: usize,
    phase: u8,
    data_type: WorksheetAttributeCursor,
    index: shared_string_index::SharedStringIndexCursor,
}

impl RevisionSharedStringIndexCursor {
    /// ⏭️ Advances within the work grant. Keep the initialized ancestor slots across turns.
    pub fn advance_in<V: XmlRevisionView>(&mut self, view: &V, path: &[usize], ancestors: &mut [Option<V::Node>], maximum_work: usize) -> Result<(usize, RevisionSharedStringIndexStatus), &'static str> {
        use RevisionSharedStringIndexStatus as S;
        if self.phase == 2 { return Ok((0, S::Complete(self.index.index()))); }
        let count = path.len().checked_add(1).ok_or("shared string address depth exceeds capacity")?;
        if ancestors.len() < count { return Ok((0, S::NeedAncestors(count))); }
        let mut used = 0;
        while self.filled < count && used < maximum_work {
            let node = if self.filled == 0 { view.root() } else {
                let parent = ancestors[self.filled - 1].ok_or("shared string address ancestor is missing")?;
                view.child(parent, path[self.filled - 1]).ok_or("shared string address child is missing")?
            };
            ancestors[self.filled] = Some(node);
            self.filled += 1;
            used += 1;
        }
        if used == maximum_work { return Ok((used, S::Progress)); }
        let node = ancestors[count - 1].ok_or("shared string address target is missing")?;
        let (header, _) = view.header(node);
        let ancestor = |position: usize| ancestors.get(position).and_then(|node| *node).map(|node| view.header(node).0);
        if self.phase == 0 {
            if !matches!(header, XmlNode::Element { .. }) {
                self.phase = 2;
                return Ok((used + 1, S::Complete(None)));
            }
            let (work, done) = self.data_type.advance_for_in(count, ancestor, "t", &[""], maximum_work - used)?;
            used += work;
            if !done { return Ok((used, S::Progress)); }
            if self.data_type.value(header) != Some("s") {
                self.phase = 2;
                return Ok((used, S::Complete(None)));
            }
            self.phase = 1;
        }
        let (work, done) = self.index.advance_in(view, node, count, ancestor, maximum_work - used)?;
        if done { self.phase = 2; }
        Ok((used + work, if done { S::Complete(self.index.index()) } else { S::Progress }))
    }
}

fn referenced_shared_string_index<V: XmlRevisionView>(view: &V, path: &[usize]) -> Result<Option<usize>, String> {
    let mut cursor = RevisionSharedStringIndexCursor::default();
    let mut local = [None; 8];
    let mut overflow = Vec::new();
    loop {
        let ancestors = if overflow.is_empty() { &mut local[..] } else { &mut overflow[..] };
        match cursor.advance_in(view, path, ancestors, usize::MAX) {
            Ok((_, RevisionSharedStringIndexStatus::Complete(index))) => return Ok(index),
            Ok((_, RevisionSharedStringIndexStatus::NeedAncestors(count))) => overflow.resize(count, None),
            Ok((_, RevisionSharedStringIndexStatus::Progress)) => {},
            Err(error) => {
                let Some(cell) = ancestors.get(path.len()).and_then(|node| *node) else {
                    return Err(scoped_node_at_path_in(view, path).err().unwrap_or_else(|| error.into()));
                };
                if error == "unbound XML namespace prefix in sheet attribute" {
                    let (XmlNode::Element { attrs, .. }, _) = view.header(cell) else { return Err(error.into()) };
                    return Err(format!("unbound XML namespace prefix in attribute {}", attrs.get(cursor.data_type.index).map_or("", |attribute| attribute.name.as_str())));
                }
                if error == "unbound XML namespace prefix in shared string child" {
                    return Err(format!("unbound XML namespace prefix in element {}", cursor.index.child_name_in(view, cell).unwrap_or("")));
                }
                return Err(error.into());
            }
        }
    }
}

fn referenced_shared_string<'a>(snapshot: &'a XlsxSnapshot, root: &XmlNode, path: &[usize]) -> Result<Option<&'a XmlNode>, String> {
    let Some(index) = referenced_shared_string_index(&MaterializedRevisionView::new(root), path)? else { return Ok(None) };
    shared_string_entry(snapshot, &workbook_path(snapshot)?, index)
}

fn shared_string_entry<'a>(snapshot: &'a XlsxSnapshot, workbook: &str, index: usize) -> Result<Option<&'a XmlNode>, String> {
    use shared_string_table::{SharedStringTableCursor, SharedStringTableStatus};
    let mut cursor = SharedStringTableCursor::default();
    let mut buffer = Vec::new();
    loop {
        match cursor.advance(snapshot, workbook.as_bytes(), index, &mut buffer, usize::MAX)
            .map_err(|error| shared_string_table_error(error, cursor.offending_name(snapshot)))?.1 {
            SharedStringTableStatus::Complete => return Ok(cursor.entry(snapshot)),
            SharedStringTableStatus::Progress => {},
            SharedStringTableStatus::NeedBytes(required) => buffer.resize(required, 0),
        }
    }
}

fn shared_string_table_error(error: &str, name: Option<&str>) -> String {
    if error == "unbound XML namespace prefix in workbook child" {
        format!("unbound XML namespace prefix in element {}", name.unwrap_or(""))
    } else {
        error.into()
    }
}

fn address_revision(snapshot: &XlsxSnapshot, root: &XmlNode, path: &[usize]) -> Result<String, String> {
    address_revision_in(snapshot, &MaterializedRevisionView::new(root), path)
}

fn address_revision_in<V: XmlRevisionView>(snapshot: &XlsxSnapshot, view: &V, path: &[usize]) -> Result<String, String> {
    let mut stream = RevisionHashStream::default();
    stream.append_address_in(view, path).map_err(str::to_string)?;
    if let Some(index) = referenced_shared_string_index(view, path)? {
        use RevisionSharedStringEntryStatus as S;
        let mut initial = [RevisionTreeFrame::default(); 16];
        let mut overflow = Vec::new();
        let owner = workbook_path(snapshot)?;
        let mut cursor = RevisionSharedStringEntryCursor::default();
        let mut path = Vec::new();
        loop {
            let frames = if overflow.is_empty() { &mut initial[..] } else { &mut overflow[..] };
            let storage = RevisionSharedStringEntryStorage { path: &mut path, frames };
            match cursor.advance(snapshot, owner.as_bytes(), index, &mut stream, storage, usize::MAX)
                .map_err(|error| shared_string_table_error(error, cursor.offending_name(snapshot)))?.1 {
                S::Complete => break,
                S::NeedPathBytes(required) => path.resize(required, 0),
                S::NeedFrames(required) => {
                    if overflow.is_empty() { overflow.extend_from_slice(&initial); }
                    overflow.resize(required.max(overflow.len().saturating_mul(2)), RevisionTreeFrame::default());
                }
                S::Progress | S::NeedBudget(_) => {},
            }
        }
    }
    Ok(stream.revision())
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

/// 🔗️ Incremental owner and relationship-ID selection without copying package strings.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetRelationshipCursor { low: usize, high: usize, group: usize, relationship: usize, offset: usize, phase: u8, selected: Option<(usize, usize)> }

#[derive(Clone, Copy)]
enum RelationshipMatch<'a> { Id(&'a str), TypeSuffix(&'a str) }

impl WorksheetRelationshipCursor {
    /// ⏭️ Examines at most `maximum_work` owner or ID bytes against an unchanged package.
    pub fn advance(&mut self, package: &OpcPackage, owner: &[u8], id: &str, maximum_work: usize) -> (usize, bool) {
        self.advance_for(package, owner, RelationshipMatch::Id(id), maximum_work)
    }

    fn advance_type_suffix(&mut self, package: &OpcPackage, owner: &[u8], suffix: &str, maximum_work: usize) -> (usize, bool) {
        self.advance_for(package, owner, RelationshipMatch::TypeSuffix(suffix), maximum_work)
    }

    fn advance_for(&mut self, package: &OpcPackage, owner: &[u8], selection: RelationshipMatch<'_>, maximum_work: usize) -> (usize, bool) {
        let mut used = 0;
        while used < maximum_work && self.phase != 3 {
            used += 1;
            if self.phase == 0 {
                self.high = package.relationships.owner_count();
                self.phase = 1;
                continue;
            }
            if self.phase == 1 {
                if self.low >= self.high { self.phase = 3; continue; }
                self.group = self.low + (self.high - self.low) / 2;
                let Some((candidate, _)) = package.relationships.groups().nth(self.group) else { self.phase = 3; continue };
                let common = candidate.len().min(owner.len());
                let order = if self.offset < common {
                    let order = candidate.as_bytes()[self.offset].cmp(&owner[self.offset]);
                    self.offset += 1;
                    if order.is_eq() && self.offset < common { continue; }
                    if order.is_eq() { candidate.len().cmp(&owner.len()) } else { order }
                } else { candidate.len().cmp(&owner.len()) };
                self.offset = 0;
                match order {
                    std::cmp::Ordering::Less => self.low = self.group + 1,
                    std::cmp::Ordering::Greater => self.high = self.group,
                    std::cmp::Ordering::Equal => self.phase = 2,
                }
            } else {
                let Some((_, relationships)) = package.relationships.groups().nth(self.group) else { self.phase = 3; continue };
                let Some(relationship) = relationships.get(self.relationship) else { self.phase = 3; continue };
                let (candidate, expected) = match selection {
                    RelationshipMatch::Id(id) => (relationship.id.as_bytes(), id.as_bytes()),
                    RelationshipMatch::TypeSuffix(suffix) => {
                        let bytes = relationship.rel_type.as_bytes();
                        let offset = bytes.len().saturating_sub(suffix.len());
                        (&bytes[offset..], suffix.as_bytes())
                    }
                };
                if candidate.len() != expected.len() || (self.offset < expected.len() && candidate[self.offset] != expected[self.offset]) { self.relationship += 1; self.offset = 0; continue; }
                if self.offset < expected.len() { self.offset += 1; }
                if self.offset == expected.len() { self.selected = Some((self.group, self.relationship)); self.phase = 3; }
            }
        }
        (used, self.phase == 3)
    }

    /// 📍️ Borrows the selected relationship target after completion.
    pub fn target<'a>(&self, package: &'a OpcPackage) -> Option<&'a str> {
        let (group, index) = self.selected?;
        package.relationships.groups().nth(group)?.1.get(index).map(|relationship| relationship.target.as_str())
    }
}

/// 📦️ Incremental first-match XML part lookup, including leading-slash normalization.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetPartCursor { skip: usize, index: usize, offset: usize, phase: u8, selected: Option<usize> }

impl WorksheetPartCursor {
    /// ⏭️ Examines at most `maximum_work` path bytes against an unchanged snapshot.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, path: &[u8], maximum_work: usize) -> (usize, bool) {
        let mut used = 0;
        while used < maximum_work && self.phase != 2 {
            used += 1;
            if self.phase == 0 {
                if path.get(self.skip) == Some(&b'/') { self.skip += 1; continue; }
                self.phase = 1;
                continue;
            }
            let Some(part) = snapshot.xml_parts.get(self.index) else { self.phase = 2; break };
            let Some(expected) = path.get(self.skip..) else { self.phase = 2; break };
            if part.path.len() != expected.len() || (self.offset < expected.len() && part.path.as_bytes()[self.offset] != expected[self.offset]) { self.index += 1; self.offset = 0; continue; }
            if self.offset < expected.len() { self.offset += 1; }
            if self.offset == expected.len() { self.selected = Some(self.index); self.phase = 2; }
        }
        (used, self.phase == 2)
    }

    /// 📍️ Returns the selected XML part index after completion.
    pub fn part_index(&self) -> Option<usize> { self.selected }
}

/// 📚️ Resumable selection of the first SpreadsheetML `sheets` child of a workbook.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookSheetsCursor { index: usize, matched: usize, phase: u8, name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, selected: Option<usize>, complete: bool }

impl WorkbookSheetsCursor {
    /// ⏭️ Scans child names and namespace declarations using at most `maximum_work` units.
    pub fn advance(&mut self, root: &XmlNode, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_for(root, "sheets", &SPREADSHEETML_NAMESPACES, maximum_work)
    }

    fn advance_for(&mut self, root: &XmlNode, expected: &str, namespaces: &[&str], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_nth(root, expected, namespaces, 0, maximum_work)
    }

    fn advance_nth(&mut self, root: &XmlNode, expected: &str, namespaces: &[&str], nth: usize, maximum_work: usize) -> Result<(usize, bool), &'static str> {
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
}

/// 📄️ Resumable selection of the sheetData child in the worksheet's own namespace.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetDataCursor { child: WorkbookSheetsCursor }

impl WorksheetDataCursor {
    /// ⏭️ Finds sheetData with at most `maximum_work` units of name and namespace work.
    pub fn advance(&mut self, root: &XmlNode, namespace: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if !SPREADSHEETML_NAMESPACES.contains(&namespace) { return Err("invalid worksheet namespace"); }
        self.child.advance_for(root, "sheetData", &[namespace], maximum_work)
    }

    /// 📍️ Returns the matching child index after completion.
    pub fn child_index(&self) -> Option<usize> { self.child.child_index() }
}

/// 🏷️ Resumable selection of a sheet's unqualified name or relationship-qualified ID.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAttributeCursor { relationship_id: bool, index: usize, phase: u8, name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, selected: Option<usize>, complete: bool }

impl WorksheetAttributeCursor {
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

    fn advance_for(&mut self, ancestors: &[&XmlNode], expected: &str, namespaces: &[&str], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        self.advance_for_in(ancestors.len(), |index| ancestors.get(index).copied(), expected, namespaces, maximum_work)
    }

    fn advance_for_in<'a>(&mut self, ancestor_count: usize, ancestor: impl Fn(usize) -> Option<&'a XmlNode>, expected: &str, namespaces: &[&str], maximum_work: usize) -> Result<(usize, bool), &'static str> {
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

    /// 📍️ Borrows the first matching attribute value after completion.
    pub fn value<'a>(&self, sheet: &'a XmlNode) -> Option<&'a str> {
        let XmlNode::Element { attrs, .. } = sheet else { return None };
        attrs.get(self.selected?).map(|attribute| attribute.value.as_str())
    }
}

/// 📄️ Resumable selection of the first named SpreadsheetML sheet.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookSheetCursor { index: usize, phase: u8, offset: usize, name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, attribute: WorksheetAttributeCursor, selected: Option<usize>, complete: bool }

impl WorkbookSheetCursor {
    fn next_sheet(&mut self) {
        self.index += 1; self.phase = 0; self.offset = 0;
        self.name = WorksheetQualifiedNameCursor::default(); self.namespace = WorksheetNamespaceCursor::default(); self.attribute = WorksheetAttributeCursor::new(false);
    }

    /// ⏭️ Resolves sheet element namespaces and compares names within the work grant.
    pub fn advance(&mut self, root: &XmlNode, sheets: &XmlNode, sheet_name: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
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
                if local != "sheet" || !SPREADSHEETML_NAMESPACES.contains(&uri) { self.next_sheet(); continue; }
                self.phase = 2;
            }
            if self.phase == 2 {
                let (work, done) = self.attribute.advance(&ancestors, maximum_work - used)?; used += work;
                if !done { break; }
                if self.attribute.value(sheet).is_none() { self.next_sheet(); continue; }
                self.phase = 3;
            }
            if used == maximum_work { break; }
            let candidate = self.attribute.value(sheet).ok_or("sheet name changed")?;
            used += 1;
            if candidate.len() != sheet_name.len() || (self.offset < sheet_name.len() && candidate.as_bytes()[self.offset] != sheet_name.as_bytes()[self.offset]) { self.next_sheet(); continue; }
            if self.offset < sheet_name.len() { self.offset += 1; }
            if self.offset == sheet_name.len() { self.selected = Some(self.index); self.complete = true; }
        }
        Ok((used, self.complete))
    }

    /// 📍️ Returns the first matching sheet index after completion.
    pub fn child_index(&self) -> Option<usize> { self.selected }
}

fn worksheet_root_matches(root: &XmlNode, namespaces: &[&str], local: &str) -> Result<bool, String> {
    let XmlNode::Element { name, .. } = root else { return Ok(false) };
    let mut name_cursor = WorksheetQualifiedNameCursor::default();
    name_cursor.advance(name, usize::MAX);
    let (prefix, actual) = name_cursor.parts(name).ok_or("invalid qualified name")?;
    let ancestors = [root];
    let mut namespace = WorksheetNamespaceCursor::default();
    namespace.advance(&ancestors, prefix, usize::MAX);
    let uri = match namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err(format!("unbound XML namespace prefix in element {name}")) };
    Ok(actual == local && namespaces.contains(&uri))
}

fn worksheet_xml_part<'a>(snapshot: &'a XlsxSnapshot, path: &str) -> Option<&'a semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart> {
    let mut cursor = WorksheetPartCursor::default();
    cursor.advance(snapshot, path.as_bytes(), usize::MAX);
    snapshot.xml_parts.get(cursor.part_index()?)
}

fn workbook_path(snapshot: &XlsxSnapshot) -> Result<String, String> {
    let mut cursor = WorkbookRelationshipCursor::default();
    cursor.advance(&snapshot.opc, usize::MAX);
    cursor.target(&snapshot.opc).map(|target| resolve_relationship_target("", target)).ok_or_else(|| "missing workbook relationship".into())
}

fn worksheet_path(snapshot: &XlsxSnapshot, sheet_name: &str) -> Result<String, String> {
    let workbook_path = workbook_path(snapshot)?;
    let workbook = worksheet_xml_part(snapshot, &workbook_path).ok_or_else(|| format!("missing workbook part {workbook_path}"))?;
    let root = workbook.document.root.as_ref().ok_or_else(|| format!("workbook part {workbook_path} has no root"))?;
    if !worksheet_root_matches(root, &SPREADSHEETML_NAMESPACES, "workbook")? {
        return Err("workbook root is not a SpreadsheetML workbook element".into());
    }
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let mut sheets_cursor = WorkbookSheetsCursor::default();
    sheets_cursor.advance(root, usize::MAX).map_err(str::to_string)?;
    let node = children.get(sheets_cursor.child_index().ok_or_else(|| "workbook has no SpreadsheetML sheets element".to_string())?).ok_or("workbook sheets child is missing")?;
    let XmlNode::Element { children: sheets, .. } = node else { unreachable!() };
    let mut sheet_cursor = WorkbookSheetCursor::default();
    sheet_cursor.advance(root, node, sheet_name, usize::MAX).map_err(str::to_string)?;
    let sheet = sheets.get(sheet_cursor.child_index().ok_or_else(|| format!("missing worksheet {sheet_name:?}"))?).ok_or("workbook sheet child is missing")?;
    let mut id = WorksheetAttributeCursor::new(true);
    id.advance(&[root, node, sheet], usize::MAX).map_err(str::to_string)?;
    let relationship_id = id.value(sheet).ok_or_else(|| format!("missing worksheet {sheet_name:?}"))?;
    let mut relationship = WorksheetRelationshipCursor::default();
    relationship.advance(&snapshot.opc, workbook_path.as_bytes(), relationship_id, usize::MAX);
    let target = relationship.target(&snapshot.opc).ok_or_else(|| format!("worksheet {sheet_name:?} references unknown relationship {relationship_id}"))?;
    Ok(resolve_relationship_target(&workbook_path, target))
}

fn cell_path(root: &XmlNode, row: u32, column: u32) -> Result<Vec<usize>, String> {
    validate_coordinates(row, column)?;
    let mut path = sheet_data_path(root)?;
    let (sheet_data, scope) = scoped_node_at_path(root, &path)?;
    let XmlNode::Element { name, children, .. } = sheet_data else { unreachable!() };
    let (namespace, _) = expanded_element_name(name, &scope)?;
    for entry in positioned_worksheet_children(children, &scope, &namespace, WorksheetAxis::Rows) {
        let entry = entry?;
        if entry.position != row {
            continue;
        }
        let XmlNode::Element { children, .. } = entry.node else { unreachable!() };
        for cell in positioned_worksheet_children(children, &entry.scope, &namespace, WorksheetAxis::Columns(row)) {
            let cell = cell?;
            if cell.position == column {
                path.extend([entry.index, cell.index]);
                return Ok(path);
            }
        }
    }
    Err(format!("missing cell {}{row}", column_letter(column)))
}

fn sheet_data_path(root: &XmlNode) -> Result<Vec<usize>, String> {
    let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element".into()) };
    let mut name_cursor = WorksheetQualifiedNameCursor::default();
    name_cursor.advance(name, usize::MAX);
    let (prefix, local) = name_cursor.parts(name).ok_or("invalid worksheet name")?;
    let ancestors = [root];
    let mut namespace_cursor = WorksheetNamespaceCursor::default();
    namespace_cursor.advance(&ancestors, prefix, usize::MAX);
    let namespace = match namespace_cursor.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err(format!("unbound XML namespace prefix in element {name}")) };
    if local != "worksheet" || !SPREADSHEETML_NAMESPACES.contains(&namespace) {
        return Err("worksheet root is not a SpreadsheetML worksheet element".into());
    }
    let mut cursor = WorksheetDataCursor::default();
    cursor.advance(root, namespace, usize::MAX).map_err(str::to_string)?;
    cursor.child_index().map(|index| vec![index]).ok_or_else(|| "worksheet has no SpreadsheetML sheetData element".into())
}

/// 🧭️ Confirms that the root exposes the SpreadsheetML sheetData used by individual cell edits.
pub fn validate_cell_edit_worksheet_location(root: &XmlNode, path: &[usize]) -> Result<(), String> {
    (sheet_data_path(root)? == path).then_some(()).ok_or_else(|| "created array group is invalid".into())
}

/// 🚦️ Reports work progress or the storage and budget needed for the next turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetAddressStatus { Progress, NeedBudget(usize), NeedWorkbookBytes(usize), NeedWorksheetBytes(usize), NeedSharedStringBytes(usize), NeedFrames(usize), NeedOutputCapacity(usize), NeedOutputCopy(usize), Complete }

/// 🧮️ Quotes or reports the storage effects of one worksheet address turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorksheetAddressStorage { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize }

fn storage_bytes<T>(buffer: &Vec<T>) -> usize { buffer.capacity() * std::mem::size_of::<T>() }

fn growth<T>(buffer: &Vec<T>, required: usize) -> WorksheetAddressStorage {
    let width = std::mem::size_of::<T>();
    if required <= buffer.capacity() {
        return WorksheetAddressStorage { copy_bytes: required.saturating_sub(buffer.len()) * width, ..Default::default() };
    }
    let bytes = required.saturating_mul(width);
    WorksheetAddressStorage { copy_bytes: bytes, capacity_bytes: bytes, release_bytes: storage_bytes(buffer) }
}

fn reserve_scratch<T: Copy + Default>(buffer: &mut Vec<T>, required: usize) -> Result<WorksheetAddressStorage, std::collections::TryReserveError> {
    let mut effects = growth(buffer, required);
    if effects.capacity_bytes != 0 {
        let mut next = Vec::new();
        next.try_reserve_exact(required)?;
        next.extend_from_slice(buffer);
        effects.capacity_bytes = storage_bytes(&next);
        *buffer = next;
    }
    buffer.resize(required.max(buffer.len()), T::default());
    Ok(effects)
}

/// 🔐️ A named worksheet address whose revision was verified against one immutable workbook.
pub struct XlsxWorksheetAuthority {
    snapshot: std::sync::Weak<XlsxSnapshot>,
    address: XlsxWorksheetAddress,
    part_index: usize,
}

impl XlsxWorksheetAuthority {
    /// 🔎 Checks the bound workbook without consuming the owned address.
    pub fn matches_snapshot(&self, snapshot: &std::sync::Arc<XlsxSnapshot>) -> bool {
        self.snapshot.as_ptr() == std::sync::Arc::as_ptr(snapshot)
    }

    /// 🧾️ Transfers the address and part position only for the workbook used to build the proof.
    pub fn into_parts(self, snapshot: &std::sync::Arc<XlsxSnapshot>) -> Result<(XlsxWorksheetAddress, usize), &'static str> {
        if !self.matches_snapshot(snapshot) { return Err("worksheet authority has a different snapshot"); }
        Ok((self.address, self.part_index))
    }
}

/// 📦️ Owns all traversal state and buffers while borrowing the same snapshot and sheet name per turn.
#[derive(Debug, Default)]
pub struct WorksheetAddressCursor {
    snapshot: Option<std::sync::Weak<XlsxSnapshot>>,
    duplicate: WorksheetPartCursor,
    identity: worksheet_identity::WorksheetIdentityCursor,
    workbook: Vec<u8>,
    worksheet: Vec<u8>,
    shared_strings: Vec<u8>,
    frames: Vec<RevisionTreeFrame>,
    output: worksheet_output::WorksheetAddressOutput,
    path_check: CanonicalPartPathCursor,
    identity_complete: bool,
    complete: bool,
    closing: bool,
}

impl WorksheetAddressCursor {
    /// 🧷️ Binds every lookup turn to one owning snapshot without retaining the workbook data.
    pub fn for_snapshot(snapshot: &std::sync::Arc<XlsxSnapshot>) -> Self {
        Self { snapshot: Some(std::sync::Arc::downgrade(snapshot)), ..Default::default() }
    }

    fn check_snapshot(&self, snapshot: &XlsxSnapshot) -> Result<(), &'static str> {
        if self.snapshot.as_ref().is_some_and(|owner| !std::ptr::eq(owner.as_ptr(), snapshot)) { return Err("worksheet authority has a different snapshot"); }
        Ok(())
    }

    fn frames_required(&self, n: usize) -> usize {
        if n <= self.frames.capacity() { n } else { n.max(self.frames.capacity().saturating_mul(2)) }
    }

    /// 📏️ Quotes the storage and initialization needed by the last reported demand.
    pub fn storage_demand(&self, demand: WorksheetAddressStatus) -> WorksheetAddressStorage {
        use WorksheetAddressStatus as S;
        match demand {
            S::NeedWorkbookBytes(n) => growth(&self.workbook, n),
            S::NeedWorksheetBytes(n) => growth(&self.worksheet, n),
            S::NeedSharedStringBytes(n) => growth(&self.shared_strings, n),
            S::NeedFrames(n) => growth(&self.frames, self.frames_required(n)),
            S::NeedOutputCapacity(n) => WorksheetAddressStorage { capacity_bytes: self.output.pending_capacity_bytes(n), ..Default::default() },
            _ => WorksheetAddressStorage::default(),
        }
    }

    /// 💾️ Admits a previously reported storage requirement and returns its actual effects.
    pub fn reserve(&mut self, demand: WorksheetAddressStatus) -> Result<WorksheetAddressStorage, &'static str> {
        use WorksheetAddressStatus as S;
        if self.closing { return Err("worksheet address is closing"); }
        let effects = match demand {
            S::NeedWorkbookBytes(n) => reserve_scratch(&mut self.workbook, n),
            S::NeedWorksheetBytes(n) => reserve_scratch(&mut self.worksheet, n),
            S::NeedSharedStringBytes(n) => reserve_scratch(&mut self.shared_strings, n),
            S::NeedFrames(n) => { let required = self.frames_required(n); reserve_scratch(&mut self.frames, required) }
            S::NeedOutputCapacity(n) => {
                let before = self.output.retained_bytes();
                self.output.try_reserve_path(n).map(|()| WorksheetAddressStorage { capacity_bytes: self.output.retained_bytes() - before, ..Default::default() })
            }
            _ => Ok(WorksheetAddressStorage::default()),
        };
        effects.map_err(|_| "worksheet address storage unavailable")
    }

    /// ♻️ Releases one scratch or output buffer per admitted turn.
    pub fn release_storage(&mut self, granted_bytes: usize) -> usize {
        self.closing = true;
        let demand = self.next_release_bytes();
        if demand == 0 || demand > granted_bytes { return 0; }
        if self.workbook.capacity() != 0 { self.workbook = Vec::new(); }
        else if self.worksheet.capacity() != 0 { self.worksheet = Vec::new(); }
        else if self.shared_strings.capacity() != 0 { self.shared_strings = Vec::new(); }
        else if self.frames.capacity() != 0 { self.frames = Vec::new(); }
        else { return self.output.release_next(); }
        demand
    }

    /// 🧷 Releases the weak binding after scratch storage drains and while the strong owner stays live.
    pub fn retire_snapshot_binding(&mut self, snapshot: &std::sync::Arc<XlsxSnapshot>) -> Result<(), &'static str> {
        self.check_snapshot(snapshot)?;
        if self.next_release_bytes() != 0 { return Err("worksheet scratch retirement is incomplete"); }
        self.closing = true;
        self.snapshot = None;
        Ok(())
    }

    /// 📉️ Quotes the allocation freed by the next retirement turn.
    pub fn next_release_bytes(&self) -> usize {
        [storage_bytes(&self.workbook), storage_bytes(&self.worksheet), storage_bytes(&self.shared_strings), storage_bytes(&self.frames)]
            .into_iter().find(|&bytes| bytes != 0).unwrap_or_else(|| self.output.next_release_bytes())
    }

    /// 🔗 Borrows the untouched revision target through the cursor bound to this exact snapshot.
    pub fn revision_target<'a>(&self, snapshot: &'a std::sync::Arc<XlsxSnapshot>) -> Result<Option<worksheet_identity::WorksheetRevisionTarget<'a>>, &'static str> {
        self.check_snapshot(snapshot)?;
        if self.snapshot.is_none() { return Err("worksheet address is not bound to a snapshot"); }
        if self.closing { return Err("worksheet address is closing"); }
        self.identity.unstarted_revision_target(snapshot)
    }

    /// 📦 Keeps the cursor allocation and original source together through the revision return.
    pub async fn into_retained_revision<S: Send + Sync>(
        mut self: Box<Self>,
        source: S,
        project: impl for<'a> Fn(&'a S) -> &'a XlsxSnapshot + Send + Sync,
        turns: &std::sync::Mutex<RevisionPollTurn>,
        current: impl Fn(&S) -> bool + Send + Sync,
    ) -> (Box<Self>, S, Result<(), &'static str>) {
        let (source, result) = self.advance_retained_revision(source, project, turns, current).await;
        (self, source, result)
    }

    /// 🧵 Runs the untouched worksheet revision and resumes the same cursor under a paid handoff.
    pub async fn advance_retained_revision<S: Send + Sync>(
        &mut self,
        source: S,
        project: impl for<'a> Fn(&'a S) -> &'a XlsxSnapshot + Send + Sync,
        turns: &std::sync::Mutex<RevisionPollTurn>,
        current: impl Fn(&S) -> bool + Send + Sync,
    ) -> (S, Result<(), &'static str>) {
        use std::{future::poll_fn, mem::size_of, task::Poll};
        type Startup = Result<(usize, [usize; 1], usize, RevisionHashStream), &'static str>;
        let mut startup: Option<Startup> = None;
        let target = poll_fn(|_| {
            if let Some(target) = startup.take() { return Poll::Ready(target); }
            let mut turn = turns.lock().expect("single worksheet revision driver");
            let (funded, copy, _, _) = turn.take_grants();
            if !funded { return Poll::Pending; }
            turn.copy_required = size_of::<Option<Startup>>();
            if copy < turn.copy_required { return Poll::Pending; }
            startup = Some((|| {
                if turn.cancel || !current(&source) { return Err("worksheet revision source retired"); }
                let snapshot = project(&source);
                self.check_snapshot(snapshot)?;
                if self.snapshot.is_none() || self.closing { return Err("worksheet revision owner unavailable"); }
                let target = self.identity.unstarted_revision_target(snapshot)?.ok_or("worksheet revision is not untouched")?;
                Ok((target.part_index(), target.path(), snapshot as *const XlsxSnapshot as usize, self.identity.revision_seed()))
            })());
            turn.work = 1;
            turn.copied = turn.copy_required;
            Poll::Pending
        }).await;
        let traversed = target.is_ok();
        let (source, revision) = match target {
            Ok((part, path, identity, seed)) => {
                let (source, _, revision) = poll_original_revision_seeded_guarded(source,
                    |source| project(source).xml_parts.get(part)?.document.root.as_ref(),
                    path, seed, turns,
                    |source| project(source) as *const XlsxSnapshot as usize == identity && current(source),
                ).await;
                (source, revision)
            }
            Err(error) => (source, Err(error)),
        };
        let return_copy_bytes = size_of::<(S, Result<(), &'static str>)>() + size_of::<RevisionHashStream>()
            + size_of::<u8>() + 2 * size_of::<bool>() + size_of::<usize>();
        let mut returning = false;
        let result = poll_fn(|_| {
            let mut turn = turns.lock().expect("single worksheet revision driver");
            if !returning {
                if !traversed { turn.take_grants(); }
                returning = true;
                turn.return_copy_bytes = return_copy_bytes;
                return Poll::Pending;
            }
            let (funded, copy, _, _) = turn.take_grants();
            if !funded { return Poll::Pending; }
            turn.copy_required = return_copy_bytes;
            if copy < return_copy_bytes { return Poll::Pending; }
            turn.work = 1;
            turn.copied = return_copy_bytes;
            turn.return_copy_bytes = 0;
            if turn.cancel || !current(&source) || self.check_snapshot(project(&source)).is_err() {
                self.closing = true;
                return Poll::Ready(Err("worksheet revision source retired"));
            }
            let result = revision.and_then(|stream| self.identity.install_retained_revision(stream));
            if result.is_err() { self.closing = true; }
            Poll::Ready(result)
        }).await;
        (source, result)
    }

    /// ⏭️ Advances under separate work and address payload copy grants using unchanged inputs across turns.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, sheet_name: &str, budget: usize, copy_bytes: usize) -> Result<(usize, usize, WorksheetAddressStatus), String> {
        use worksheet_identity::{WorksheetIdentityPaths, WorksheetIdentityStatus as I};
        use worksheet_output::WorksheetAddressOutputStatus as O;
        use WorksheetAddressStatus as S;
        self.check_snapshot(snapshot)?;
        if self.closing { return Err("worksheet address is closing".into()); }
        if self.complete { return Ok((0, 0, S::Complete)); }
        if !self.identity_complete {
            let result = self.identity.advance(snapshot, sheet_name, WorksheetIdentityPaths { workbook: &mut self.workbook, worksheet: &mut self.worksheet, shared_strings: &mut self.shared_strings }, &mut self.frames, budget);
            let (work, status) = result.map_err(|error| match error {
            "workbook part missing" => format!("missing workbook part {}", String::from_utf8_lossy(self.identity.workbook_path(&self.workbook).unwrap_or_default())),
            "workbook root missing" => format!("workbook part {} has no root", String::from_utf8_lossy(self.identity.workbook_path(&self.workbook).unwrap_or_default())),
            "workbook root is not an element" | "invalid workbook root" => "workbook root is not a SpreadsheetML workbook element".into(),
            "workbook sheets missing" => "workbook has no SpreadsheetML sheets element".into(),
            "worksheet missing" | "worksheet relationship ID missing" => format!("missing worksheet {sheet_name:?}"),
            "worksheet relationship missing" => format!("worksheet {sheet_name:?} references unknown relationship {}", self.identity.relationship_id(snapshot).unwrap_or("")),
            "worksheet part missing" => format!("missing worksheet part {}", String::from_utf8_lossy(self.identity.worksheet_path(&self.worksheet).unwrap_or_default())),
            "worksheet root missing" => format!("worksheet part {} has no root", String::from_utf8_lossy(self.identity.worksheet_path(&self.worksheet).unwrap_or_default())),
            "invalid worksheet root" => "worksheet root is not a SpreadsheetML worksheet element".into(),
            "sheetData missing" => "worksheet has no SpreadsheetML sheetData element".into(),
            "unbound workbook namespace" | "unbound worksheet namespace" | "unbound XML namespace prefix in workbook child" | "unbound XML namespace prefix in sheet element" | "unbound XML namespace prefix in shared string child" => format!("unbound XML namespace prefix in element {}", self.identity.error_name(snapshot, false).unwrap_or("")),
            "unbound XML namespace prefix in sheet attribute" | "unbound XML namespace prefix in sheetData attribute" => format!("unbound XML namespace prefix in attribute {}", self.identity.error_name(snapshot, true).unwrap_or("")),
            other => other.to_string(),
        })?;
            return Ok((work, 0, match status {
                I::Progress => S::Progress, I::NeedBudget(n) => S::NeedBudget(n),
                I::NeedWorkbookBytes(n) => S::NeedWorkbookBytes(n), I::NeedWorksheetBytes(n) => S::NeedWorksheetBytes(n),
                I::NeedSharedStringBytes(n) => S::NeedSharedStringBytes(n), I::NeedFrames(n) => S::NeedFrames(n),
                I::Complete => {
                    self.identity_complete = true;
                    if self.snapshot.is_some() {
                        self.duplicate.index = self.identity.worksheet_part_index().ok_or("worksheet part missing")? + 1;
                        self.duplicate.phase = 1;
                    }
                    S::Progress
                },
            }));
        }
        if self.snapshot.is_some() && self.duplicate.phase != 2 {
            let path = self.identity.worksheet_path(&self.worksheet).ok_or("worksheet path missing")?;
            let (work, _) = self.duplicate.advance(snapshot, path, budget);
            if self.duplicate.part_index().is_some() { return Err(format!("duplicate worksheet part {}", String::from_utf8_lossy(path))); }
            return Ok((work, 0, S::Progress));
        }
        if self.snapshot.is_some() && !self.path_check.accepted() {
            if budget == 0 { return Ok((0, 0, S::NeedBudget(1))); }
            let path = self.identity.worksheet_path(&self.worksheet).ok_or("worksheet path missing")?;
            let (work, result) = self.path_check.advance(path, budget);
            if result == Some(false) { return Err("XLSX worksheet address partPath is not canonical".into()); }
            return Ok((work, 0, S::Progress));
        }
        let (work, copied, status) = self.output.advance(&self.identity, snapshot, &self.worksheet, budget, copy_bytes).map_err(str::to_string)?;
        Ok((work, copied, match status {
            O::Progress => S::Progress, O::NeedBudget(n) => S::NeedBudget(n), O::NeedCapacity(n) => S::NeedOutputCapacity(n), O::NeedCopy(n) => S::NeedOutputCopy(n),
            O::Complete => { self.complete = true; S::Complete },
        }))
    }

    /// 🧾️ Transfers the completed address into the caller's ownership.
    pub fn finish(&mut self, snapshot: &XlsxSnapshot) -> Result<XlsxWorksheetAddress, String> {
        self.check_snapshot(snapshot)?;
        if !self.complete || self.closing { return Err("worksheet address output incomplete".into()); }
        self.output.finish(&self.identity, snapshot, &self.worksheet).map_err(str::to_string)
    }

    /// 🛡️ Issues authority for the already hashed worksheet after checking path and part uniqueness.
    pub fn finish_authority(&mut self, snapshot: &std::sync::Arc<XlsxSnapshot>) -> Result<XlsxWorksheetAuthority, String> {
        self.check_snapshot(snapshot)?;
        if !self.complete || self.closing { return Err("worksheet address output incomplete".into()); }
        let source = self.snapshot.as_ref().ok_or("worksheet address cursor has no snapshot authority")?.clone();
        let part_index = self.identity.worksheet_part_index().ok_or("worksheet part missing")?;
        if !self.path_check.accepted() { return Err("XLSX worksheet address partPath is not canonical".into()); }
        let address = self.finish(snapshot)?;
        Ok(XlsxWorksheetAuthority { snapshot: source, address, part_index })
    }
}

pub fn xlsx_worksheet_address(snapshot: &XlsxSnapshot, sheet_name: &str) -> Result<XlsxWorksheetAddress, String> {
    let mut cursor = WorksheetAddressCursor::default();
    loop {
        let (_, _, status) = cursor.advance(snapshot, sheet_name, usize::MAX, usize::MAX)?;
        if status == WorksheetAddressStatus::Complete { return cursor.finish(snapshot); }
        cursor.reserve(status)?;
    }
}

pub fn xlsx_cell_vacancy_address(snapshot: &XlsxSnapshot, sheet_name: &str, row: u32, column: u32) -> Result<XlsxCellVacancyAddress, String> {
    validate_coordinates(row, column)?;
    let worksheet = xlsx_worksheet_address(snapshot, sheet_name)?;
    let part = snapshot.xml_part(&worksheet.part_path).ok_or_else(|| format!("missing worksheet part {}", worksheet.part_path))?;
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", worksheet.part_path))?;
    match cell_path(root, row, column) {
        Ok(_) => return Err(format!("cell {}{} is occupied", column_letter(column), row)),
        Err(error) if error.starts_with("missing cell ") => {}
        Err(error) => return Err(error),
    }
    Ok(XlsxCellVacancyAddress { worksheet, row, column, placement: None })
}

pub fn xlsx_cell_target_revision(snapshot: &XlsxSnapshot, sheet_name: &str, row: u32, column: u32) -> Result<String, String> {
    match xlsx_cell_address(snapshot, sheet_name, row, column) {
        Ok(address) => Ok(address.revision),
        Err(error) if error.starts_with("missing cell ") => xlsx_cell_vacancy_address(snapshot, sheet_name, row, column).map(|address| address.worksheet.revision),
        Err(error) => Err(error),
    }
}

fn worksheet_cell_location<'a>(snapshot: &'a XlsxSnapshot, sheet_name: &str, row: u32, column: u32) -> Result<(String, &'a XmlNode, Vec<usize>), String> {
    let part_path = worksheet_path(snapshot, sheet_name)?;
    let part = snapshot.xml_part(&part_path).ok_or_else(|| format!("missing worksheet part {part_path}"))?;
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {part_path} has no root"))?;
    let node_path = cell_path(root, row, column)?;
    Ok((part_path, root, node_path))
}

/// 📄️ Resolves the worksheet containing an existing cell without constructing its revision address.
pub fn xlsx_worksheet_root_for_cell<'a>(snapshot: &'a XlsxSnapshot, sheet_name: &str, row: u32, column: u32) -> Result<&'a XmlNode, String> {
    let (_, root, node_path) = worksheet_cell_location(snapshot, sheet_name, row, column)?;
    referenced_shared_string(snapshot, root, &node_path)?;
    Ok(root)
}

pub fn xlsx_cell_address(snapshot: &XlsxSnapshot, sheet_name: &str, row: u32, column: u32) -> Result<XlsxCellAddress, String> {
    let (part_path, root, node_path) = worksheet_cell_location(snapshot, sheet_name, row, column)?;
    cell_address_in(snapshot, &part_path, root, node_path)
}

pub fn xlsx_cell_address_at_path(snapshot: &XlsxSnapshot, part_path: &str, node_path: Vec<usize>) -> Result<XlsxCellAddress, String> {
    let part = snapshot.xml_part(part_path).ok_or_else(|| format!("missing worksheet part {part_path}"))?;
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {part_path} has no root"))?;
    cell_address_in(snapshot, part_path, root, node_path)
}

/// 🔮️ The address the cell at `node_path` WOULD carry once worksheet part `part_path` holds `root`: the revision is hashed over `root`
/// itself (and over the shared-string entry `snapshot` holds), so an inverse can name the cell in the state its forward leaves behind.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn cell_address_in(snapshot: &XlsxSnapshot, part_path: &str, root: &XmlNode, node_path: Vec<usize>) -> Result<XlsxCellAddress, String> {
    cell_address_in_view(snapshot, part_path, &MaterializedRevisionView::new(root), node_path)
}

/// 🧩️ Mints the address in a borrowed, effective worksheet tree without owning its nodes.
pub fn cell_address_in_view<V: XmlRevisionView>(snapshot: &XlsxSnapshot, part_path: &str, view: &V, node_path: Vec<usize>) -> Result<XlsxCellAddress, String> {
    let (node, bindings) = scoped_node_at_path_in(view, &node_path)?;
    let XmlNode::Element { name, .. } = node else { return Err("cell address resolved a non-element".into()) };
    let (namespace_uri, local_name) = expanded_element_name(name, &bindings)?;
    let revision = address_revision_in(snapshot, view, &node_path)?;
    Ok(XlsxCellAddress { part_path: part_path.into(), node_path, namespace_uri, local_name, revision })
}

/// 🔭️ Resolves the effective node and in-scope namespaces in a borrowed XML tree.
pub fn scoped_node_at_path_in<'a, V: XmlRevisionView>(view: &'a V, path: &[usize]) -> Result<(&'a XmlNode, Vec<(String, String)>), String> {
    let mut coordinate = view.root();
    let (mut node, mut children) = view.header(coordinate);
    let mut bindings = namespace_scope(&[], node);
    for &index in path {
        let count = children.ok_or_else(|| format!("node path descends through non-element at child {index}"))?;
        coordinate = view.child(coordinate, index).ok_or_else(|| format!("node path child {index} is outside {count} children"))?;
        (node, children) = view.header(coordinate);
        bindings = namespace_scope(&bindings, node);
    }
    Ok((node, bindings))
}

/// 🔮️ The worksheet (`sheetData`) address the node at `node_path` WOULD carry once worksheet part `part_path` holds `root`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn worksheet_address_in(snapshot: &XlsxSnapshot, part_path: &str, root: &XmlNode, node_path: Vec<usize>) -> Result<XlsxWorksheetAddress, String> {
    worksheet_address_in_view(snapshot, part_path, &MaterializedRevisionView::new(root), node_path)
}

/// 🧩️ Mints the sheetData address over the effective worksheet revisions.
pub fn worksheet_address_in_view<V: XmlRevisionView>(snapshot: &XlsxSnapshot, part_path: &str, view: &V, node_path: Vec<usize>) -> Result<XlsxWorksheetAddress, String> {
    let (node, bindings) = scoped_node_at_path_in(view, &node_path)?;
    let (namespace_uri, local_name) = match node {
        XmlNode::Element { name, .. } => expanded_element_name(name, &bindings)?,
        _ => return Err("worksheet address resolved a non-element".into()),
    };
    let revision = address_revision_in(snapshot, view, &node_path)?;
    Ok(XlsxWorksheetAddress { part_path: part_path.into(), node_path, namespace_uri, local_name, revision })
}

pub fn resolve_xlsx_cell_address<'a>(snapshot: &'a XlsxSnapshot, address: &XlsxCellAddress) -> Result<ResolvedXlsxCellAddress<'a>, String> {
    validate_part_path(&address.part_path, "cell")?;
    validate_node_path(&address.node_path, "cell")?;
    validate_revision(&address.revision, "cell")?;
    if address.local_name != "c" || address.namespace_uri.is_empty() {
        return Err("XLSX cell address identity is invalid".into());
    }
    let mut parts = snapshot.xml_parts.iter().enumerate().filter(|(_, part)| part.path == address.part_path);
    let (part_index, part) = parts.next().ok_or_else(|| format!("missing worksheet part {}", address.part_path))?;
    if parts.next().is_some() {
        return Err(format!("duplicate worksheet part {}", address.part_path));
    }
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", address.part_path))?;
    let (node, bindings) = scoped_node_at_path(root, &address.node_path)?;
    let (namespace_uri, local_name) = match node {
        XmlNode::Element { name, .. } => expanded_element_name(name, &bindings)?,
        _ => return Err("cell address resolved a non-element".into()),
    };
    if namespace_uri != address.namespace_uri || local_name != address.local_name || address_revision(snapshot, root, &address.node_path)? != address.revision {
        return Err("XLSX cell address is stale".into());
    }
    Ok(ResolvedXlsxCellAddress { part_index, node })
}

pub fn resolve_xlsx_worksheet_address<'a>(snapshot: &'a XlsxSnapshot, address: &XlsxWorksheetAddress) -> Result<ResolvedXlsxWorksheetAddress<'a>, String> {
    validate_part_path(&address.part_path, "worksheet")?;
    validate_node_path(&address.node_path, "worksheet")?;
    validate_revision(&address.revision, "worksheet")?;
    if address.local_name != "sheetData" || address.namespace_uri.is_empty() {
        return Err("XLSX worksheet address identity is invalid".into());
    }
    let mut parts = snapshot.xml_parts.iter().enumerate().filter(|(_, part)| part.path == address.part_path);
    let (part_index, part) = parts.next().ok_or_else(|| format!("missing worksheet part {}", address.part_path))?;
    if parts.next().is_some() {
        return Err(format!("duplicate worksheet part {}", address.part_path));
    }
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", address.part_path))?;
    let (node, bindings) = scoped_node_at_path(root, &address.node_path)?;
    let (namespace_uri, local_name) = match node {
        XmlNode::Element { name, .. } => expanded_element_name(name, &bindings)?,
        _ => return Err("worksheet address resolved a non-element".into()),
    };
    if namespace_uri != address.namespace_uri || local_name != address.local_name || address_revision(snapshot, root, &address.node_path)? != address.revision {
        return Err("XLSX worksheet address is stale".into());
    }
    Ok(ResolvedXlsxWorksheetAddress { part_index, node })
}

pub fn resolve_xlsx_cell_vacancy_address<'a>(snapshot: &'a XlsxSnapshot, address: &XlsxCellVacancyAddress) -> Result<ResolvedXlsxWorksheetAddress<'a>, String> {
    validate_coordinates(address.row, address.column)?;
    let resolved = resolve_xlsx_worksheet_address(snapshot, &address.worksheet)?;
    let part = &snapshot.xml_parts[resolved.part_index];
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", address.worksheet.part_path))?;
    match cell_path(root, address.row, address.column) {
        Ok(_) => return Err(format!("cell {}{} is no longer vacant", column_letter(address.column), address.row)),
        Err(error) if error.starts_with("missing cell ") => {}
        Err(error) => return Err(error),
    }
    if let Some(placement) = &address.placement {
        validate_node_path(&[placement.index], "cell placement")?;
    }
    Ok(resolved)
}

pub fn addressed_worksheet_mut<'a>(snapshot: &'a mut XlsxSnapshot, address: &XlsxWorksheetAddress) -> Result<&'a mut XmlNode, String> {
    let part_index = resolve_xlsx_worksheet_address(snapshot, address)?.part_index;
    let root = snapshot.xml_parts[part_index].document.root.as_mut().ok_or_else(|| format!("worksheet part {} has no root", address.part_path))?;
    node_mut_at_path(root, &address.node_path).ok_or_else(|| "XLSX worksheet address could not be reopened mutably".into())
}

pub fn addressed_worksheet_scope(snapshot: &XlsxSnapshot, address: &XlsxWorksheetAddress) -> Result<Vec<(String, String)>, String> {
    resolve_xlsx_worksheet_address(snapshot, address)?;
    let part = snapshot.xml_part(&address.part_path).ok_or_else(|| format!("missing worksheet part {}", address.part_path))?;
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", address.part_path))?;
    scoped_node_at_path(root, &address.node_path).map(|(_, bindings)| bindings)
}

pub fn addressed_cell_scope(snapshot: &XlsxSnapshot, address: &XlsxCellAddress) -> Result<Vec<(String, String)>, String> {
    resolve_xlsx_cell_address(snapshot, address)?;
    let part = snapshot.xml_part(&address.part_path).ok_or_else(|| format!("missing worksheet part {}", address.part_path))?;
    let root = part.document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", address.part_path))?;
    scoped_node_at_path(root, &address.node_path).map(|(_, bindings)| bindings)
}

pub fn addressed_cell_mut<'a>(snapshot: &'a mut XlsxSnapshot, address: &XlsxCellAddress) -> Result<&'a mut XmlNode, String> {
    let part_index = resolve_xlsx_cell_address(snapshot, address)?.part_index;
    let root = snapshot.xml_parts[part_index].document.root.as_mut().ok_or_else(|| format!("worksheet part {} has no root", address.part_path))?;
    node_mut_at_path(root, &address.node_path).ok_or_else(|| "XLSX cell address could not be reopened mutably".into())
}

#[cfg(test)]
mod revision_stream_tests {
    use super::*;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};

    #[test]
    fn worksheet_relationship_owner_and_id_resume_by_byte() {
        let mut package = OpcPackage::default();
        package.add_relationship("", "root", REL_TYPE_OFFICE_DOCUMENT, "xl/workbook.xml");
        package.add_relationship("xl/workbook.xml", "rId2", "urn:sheet", "worksheets/sheet2.xml");
        package.add_relationship("xl/workbook.xml", "rId1", "urn:sheet", "worksheets/sheet1.xml");
        package.add_relationship("xl/workbook.xml", "s1", "urn:one/sharedStrings", "first.xml");
        package.add_relationship("xl/workbook.xml", "s2", "urn:two/sharedStrings", "second.xml");
        let mut cursor = WorksheetRelationshipCursor::default();
        assert_eq!(cursor.advance(&package, b"xl/workbook.xml", "rId1", 0), (0, false));
        for _ in 0..4 { assert!(!cursor.advance(&package, b"xl/workbook.xml", "rId1", 1).1); }
        let checkpoint = cursor;
        while !cursor.advance(&package, b"xl/workbook.xml", "rId1", 2).1 {}
        assert_eq!(cursor.target(&package), Some("worksheets/sheet1.xml"));
        let mut resumed = checkpoint;
        while !resumed.advance(&package, b"xl/workbook.xml", "rId1", 1).1 {}
        assert_eq!(resumed.target(&package), cursor.target(&package));
        let mut absent = WorksheetRelationshipCursor::default();
        while !absent.advance(&package, b"xl/workbook.xml", "missing", 3).1 {}
        assert_eq!(absent.target(&package), None);
        let mut table = WorksheetRelationshipCursor::default();
        while !table.advance_type_suffix(&package, b"xl/workbook.xml", "/sharedStrings", 1).1 {}
        assert_eq!(table.target(&package), Some("first.xml"));
    }

    #[test]
    fn worksheet_namespace_and_qualified_name_resume_with_shadowing() {
        use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
        let root = XmlNode::Element { name: "p:workbook".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS.into() }], children: Vec::new() };
        let child = XmlNode::Element { name: "p:sheet".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS_STRICT.into() }], children: Vec::new() };
        let ancestors = [&root, &child];
        let mut name = WorksheetQualifiedNameCursor::default();
        assert_eq!(name.advance("p:sheet", 0), (0, false));
        while !name.advance("p:sheet", 1).1 {}
        assert_eq!(name.parts("p:sheet"), Some(("p", "sheet")));
        let mut namespace = WorksheetNamespaceCursor::default();
        assert_eq!(namespace.advance(&ancestors, "p", 0), (0, false));
        let checkpoint = namespace;
        while !namespace.advance(&ancestors, "p", 1).1 {}
        let expected = namespace_scope(&namespace_scope(&[], &root), &child);
        assert_eq!(namespace.namespace(&ancestors), expected.iter().find(|(prefix, _)| prefix == "p").map(|(_, uri)| uri.as_str()));
        let mut resumed = checkpoint;
        while !resumed.advance(&ancestors, "p", 1).1 {}
        assert_eq!(resumed.namespace(&ancestors), namespace.namespace(&ancestors));
        assert_eq!(worksheet_root_matches(&root, &SPREADSHEETML_NAMESPACES, "workbook"), element_matches(&root, &namespace_scope(&[], &root), &SPREADSHEETML_NAMESPACES, "workbook"));
    }

    #[test]
    fn worksheet_data_cursor_uses_the_root_namespace() {
        use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
        let root = XmlNode::Element { name: "p:worksheet".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS.into() }], children: vec![
            XmlNode::Element { name: "p:sheetData".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS_STRICT.into() }], children: Vec::new() },
            XmlNode::Element { name: "p:sheetData".into(), attrs: Vec::new(), children: Vec::new() },
        ] };
        let mut cursor = WorksheetDataCursor::default();
        while !cursor.advance(&root, SML_NS, 1).unwrap().1 {}
        assert_eq!(cursor.child_index(), Some(1));
        assert_eq!(sheet_data_path(&root).unwrap(), vec![1]);
    }

    #[test]
    fn worksheet_revision_keeps_the_canonical_fnv_stream() {
        let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("Grüße".into()) }] }], shared_strings: Vec::new() };
        let snapshot = build_minimal_xlsx(workbook);
        let address = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
        let root = snapshot.xml_part(&address.part_path).unwrap().document.root.as_ref().unwrap();
        let mut hash = 0xcbf29ce484222325u64;
        let old = |hash: &mut u64, bytes: &[u8]| { for byte in bytes { *hash ^= u64::from(*byte); *hash = hash.wrapping_mul(0x100000001b3); } };
        fn legacy(hash: &mut u64, node: &XmlNode, deep: bool, old: &impl Fn(&mut u64, &[u8])) {
            let field = |hash: &mut u64, text: &str| { old(hash, &(text.len() as u64).to_le_bytes()); old(hash, text.as_bytes()); };
            match node {
                XmlNode::Element { name, attrs, children } => { old(hash, &[0]); field(hash, name); old(hash, &(attrs.len() as u64).to_le_bytes()); for attr in attrs { field(hash, &attr.name); field(hash, &attr.value); } old(hash, &(children.len() as u64).to_le_bytes()); if deep { for child in children { legacy(hash, child, true, old); } } }
                XmlNode::Text { text } | XmlNode::CData { text } | XmlNode::Comment { text } => field(hash, text),
                XmlNode::ProcessingInstruction { target, data } => { field(hash, target); field(hash, data); }
            }
        }
        let mut node = root;
        for &index in &address.node_path {
            let XmlNode::Element { children, .. } = node else { panic!("expected element") };
            legacy(&mut hash, node, false, &old);
            old(&mut hash, &(index as u64).to_le_bytes());
            for child in children { legacy(&mut hash, child, false, &old); }
            node = &children[index];
        }
        legacy(&mut hash, node, true, &old);
        assert_eq!(address.revision, format!("{hash:016x}"));
        let mut cursor = RevisionAddressCursor::default();
        let mut stream = RevisionHashStream::default();
        let mut frames = vec![RevisionTreeFrame::default()];
        let mut budget = 1;
        let mut turns = 0;
        loop {
            let (work, status) = cursor.advance(&mut stream, root, &address.node_path, &mut frames, budget).unwrap();
            assert!(work <= budget);
            turns += 1;
            match status {
                RevisionTreeStatus::Complete => break,
                RevisionTreeStatus::Progress => {},
                RevisionTreeStatus::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
                RevisionTreeStatus::NeedBudget(required) => budget = required,
            }
            assert!(turns < 10000);
        }
        assert_eq!(stream.revision(), address.revision);
        use worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityPaths, WorksheetIdentityStatus};
        let mut identity = WorksheetIdentityCursor::default();
        let (mut workbook_path, mut worksheet_path, mut shared_path) = (Vec::new(), Vec::new(), Vec::new());
        let mut path_buffers = 0;
        let mut saw_revision_target = false;
        assert!(identity.revision_target(&snapshot).unwrap().is_none());
        let mut frames = vec![RevisionTreeFrame::default()];
        let mut budget = 1;
        let mut turns = 0;
        assert_eq!(identity.advance(&snapshot, "Sheet1", WorksheetIdentityPaths { workbook: &mut workbook_path, worksheet: &mut worksheet_path, shared_strings: &mut shared_path }, &mut frames, 0), Ok((0, WorksheetIdentityStatus::NeedBudget(1))));
        loop {
            if let Some(target) = identity.revision_target(&snapshot).unwrap() {
                saw_revision_target = true;
                let part = &snapshot.xml_parts[target.part_index()];
                assert_eq!(part.path, address.part_path);
                assert!(std::ptr::eq(target.root(), part.document.root.as_ref().unwrap()));
                assert_eq!(target.path().as_slice(), address.node_path);
            }
            let (work, status) = identity.advance(&snapshot, "Sheet1", WorksheetIdentityPaths { workbook: &mut workbook_path, worksheet: &mut worksheet_path, shared_strings: &mut shared_path }, &mut frames, budget).unwrap();
            assert!(work <= budget);
            if turns == 0 { assert_eq!((work, status), (1, WorksheetIdentityStatus::Progress)); }
            turns += 1;
            match status {
                WorksheetIdentityStatus::Complete => break,
                WorksheetIdentityStatus::Progress => {},
                WorksheetIdentityStatus::NeedBudget(required) => budget = required,
                WorksheetIdentityStatus::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
                WorksheetIdentityStatus::NeedWorkbookBytes(required) => { workbook_path.resize(required, 0); path_buffers += 1; }
                WorksheetIdentityStatus::NeedWorksheetBytes(required) => { worksheet_path.resize(required, 0); path_buffers += 1; }
                WorksheetIdentityStatus::NeedSharedStringBytes(_) => panic!("ordinary sheetData has no shared string"),
            }
            assert!(turns < 10000);
        }
        assert!(saw_revision_target && identity.revision_target(&snapshot).unwrap().is_none());
        assert_eq!(path_buffers, 2);
        assert_eq!(identity.worksheet_path(&worksheet_path), Some(address.part_path.as_bytes()));
        assert_eq!(identity.sheet_data_index(), address.node_path.first().copied());
        assert_eq!(identity.worksheet_namespace(&snapshot), Some(address.namespace_uri.as_str()));
        assert_eq!(identity.shared_string_index(), None);
        assert_eq!(identity.revision().unwrap().revision(), address.revision);
    }

    #[test]
    fn worksheet_root_lookup_matches_named_cell_address() {
        use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
        let sheet = XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] };
        let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![sheet], shared_strings: vec!["retained".into()] });
        let address = xlsx_cell_address(&snapshot, "Sheet1", 1, 0).unwrap();
        let root = snapshot.xml_part(&address.part_path).unwrap().document.root.as_ref().unwrap();
        assert!(std::ptr::eq(xlsx_worksheet_root_for_cell(&snapshot, "Sheet1", 1, 0).unwrap(), root));
        let root = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { attrs, .. } = node_mut_at_path(root, &address.node_path).unwrap() else { unreachable!() };
        attrs.insert(0, XmlAttr { name: "bad:t".into(), value: "s".into() });
        for (sheet, row, column) in [("Sheet1", 1, 0), ("Sheet1", 1, 1), ("sheet1", 1, 0), ("Sheet1", 0, 0)] {
            assert_eq!(xlsx_worksheet_root_for_cell(&snapshot, sheet, row, column).unwrap_err(), xlsx_cell_address(&snapshot, sheet, row, column).unwrap_err());
        }
    }

    #[test]
    fn worksheet_address_retains_malformed_attribute_and_shared_string_semantics() {
        use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
        let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] }], shared_strings: vec!["retained".into()] };
        let mut snapshot = build_minimal_xlsx(workbook);
        let original = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
        let part = snapshot.xml_part_mut(&original.part_path).unwrap();
        let root = part.document.root.as_mut().unwrap();
        let XmlNode::Element { attrs, children, .. } = node_mut_at_path(root, &original.node_path).unwrap() else { unreachable!() };
        attrs.push(XmlAttr { name: "xmlns:foreign".into(), value: "urn:foreign".into() });
        attrs.push(XmlAttr { name: "foreign:t".into(), value: "other".into() });
        attrs.push(XmlAttr { name: "t".into(), value: "s".into() });
        attrs.push(XmlAttr { name: "ignored:later".into(), value: "x".into() });
        children.push(XmlNode::Element { name: "v".into(), attrs: Vec::new(), children: vec![XmlNode::Text { text: "3".into() }] });
        children.push(XmlNode::Element {
            name: "v".into(),
            attrs: Vec::new(),
            children: vec![
                XmlNode::Text { text: " +".into() },
                XmlNode::Comment { text: "ignored".into() },
                XmlNode::Text { text: "0\u{2003}".into() },
            ],
        });
        children.push(XmlNode::Element { name: "foreign:v".into(), attrs: Vec::new(), children: vec![XmlNode::Text { text: "1".into() }] });
        let root = snapshot.xml_part(&original.part_path).unwrap().document.root.as_ref().unwrap();
        assert!(referenced_shared_string(&snapshot, root, &original.node_path).unwrap().is_some());
        let expected = address_revision(&snapshot, root, &original.node_path).unwrap();
        assert_eq!(xlsx_worksheet_address(&snapshot, "Sheet1").unwrap().revision, expected);
        use worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityPaths, WorksheetIdentityStatus as S};
        let mut cursor = WorksheetIdentityCursor::default();
        let (mut workbook_path, mut worksheet_path, mut shared_path) = (Vec::new(), Vec::new(), Vec::new());
        let mut frames = vec![RevisionTreeFrame::default()];
        let mut budget = 4;
        let mut table_requested = false;
        for _ in 0..10_000 {
            let paths = WorksheetIdentityPaths { workbook: &mut workbook_path, worksheet: &mut worksheet_path, shared_strings: &mut shared_path };
            let (work, status) = cursor.advance(&snapshot, "Sheet1", paths, &mut frames, budget).unwrap();
            assert!(work <= budget);
            match status {
                S::Complete => break,
                S::Progress => {},
                S::NeedBudget(required) => budget = required,
                S::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
                S::NeedWorkbookBytes(required) => workbook_path.resize(required, 0),
                S::NeedWorksheetBytes(required) => worksheet_path.resize(required, 0),
                S::NeedSharedStringBytes(required) => {
                    table_requested = true;
                    shared_path.resize(required, 0);
                }
            }
        }
        assert!(table_requested);
        assert_eq!(cursor.revision().unwrap().revision(), expected);
        let part = snapshot.xml_part_mut(&original.part_path).unwrap();
        let root = part.document.root.as_mut().unwrap();
        let XmlNode::Element { attrs, .. } = node_mut_at_path(root, &original.node_path).unwrap() else { unreachable!() };
        attrs.insert(0, XmlAttr { name: "missing:flag".into(), value: "x".into() });
        assert!(xlsx_worksheet_address(&snapshot, "Sheet1").unwrap_err().contains("unbound XML namespace prefix in attribute missing:flag"));
    }
}
