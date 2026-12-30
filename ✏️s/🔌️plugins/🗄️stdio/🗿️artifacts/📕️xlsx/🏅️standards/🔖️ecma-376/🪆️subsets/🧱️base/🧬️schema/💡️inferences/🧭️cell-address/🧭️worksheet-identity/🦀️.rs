//! 🧭️ Resumable worksheet identity from package relationships to a revision-bound sheetData node.

use super::*;
use super::shared_string_index::SharedStringIndexCursor;
use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;

/// 🚦️ Reports progress and storage requirements for worksheet identity lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetIdentityStatus { Progress, NeedBudget(usize), NeedFrames(usize), NeedWorkbookBytes(usize), NeedWorksheetBytes(usize), NeedSharedStringBytes(usize), Complete }

/// 💾️ Storage for the three relationship paths during worksheet identity lookup.
pub struct WorksheetIdentityPaths<'a> {
    pub workbook: &'a mut [u8],
    pub worksheet: &'a mut [u8],
    pub shared_strings: &'a mut [u8],
}

/// 🎯 Borrows the validated worksheet root and its selected sheetData coordinate.
pub struct WorksheetRevisionTarget<'a> {
    root: &'a XmlNode,
    part_index: usize,
    path: [usize; 1],
}

impl<'a> WorksheetRevisionTarget<'a> {
    /// 📦 Returns the selected XML part in the original snapshot.
    pub fn part_index(&self) -> usize { self.part_index }

    /// 📍 Returns the same descendant coordinate used by canonical revision framing.
    pub fn path(&self) -> [usize; 1] { self.path }

    /// 🌳 Borrows the original worksheet root without copying it.
    pub fn root(&self) -> &'a XmlNode { self.root }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct WorksheetRevisionSelection { part: usize, child: usize, shared: bool }

impl WorksheetRevisionSelection {
    pub(super) fn root(self, snapshot: &XlsxSnapshot) -> Option<&XmlNode> {
        let root = snapshot.xml_parts.get(self.part)?.document.root.as_ref()?;
        if !self.shared { return Some(root); }
        let XmlNode::Element { children, .. } = root else { return None; };
        children.get(self.child)
    }
}

impl AsRef<[usize]> for WorksheetRevisionSelection {
    fn as_ref(&self) -> &[usize] {
        if self.shared { &[] } else { std::slice::from_ref(&self.child) }
    }
}

/// 📍️ Caller-owned checkpoint over an immutable snapshot, relationship buffers and traversal frames.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetIdentityCursor {
    phase: u8,
    dispatch_paid: bool,
    workbook_relationship: WorkbookRelationshipCursor,
    workbook_target: RelationshipTargetCursor,
    workbook_part: WorksheetPartCursor,
    workbook_name: WorksheetQualifiedNameCursor,
    workbook_namespace: WorksheetNamespaceCursor,
    sheets: WorkbookSheetsCursor,
    sheet: WorkbookSheetCursor,
    sheet_id: WorksheetAttributeCursor,
    worksheet_relationship: WorksheetRelationshipCursor,
    worksheet_target: RelationshipTargetCursor,
    worksheet_part: WorksheetPartCursor,
    worksheet_name: WorksheetQualifiedNameCursor,
    worksheet_namespace: WorksheetNamespaceCursor,
    data: WorksheetDataCursor,
    data_type: WorksheetAttributeCursor,
    shared_string: SharedStringIndexCursor,
    shared_entry: RevisionSharedStringEntryCursor,
    revision: RevisionAddressCursor,
    revision_started: bool,
    hash: RevisionHashStream,
}

impl WorksheetIdentityCursor {
    /// ⏭️ Resolves the canonical workbook path without requiring a worksheet name.
    pub fn advance_workbook_path(&mut self, snapshot: &XlsxSnapshot, bytes: &mut [u8], maximum_work: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        if self.phase >= 2 { return Ok((0, WorksheetIdentityStatus::Complete)); }
        let paths = WorksheetIdentityPaths { workbook: bytes, worksheet: &mut [], shared_strings: &mut [] };
        let (work, status) = self.advance(snapshot, "", paths, &mut [], maximum_work)?;
        Ok((work, if self.phase == 2 { WorksheetIdentityStatus::Complete } else { status }))
    }

