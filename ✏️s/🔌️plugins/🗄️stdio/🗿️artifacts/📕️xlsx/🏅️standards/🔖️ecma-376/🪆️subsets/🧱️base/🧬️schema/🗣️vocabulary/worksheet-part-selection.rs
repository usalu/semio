//! 📚 Chooses a free worksheet package ordinal from a bounded indexed part inventory.

use super::{
    sheet_id::{first_free_ordinal, ordinal_occupancy_words, record_ordinal},
    worksheet_part_ordinal::{STEM_TEXT, SUFFIX_TEXT},
    WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus,
};

#[derive(Clone, Copy, Debug)]
enum Stage {
    Parent(usize),
    Clear(usize),
    Read,
    Record(Option<usize>),
    Find(usize),
    Finished(usize),
}

/// 🔗 A relative worksheet relationship target rendered from an allocated part ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetRelationshipTarget(usize);

impl std::fmt::Display for WorksheetRelationshipTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{STEM_TEXT}{}{SUFFIX_TEXT}", self.0)
    }
}

/// 📦 Records occupied part names and finds the first free file ordinal without copying names.
#[derive(Clone, Copy, Debug)]
pub struct WorksheetPartNameAllocator {
    stage: Stage,
    parent_end: usize,
    index: usize,
    cursor: WorksheetPartOrdinalCursor,
}

impl Default for WorksheetPartNameAllocator {
    fn default() -> Self {
        Self { stage: Stage::Parent(0), parent_end: 0, index: 0, cursor: WorksheetPartOrdinalCursor::default() }
    }
}

impl WorksheetPartNameAllocator {
    /// 📂 Returns the parsed parent prefix length, including its trailing separator.
    pub fn parent_end(&self) -> Option<usize> {
        matches!(self.stage, Stage::Finished(_)).then_some(self.parent_end)
    }

    /// 🧷 Returns the relative target for the selected part without allocating text.
    pub fn relationship_target(&self) -> Option<WorksheetRelationshipTarget> {
        match self.stage {
            Stage::Finished(ordinal) => Some(WorksheetRelationshipTarget(ordinal)),
            _ => None,
        }
    }

    /// 📏 Quotes occupancy storage for the number of names in the original package.
    pub fn required_words(part_count: usize) -> Result<usize, &'static str> {
        Ok(ordinal_occupancy_words(search_limit(part_count)?))
    }

    /// ⏭️ Advances using the same normalized workbook path, original names and exact occupancy workspace.
    pub fn advance<'a>(
        &mut self,
        workbook_path: &[u8],
        part_count: usize,
        mut part_name: impl FnMut(usize) -> Option<&'a str>,
        words: &mut [u64],
        maximum_work: usize,
    ) -> Result<(usize, Option<usize>), &'static str> {
        let limit = search_limit(part_count)?;
        if words.len() != ordinal_occupancy_words(limit) {
            return Err("worksheet part occupancy workspace has the wrong size");
        }
        if let Stage::Finished(ordinal) = self.stage {
            return Ok((0, Some(ordinal)));
        }
        let mut used = 0;
        while used < maximum_work {
            self.stage = match self.stage {
                Stage::Parent(distance) => {
                    let Some(position) = workbook_path.len().checked_sub(distance + 1) else {
                        self.stage = Stage::Clear(0);
                        continue;
                    };
                    used += 1;
                    if workbook_path[position] == b'/' {
                        self.parent_end = position + 1;
                        Stage::Clear(0)
                    } else {
                        Stage::Parent(distance + 1)
                    }
                }
                Stage::Clear(index) if index == words.len() => Stage::Read,
                Stage::Clear(index) => {
                    words[index] = 0;
                    used += 1;
                    Stage::Clear(index + 1)
                }
                Stage::Read if self.index == part_count => Stage::Find(0),
                Stage::Read => {
                    let path = part_name(self.index).ok_or("worksheet package part inventory changed")?;
                    let parent = workbook_path.get(..self.parent_end).ok_or("worksheet workbook path changed")?;
                    let (work, status) = self.cursor.advance(parent, path.as_bytes(), maximum_work - used);
                    used += work;
                    match status {
                        WorksheetPartOrdinalStatus::Pending => break,
                        WorksheetPartOrdinalStatus::Other => Stage::Record(None),
                        WorksheetPartOrdinalStatus::Occupied(ordinal) => Stage::Record(Some(ordinal)),
                    }
                }
                Stage::Record(ordinal) => {
                    if let Some(ordinal) = ordinal {
                        record_ordinal(words, ordinal);
                    }
                    self.index += 1;
                    self.cursor = WorksheetPartOrdinalCursor::default();
                    used += 1;
                    Stage::Read
                }
                Stage::Find(index) => {
                    let word = *words.get(index).ok_or("worksheet part names are exhausted")?;
                    used += 1;
                    if let Some(ordinal) = first_free_ordinal(index, word, limit) {
                        self.stage = Stage::Finished(ordinal);
                        return Ok((used, Some(ordinal)));
                    }
                    Stage::Find(index + 1)
                }
                Stage::Finished(ordinal) => return Ok((used, Some(ordinal))),
            };
        }
        Ok((used, None))
    }
}

fn search_limit(part_count: usize) -> Result<usize, &'static str> {
    part_count.checked_add(1).ok_or("worksheet part inventory capacity overflow")
}

/// 🛡️ Finds a case-equivalent package part without allocating or scanning beyond the grant.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetPartCollisionCursor {
    source: Option<(usize, usize, usize)>,
    index: usize,
    slash_count: usize,
    compared: usize,
    checking: bool,
    occupied: Option<bool>,
}

impl WorksheetPartCollisionCursor {
    /// ⏭ Borrows each XML, opaque or override name from the same package inventory across turns.
    pub fn advance<'a>(
        &mut self,
        part: &str,
        count: usize,
        mut name_at: impl FnMut(usize) -> Option<&'a str>,
        maximum_work: usize,
    ) -> Result<(usize, Option<bool>), &'static str> {
        let source = (part.as_ptr() as usize, part.len(), count);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet part collision source changed");
        }
        if maximum_work == 0 || self.occupied.is_some() {
            return Ok((0, self.occupied));
        }
        self.source = Some(source);
        let expected = part.as_bytes();
        let mut used = 0;
        while used < maximum_work && self.index < count {
            let name = name_at(self.index).ok_or("worksheet package inventory changed")?.as_bytes();
            if !self.checking {
                used += 1;
                if name.get(self.slash_count) == Some(&b'/') {
                    self.slash_count += 1;
                    continue;
                }
                if name.len().checked_sub(self.slash_count) != Some(expected.len()) {
                    self.next_name();
                    continue;
                }
                if expected.is_empty() {
                    self.occupied = Some(true);
                    return Ok((used, self.occupied));
                }
                self.checking = true;
                continue;
            }
            let work = (maximum_work - used).min(expected.len() - self.compared);
            let start = self.slash_count + self.compared;
            let actual = name.get(start..start + work).ok_or("worksheet package name changed")?;
            used += work;
            let end = self.compared + work;
            if !actual.eq_ignore_ascii_case(&expected[self.compared..end]) {
                self.next_name();
                continue;
            }
            self.compared = end;
            if self.compared == expected.len() {
                self.occupied = Some(true);
                return Ok((used, self.occupied));
            }
        }
        if self.index == count {
            self.occupied = Some(false);
        }
        Ok((used, self.occupied))
    }

    fn next_name(&mut self) {
        self.index += 1;
        self.slash_count = 0;
        self.compared = 0;
        self.checking = false;
    }
}
