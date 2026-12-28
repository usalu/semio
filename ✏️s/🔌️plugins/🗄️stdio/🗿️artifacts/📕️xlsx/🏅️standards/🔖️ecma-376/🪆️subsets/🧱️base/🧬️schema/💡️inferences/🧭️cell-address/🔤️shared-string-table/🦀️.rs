//! 🔤️ Bounded selection of a referenced SpreadsheetML shared-string entry.

use super::*;
use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;

/// 🚦️ Reports selection progress or the required relationship-path storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SharedStringTableStatus { Progress, NeedBytes(usize), Complete }

/// 📚️ Selects a shared-string entry from an unchanged snapshot and workbook owner.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SharedStringTableCursor {
    phase: u8,
    relationship: WorksheetRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    entry: WorkbookSheetsCursor,
}

impl SharedStringTableCursor {
    pub(super) fn retarget(&mut self, index: usize) {
        if self.phase != 4 || self.entry.selected.is_some() && self.entry.matched == index { return; }
        if self.part.part_index().is_none() { return; }
        if self.entry.selected.is_some() && index > self.entry.matched {
            self.entry.complete = false;
            self.entry.selected = None;
        } else {
            self.entry = WorkbookSheetsCursor::default();
        }
        self.phase = 3;
    }

    pub(super) fn root<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a XmlNode> {
        snapshot.xml_parts.get(self.part.part_index()?)?.document.root.as_ref()
    }

    /// 📍️ Borrows the selected entry after completion.
    pub(super) fn entry<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a XmlNode> {
        if self.phase != 4 { return None; }
        let XmlNode::Element { children, .. } = self.root(snapshot)? else { return None };
        children.get(self.entry.child_index()?)
    }

    /// 🏷️ Borrows the name of the child whose namespace could not be resolved.
    pub(super) fn offending_name<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> {
        if self.phase != 3 { return None; }
        let XmlNode::Element { children, .. } = self.root(snapshot)? else { return None };
        let XmlNode::Element { name, .. } = children.get(self.entry.index)? else { return None };
        Some(name)
    }

    /// ⏭️ Advances selection within `grant` work units, preserving the caller's path buffer.
    pub(super) fn advance(&mut self, snapshot: &XlsxSnapshot, owner: &[u8], index: usize, buffer: &mut [u8], grant: usize) -> Result<(usize, SharedStringTableStatus), &'static str> {
        use SharedStringTableStatus as S;
        if self.phase == 4 { return Ok((0, S::Complete)); }
        if grant == 0 { return Ok((0, S::Progress)); }
        match self.phase {
            0 => {
                let (work, done) = self.relationship.advance_type_suffix(&snapshot.opc, owner, "/sharedStrings", grant);
                if done { self.phase = if self.relationship.target(&snapshot.opc).is_some() { 1 } else { 4 }; }
                Ok((work, if self.phase == 4 { S::Complete } else { S::Progress }))
            }
            1 => {
                let target = self.relationship.target(&snapshot.opc).ok_or("shared-string relationship missing")?;
                let required = RelationshipTargetCursor::required_capacity(owner, target);
                if buffer.len() < required { return Ok((0, S::NeedBytes(required))); }
                let mut remaining = grant;
                let done = self.target.advance(owner, target, buffer, &mut remaining);
                if done { self.phase = 2; }
                Ok((grant - remaining, S::Progress))
            }
            2 => {
                let path = buffer.get(self.target.result_range(buffer.len()).ok_or("shared-string path missing")?).ok_or("shared-string path missing")?;
                let (work, done) = self.part.advance(snapshot, path, grant);
                if done { self.phase = if matches!(self.root(snapshot), Some(XmlNode::Element { .. })) { 3 } else { 4 }; }
                Ok((work, if self.phase == 4 { S::Complete } else { S::Progress }))
            }
            3 => {
                let root = self.root(snapshot).ok_or("shared-string root missing")?;
                let (work, done) = self.entry.advance_nth(root, "si", &SPREADSHEETML_NAMESPACES, index, grant)?;
                if done { self.phase = 4; }
                Ok((work, if done { S::Complete } else { S::Progress }))
            }
            _ => Err("invalid shared-string table cursor"),
        }
    }
}

/// 🚦️ Reports lookup or recursive hashing progress and required caller-owned resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevisionSharedStringEntryStatus { Progress, NeedPathBytes(usize), NeedFrames(usize), NeedBudget(usize), Complete }

/// 🧰️ Caller-owned relationship-path and recursive traversal storage.
pub struct RevisionSharedStringEntryStorage<'a> { pub path: &'a mut [u8], pub frames: &'a mut [RevisionTreeFrame] }

/// 📚️ Retains shared-string selection and appends the selected entry's canonical hash.
#[derive(Clone, Copy, Debug)]
pub struct RevisionSharedStringEntryCursor { table: SharedStringTableCursor, tree: RevisionTreeCursor, phase: u8 }

impl Default for RevisionSharedStringEntryCursor {
    fn default() -> Self { Self { table: SharedStringTableCursor::default(), tree: RevisionTreeCursor::new(true), phase: 0 } }
}

impl RevisionSharedStringEntryCursor {
    pub(super) fn untouched_entry(&self) -> Option<(usize, usize)> {
        if self.phase != 1 { return None; }
        Some((self.table.part.part_index()?, self.table.entry.child_index()?))
    }

    /// 🏷️ Borrows the child name whose namespace could not be resolved during lookup.
    pub(super) fn offending_name<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> { self.table.offending_name(snapshot) }

    /// ⏭️ Resolves and hashes an unchanged entry using no more than the supplied work grant.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, workbook: &[u8], index: usize, stream: &mut RevisionHashStream, storage: RevisionSharedStringEntryStorage<'_>, grant: usize) -> Result<(usize, RevisionSharedStringEntryStatus), &'static str> {
        use RevisionSharedStringEntryStatus as S;
        let mut used = 0;
        loop {
            match self.phase {
                0 => {
                    if used == grant { return Ok((used, S::Progress)); }
                    let (work, status) = self.table.advance(snapshot, workbook, index, storage.path, grant - used)?;
                    used += work;
                    match status {
                        SharedStringTableStatus::NeedBytes(required) => return Ok((used, S::NeedPathBytes(required))),
                        SharedStringTableStatus::Complete => {
                            if self.table.entry(snapshot).is_none() { self.phase = 2; return Ok((used, S::Complete)); }
                            self.phase = 1;
                            return Ok((used, S::Progress));
                        },
                        SharedStringTableStatus::Progress if work == 0 => return Ok((used, S::Progress)),
                        SharedStringTableStatus::Progress => {},
                    }
                },
                1 | 3 => {
                    let entry = self.table.entry(snapshot).ok_or("shared-string entry changed")?;
                    let receipt = self.tree.advance(stream, entry, storage.frames, grant - used);
                    if receipt.as_ref().map_or(true, |(work, _)| *work != 0) { self.phase = 3; }
                    let (work, status) = receipt?;
                    used += work;
                    return Ok((used, match status {
                        RevisionTreeStatus::Progress => S::Progress,
                        RevisionTreeStatus::NeedFrames(required) => S::NeedFrames(required),
                        RevisionTreeStatus::NeedBudget(required) => S::NeedBudget(required),
                        RevisionTreeStatus::Complete => { self.phase = 2; S::Complete },
                    }));
                },
                2 => return Ok((used, S::Complete)),
                _ => return Err("invalid shared-string entry cursor"),
            }
        }
    }
}