    /// ⏭️ Resolves the canonical workbook part and its own-namespace sheet list without traversing members.
    pub fn advance_workbook_sheets(&mut self, snapshot: &XlsxSnapshot, bytes: &mut [u8], maximum_work: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        if self.phase >= 6 {
            return self.workbook_sheets_source(snapshot).map(|_| (0, WorksheetIdentityStatus::Complete));
        }
        let paths = WorksheetIdentityPaths { workbook: bytes, worksheet: &mut [], shared_strings: &mut [] };
        let (work, status) = self.advance(snapshot, "", paths, &mut [], maximum_work)?;
        if self.phase == 6 {
            self.workbook_sheets_source(snapshot)?;
            return Ok((work, WorksheetIdentityStatus::Complete));
        }
        Ok((work, status))
    }

    /// 📚 Borrows the validated workbook root, sheet list and namespace from the same immutable snapshot.
    pub fn workbook_sheets_source<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<(&'a XmlNode, &'a XmlNode, &'a str), &'static str> {
        if self.phase < 6 { return Err("workbook sheets unresolved"); }
        let root = self.workbook_root(snapshot)?;
        let namespace = self.workbook_namespace.namespace(&[root]).ok_or("workbook namespace missing")?;
        Ok((root, self.sheets_node(snapshot)?, namespace))
    }

    /// 📍 Returns the physical part and sheets child already resolved by workbook discovery.
    pub fn workbook_sheets_indices(&self) -> Option<(usize, usize)> {
        if self.phase < 6 { return None; }
        Some((self.workbook_part.part_index()?, self.sheets.child_index()?))
    }

    /// 🏷️ Borrows the sheet-list prefix already paid by workbook discovery.
    pub fn workbook_sheets_prefix<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a str, &'static str> {
        let (_, sheets, _) = self.workbook_sheets_source(snapshot)?;
        self.sheets.selected_prefix(sheets).ok_or("missing selected sheets prefix")
    }

    /// 🔎 Resolves and validates the worksheet without computing its revision.
    pub fn advance_worksheet(&mut self, snapshot: &XlsxSnapshot, sheet_name: &str, workbook: &mut [u8], worksheet: &mut [u8], maximum_work: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        if self.phase >= 13 { return Ok((0, WorksheetIdentityStatus::Complete)); }
        let paths = WorksheetIdentityPaths { workbook, worksheet, shared_strings: &mut [] };
        let (work, status) = self.advance(snapshot, sheet_name, paths, &mut [], maximum_work)?;
        Ok((work, if self.phase == 13 { WorksheetIdentityStatus::Complete } else { status }))
    }

