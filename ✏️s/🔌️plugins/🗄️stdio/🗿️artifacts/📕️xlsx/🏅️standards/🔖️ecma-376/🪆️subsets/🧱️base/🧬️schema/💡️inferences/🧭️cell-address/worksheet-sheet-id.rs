//! 🆔 Reads the numeric worksheet identities from an authenticated workbook inventory.

use super::{WorkbookSheetNameCursor, WorkbookSheetNameStep, WorksheetAttributeCursor, XmlNode};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::sheet_id::{SheetIdCursor, SheetIdStatus, first_free_sheet_id, record_sheet_id, sheet_id_occupancy_words, sheet_id_search_limit};

/// 🔢 One completed read of a sheet's numeric identity, or a suspended inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookSheetIdStep {
    Pending,
    Id { ordinal: usize, id: Option<u64> },
    Complete,
}

/// 📒 Borrows each sheet entry for the length of one turn and retains only current cursor positions.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookSheetIdCursor {
    names: WorkbookSheetNameCursor,
    attribute: WorksheetAttributeCursor,
    parser: SheetIdCursor,
}

impl WorkbookSheetIdCursor {
    /// ⏭️ Reads at most the granted lexical units against the same immutable workbook and sheet list.
    pub fn advance(&mut self, root: &XmlNode, sheets: &XmlNode, namespace: &str, maximum_work: usize) -> Result<(usize, WorkbookSheetIdStep), &'static str> {
        if maximum_work == 0 { return Ok((0, WorkbookSheetIdStep::Pending)); }
        let (mut used, name) = self.names.advance(root, sheets, namespace, maximum_work)?;
        let ordinal = match name {
            WorkbookSheetNameStep::Pending => return Ok((used, WorkbookSheetIdStep::Pending)),
            WorkbookSheetNameStep::Complete => return Ok((used, WorkbookSheetIdStep::Complete)),
            WorkbookSheetNameStep::Name { ordinal, .. } => ordinal,
        };
        let node = self.names.current_node(sheets).ok_or("worksheet entry changed while reading its sheetId")?;
        let (work, complete) = self.attribute.advance_sheet_id(&[root, sheets, node], maximum_work - used)?;
        used += work;
        if !complete { return Ok((used, WorkbookSheetIdStep::Pending)); }
        let id = if let Some(value) = self.attribute.value(node) {
            let (work, status) = self.parser.advance(value, maximum_work - used);
            used += work;
            match status {
                SheetIdStatus::Pending => return Ok((used, WorkbookSheetIdStep::Pending)),
                SheetIdStatus::Value(id) => Some(id),
                SheetIdStatus::Invalid => return Err("worksheet sheetId is not an unsigned integer"),
            }
        } else {
            None
        };
        if !self.names.consume() { return Err("worksheet entry changed while completing its sheetId"); }
        self.attribute = WorksheetAttributeCursor::default();
        self.parser = SheetIdCursor::default();
        Ok((used, WorkbookSheetIdStep::Id { ordinal, id }))
    }
}

#[derive(Clone, Copy, Debug)]
enum AllocationStage {
    Clear(usize),
    Read,
    Record(u64),
    Find(usize),
    Complete(u32),
}

/// 🗂️ Finds the first unused worksheet ID using only the supplied occupancy workspace.
#[derive(Clone, Copy, Debug)]
pub struct WorkbookSheetIdAllocator {
    inventory: WorkbookSheetIdCursor,
    stage: AllocationStage,
}

impl Default for WorkbookSheetIdAllocator {
    fn default() -> Self {
        Self { inventory: WorkbookSheetIdCursor::default(), stage: AllocationStage::Clear(0) }
    }
}

impl WorkbookSheetIdAllocator {
    /// 📦 Quotes the exact number of words the caller needs to reserve before advancing.
    pub fn required_words(sheets: &XmlNode) -> Result<usize, &'static str> {
        Ok(sheet_id_occupancy_words(Self::search_limit(sheets)?))
    }

    fn search_limit(sheets: &XmlNode) -> Result<u64, &'static str> {
        let XmlNode::Element { children, .. } = sheets else { return Err("workbook sheets is not an element") };
        Ok(sheet_id_search_limit(children.len()))
    }

    /// ⏳ Initializes, fills and scans the same workspace across charged turns on one immutable workbook.
    pub fn advance(&mut self, root: &XmlNode, sheets: &XmlNode, namespace: &str, words: &mut [u64], maximum_work: usize) -> Result<(usize, Option<u32>), &'static str> {
        let limit = Self::search_limit(sheets)?;
        if words.len() != sheet_id_occupancy_words(limit) { return Err("worksheet sheetId workspace has the wrong size"); }
        if let AllocationStage::Complete(id) = self.stage { return Ok((0, Some(id))); }
        let mut used = 0;
        while used < maximum_work {
            self.stage = match self.stage {
                AllocationStage::Clear(index) if index == words.len() => AllocationStage::Read,
                AllocationStage::Clear(index) => {
                    words[index] = 0;
                    used += 1;
                    AllocationStage::Clear(index + 1)
                }
                AllocationStage::Read => {
                    let (work, status) = self.inventory.advance(root, sheets, namespace, maximum_work - used)?;
                    used += work;
                    match status {
                        WorkbookSheetIdStep::Id { id: Some(id), .. } => AllocationStage::Record(id),
                        WorkbookSheetIdStep::Id { id: None, .. } => AllocationStage::Read,
                        WorkbookSheetIdStep::Complete => AllocationStage::Find(0),
                        WorkbookSheetIdStep::Pending => break,
                    }
                }
                AllocationStage::Record(id) => {
                    record_sheet_id(words, id);
                    used += 1;
                    AllocationStage::Read
                }
                AllocationStage::Find(index) => {
                    let word = *words.get(index).ok_or("worksheet sheet IDs are exhausted")?;
                    used += 1;
                    if let Some(id) = first_free_sheet_id(index, word, limit) {
                        self.stage = AllocationStage::Complete(id);
                        return Ok((used, Some(id)));
                    }
                    AllocationStage::Find(index + 1)
                }
                AllocationStage::Complete(id) => return Ok((used, Some(id))),
            };
        }
        Ok((used, None))
    }
}