    /// 📦 Returns the canonical workbook path from the completed path scratch.
    pub fn workbook_path<'a>(&self, bytes: &'a [u8]) -> Option<&'a [u8]> { bytes.get(self.workbook_target.result_range(bytes.len())?) }
    /// 🔗️ Borrows the resolved worksheet path from the completed worksheet buffer.
    pub fn worksheet_path<'a>(&self, bytes: &'a [u8]) -> Option<&'a [u8]> { bytes.get(self.worksheet_target.result_range(bytes.len())?) }
    /// 🔗️ Borrows the relationship ID used to resolve the validated worksheet.
    pub fn worksheet_relationship_id<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> {
        if self.phase < 13 { return None; }
        self.sheet_id.value(self.sheet_node(snapshot).ok()?)
    }
    /// 🔢 Returns the selected sheet ordinal after workbook discovery.
    pub fn worksheet_ordinal(&self) -> Option<usize> { self.sheet.ordinal() }
    /// 📦️ Returns the selected worksheet part index after lookup.
    pub fn worksheet_part_index(&self) -> Option<usize> { self.worksheet_part.part_index() }
    /// 📍️ Returns the selected sheetData child index after lookup.
    pub fn sheet_data_index(&self) -> Option<usize> { self.data.child_index() }
    /// 🧭️ Borrows the validated worksheet namespace after its root has been resolved.
    pub fn worksheet_namespace<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> {
        let root = self.worksheet_root(snapshot).ok()?;
        self.worksheet_namespace.namespace(&[root])
    }
    /// 🔤️ Returns the shared-string index after validating type and value children.
    pub(super) fn shared_string_index(&self) -> Option<usize> { self.shared_string.index() }
    /// 🔐️ Returns the canonical worksheet hash after traversal and any referenced shared-string suffix.
    pub fn revision(&self) -> Option<RevisionHashStream> { (self.phase == 19).then_some(self.hash) }

    /// 🔎 Projects the resolved revision target while the identity cursor is at its revision phase.
    pub(super) fn revision_target<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<Option<WorksheetRevisionTarget<'a>>, &'static str> {
        if self.phase != 14 { return Ok(None); }
        let part_index = self.worksheet_part_index().ok_or("worksheet part missing")?;
        let root = Self::part_root(snapshot, part_index)?;
        let path = [self.sheet_data_index().ok_or("sheetData missing")?];
        Ok(Some(WorksheetRevisionTarget { root, part_index, path }))
    }

    pub(super) fn unstarted_revision_target<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<Option<WorksheetRevisionTarget<'a>>, &'static str> {
        if self.revision_started { return Ok(None); }
        self.revision_target(snapshot)
    }

    pub(super) fn retained_revision_selection(&self, snapshot: &XlsxSnapshot) -> Result<Option<WorksheetRevisionSelection>, &'static str> {
        if self.phase == 17 {
            return Ok(self.shared_entry.untouched_entry().map(|(part, child)| WorksheetRevisionSelection { part, child, shared: true }));
        }
        Ok(self.unstarted_revision_target(snapshot)?.map(|target| WorksheetRevisionSelection { part: target.part_index, child: target.path[0], shared: false }))
    }

    pub(super) fn revision_seed(&self) -> RevisionHashStream { self.hash }

    pub(super) fn install_retained_revision(&mut self, snapshot: &XlsxSnapshot, selection: WorksheetRevisionSelection, stream: RevisionHashStream) -> Result<(), &'static str> {
        if self.retained_revision_selection(snapshot)? != Some(selection) { return Err("worksheet revision frontier changed"); }
        self.hash = stream;
        self.phase = if selection.shared { 19 } else { 15 };
        self.dispatch_paid = false;
        Ok(())
    }

    fn workbook_root<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        snapshot.xml_parts.get(self.workbook_part.part_index().ok_or("workbook part missing")?).and_then(|part| part.document.root.as_ref()).ok_or("workbook root missing")
    }
    fn sheets_node<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        let XmlNode::Element { children, .. } = self.workbook_root(snapshot)? else { return Err("workbook root is not an element") };
        children.get(self.sheets.child_index().ok_or("workbook sheets missing")?).ok_or("workbook sheets missing")
    }
    fn sheet_node<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        let XmlNode::Element { children, .. } = self.sheets_node(snapshot)? else { return Err("workbook sheets is not an element") };
        children.get(self.sheet.child_index().ok_or("worksheet missing")?).ok_or("worksheet missing")
    }
    fn worksheet_root<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        Self::part_root(snapshot, self.worksheet_part_index().ok_or("worksheet part missing")?)
    }

    fn part_root(snapshot: &XlsxSnapshot, index: usize) -> Result<&XmlNode, &'static str> {
        snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or("worksheet root missing")
    }

    fn sheet_data_node<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a XmlNode, &'static str> {
        let XmlNode::Element { children, .. } = self.worksheet_root(snapshot)? else { return Err("worksheet root is not an element") };
        children.get(self.sheet_data_index().ok_or("sheetData missing")?).ok_or("sheetData missing")
    }

    pub(super) fn relationship_id<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> { self.sheet_id.value(self.sheet_node(snapshot).ok()?) }

    pub(super) fn error_name<'a>(&self, snapshot: &'a XlsxSnapshot, attribute: bool) -> Option<&'a str> {
        if self.phase == 17 && !attribute { return self.shared_entry.offending_name(snapshot); }
        let node = match self.phase {
            4 => self.workbook_root(snapshot).ok()?,
            5 => { let XmlNode::Element { children, .. } = self.workbook_root(snapshot).ok()? else { return None }; children.get(self.sheets.index())? },
            6 => { let XmlNode::Element { children, .. } = self.sheets_node(snapshot).ok()? else { return None }; children.get(self.sheet.index())? },
            7 => self.sheet_node(snapshot).ok()?,
            12 => self.worksheet_root(snapshot).ok()?,
            13 => { let XmlNode::Element { children, .. } = self.worksheet_root(snapshot).ok()? else { return None }; children.get(self.data.child.index())? },
            15 | 16 => self.sheet_data_node(snapshot).ok()?,
            _ => return None,
        };
        let XmlNode::Element { name, attrs, .. } = node else { return None };
        if !attribute { return if self.phase == 16 { self.shared_string.child_name(node) } else { Some(name) }; }
        let index = match self.phase {
            6 => self.sheet.attribute_index(),
            15 => self.data_type.index(),
            _ => self.sheet_id.index(),
        };
        attrs.get(index).map(|item| item.name.as_str())
    }

    /// ⏭️ Advances one bounded stage. Grow a path buffer only on its storage request and retain its contents across turns.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, sheet_name: &str, paths: WorksheetIdentityPaths<'_>, frames: &mut [RevisionTreeFrame], maximum_work: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        use WorksheetIdentityStatus as S;
        if self.phase == 19 { return Ok((0, S::Complete)); }
        if maximum_work == 0 { return Ok((0, S::NeedBudget(1))); }
        let dispatch = usize::from(!self.dispatch_paid);
        if maximum_work == dispatch {
            self.dispatch_paid = true;
            return Ok((dispatch, S::Progress));
        }
        let (work, status) = self.advance_dispatched(snapshot, sheet_name, paths, frames, maximum_work - dispatch)?;
        let waiting = !matches!(status, S::Progress | S::Complete);
        let receipt = if waiting && work == 0 { 0 } else {
            self.dispatch_paid = false;
            work + dispatch
        };
        let status = match status {
            S::NeedBudget(needed) => S::NeedBudget(needed.saturating_add(usize::from(!self.dispatch_paid))),
            other => other,
        };
        Ok((receipt, status))
    }

    fn advance_dispatched(&mut self, snapshot: &XlsxSnapshot, sheet_name: &str, paths: WorksheetIdentityPaths<'_>, frames: &mut [RevisionTreeFrame], budget: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        use WorksheetIdentityStatus as S;
        let WorksheetIdentityPaths { workbook: workbook_bytes, worksheet: worksheet_bytes, shared_strings } = paths;
        macro_rules! step { ($turn:expr, $next:expr) => {{ let (work, done) = $turn; if done { self.phase = $next; } return Ok((work, S::Progress)); }}; }
        match self.phase {
            0 => step!(self.workbook_relationship.advance(&snapshot.opc, budget), 1),
            1 => {
                let target = self.workbook_relationship.target(&snapshot.opc).ok_or("missing workbook relationship")?;
                let required = RelationshipTargetCursor::required_capacity(b"", target);
                if workbook_bytes.len() < required { return Ok((0, S::NeedWorkbookBytes(required))); }
                let mut remaining = budget;
                let done = self.workbook_target.advance(b"", target, workbook_bytes, &mut remaining);
                step!((budget - remaining, done), 2)
            }
            2 => {
                let path = self.workbook_path(workbook_bytes).ok_or("workbook path missing")?;
                step!(self.workbook_part.advance(snapshot, path, budget), 3)
            }
            3 => {
                let root = self.workbook_root(snapshot)?;
                let XmlNode::Element { name, .. } = root else { return Err("workbook root is not an element") };
                step!(self.workbook_name.advance(name, budget), 4)
            }
            4 => {
                let root = self.workbook_root(snapshot)?;
                let XmlNode::Element { name, .. } = root else { return Err("workbook root is not an element") };
                let (prefix, local) = self.workbook_name.parts(name).ok_or("workbook name missing")?;
                let ancestors = [root];
                let (work, done) = self.workbook_namespace.advance(&ancestors, prefix, budget);
                if done {
                    let uri = match self.workbook_namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound workbook namespace") };
                    if local != "workbook" || !SPREADSHEETML_NAMESPACES.contains(&uri) { return Err("invalid workbook root"); }
                    self.phase = 5;
                }
                Ok((work, S::Progress))
            }
            5 => {
                let root = self.workbook_root(snapshot)?;
                let namespace = self.workbook_namespace.namespace(&[root]).ok_or("workbook namespace missing")?;
                step!(self.sheets.advance_for(root, "sheets", &[namespace], budget)?, 6)
            }
            6 => { let root = self.workbook_root(snapshot)?; let sheets = self.sheets_node(snapshot)?; step!(self.sheet.advance(root, sheets, sheet_name, budget)?, 7) }
            7 => {
                let root = self.workbook_root(snapshot)?; let sheets = self.sheets_node(snapshot)?; let sheet = self.sheet_node(snapshot)?;
                step!(self.sheet_id.advance_relationship_id(&[root, sheets, sheet], budget)?, 8)
            }
            8 => {
                let sheet = self.sheet_node(snapshot)?;
                let id = self.sheet_id.value(sheet).ok_or("worksheet relationship ID missing")?;
                let path = self.workbook_path(workbook_bytes).ok_or("workbook path missing")?;
                step!(self.worksheet_relationship.advance(&snapshot.opc, path, id, budget), 9)
            }
            9 => {
                let owner = self.workbook_path(workbook_bytes).ok_or("workbook path missing")?;
                let target = self.worksheet_relationship.target(&snapshot.opc).ok_or("worksheet relationship missing")?;
                let required = RelationshipTargetCursor::required_capacity(owner, target);
                if worksheet_bytes.len() < required { return Ok((0, S::NeedWorksheetBytes(required))); }
                let mut remaining = budget;
                let done = self.worksheet_target.advance(owner, target, worksheet_bytes, &mut remaining);
                step!((budget - remaining, done), 10)
            }
            10 => {
                let path = self.worksheet_path(worksheet_bytes).ok_or("worksheet path missing")?;
                step!(self.worksheet_part.advance(snapshot, path, budget), 11)
            }
            11 => {
                let root = self.worksheet_root(snapshot)?;
                let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element") };
                step!(self.worksheet_name.advance(name, budget), 12)
            }
            12 => {
                let root = self.worksheet_root(snapshot)?;
                let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element") };
                let (prefix, local) = self.worksheet_name.parts(name).ok_or("worksheet name missing")?;
                let ancestors = [root];
                let (work, done) = self.worksheet_namespace.advance(&ancestors, prefix, budget);
                if done {
                    let uri = match self.worksheet_namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound worksheet namespace") };
                    if local != "worksheet" || !SPREADSHEETML_NAMESPACES.contains(&uri) { return Err("invalid worksheet root"); }
                    self.phase = 13;
                }
                Ok((work, S::Progress))
            }
            13 => {
                let root = self.worksheet_root(snapshot)?;
                let namespace = self.worksheet_namespace.namespace(&[root]).ok_or("worksheet namespace missing")?;
                step!(self.data.advance(root, namespace, budget)?, 14)
            }
            14 => {
                let target = self.revision_target(snapshot)?.ok_or("worksheet revision target missing")?;
                let receipt = self.revision.advance(&mut self.hash, target.root(), &target.path(), frames, budget);
                self.revision_started |= receipt.as_ref().map_or(true, |(work, _)| *work > 0);
                let (work, status) = receipt?;
                Ok((work, match status { RevisionTreeStatus::Complete => { self.phase = 15; S::Progress }, RevisionTreeStatus::Progress => S::Progress, RevisionTreeStatus::NeedFrames(count) => S::NeedFrames(count), RevisionTreeStatus::NeedBudget(needed) => S::NeedBudget(needed) }))
            }
            15 => {
                let root = self.worksheet_root(snapshot)?;
                let node = self.sheet_data_node(snapshot)?;
                let (work, done) = self.data_type.advance_for(&[root, node], "t", &[""], budget)
                    .map_err(|_| "unbound XML namespace prefix in sheetData attribute")?;
                if !done { return Ok((work, S::Progress)); }
                if self.data_type.value(node) == Some("s") {
                    self.phase = 16;
                    return Ok((work, S::Progress));
                }
                self.phase = 19;
                Ok((work, S::Complete))
            }
            16 => {
                let root = self.worksheet_root(snapshot)?;
                let node = self.sheet_data_node(snapshot)?;
                let (work, done) = self.shared_string.advance(&[root, node], budget)?;
                if !done { return Ok((work, S::Progress)); }
                if self.shared_string_index().is_some() {
                    self.phase = 17;
                    return Ok((work, S::Progress));
                }
                self.phase = 19;
                Ok((work, S::Complete))
            }
            17 => {
                let owner = self.workbook_path(workbook_bytes).ok_or("workbook path missing")?;
                let index = self.shared_string_index().ok_or("shared string index missing")?;
                use RevisionSharedStringEntryStatus as EntryStatus;
                let storage = RevisionSharedStringEntryStorage { path: shared_strings, frames };
                let (work, status) = self.shared_entry.advance(snapshot, owner, index, &mut self.hash, storage, budget)?;
                Ok((work, match status {
                    EntryStatus::Progress => S::Progress,
                    EntryStatus::NeedPathBytes(required) => S::NeedSharedStringBytes(required),
                    EntryStatus::NeedFrames(required) => S::NeedFrames(required),
                    EntryStatus::NeedBudget(needed) => S::NeedBudget(needed),
                    EntryStatus::Complete => { self.phase = 19; S::Complete },
                }))
            }
            _ => Err("invalid worksheet identity cursor"),
        }
    }
}
