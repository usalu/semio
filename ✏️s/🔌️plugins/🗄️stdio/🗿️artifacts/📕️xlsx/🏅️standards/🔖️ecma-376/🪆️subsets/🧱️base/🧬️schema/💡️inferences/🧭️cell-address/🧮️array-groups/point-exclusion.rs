//! 📏️ One interval sweep rejects every selected point contained in a worksheet array.

use super::{ArrayGroupCursor, ArrayGroupStatus, OverlapStorage, OverlapStorageEffect, XmlNode};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    XLSX_MAX_COLUMN, XLSX_MAX_ROW, XLSX_NUMERIC_BATCH_MAX_CELLS,
    rectangle_overlap::{OverlapRecordStatus, growth::OverlapGrowth},
};

/// 🧮 Validates array ownership together with the original selected points.
pub struct ArrayPointExclusionCursor {
    groups: ArrayGroupCursor,
    count: usize,
    inserted: usize,
    closing: bool,
}

impl ArrayPointExclusionCursor {
    /// 🌱 Begins an array scan without allocating for points on worksheets with no arrays.
    pub fn new(count: usize) -> Result<Self, &'static str> {
        if !(1..=XLSX_NUMERIC_BATCH_MAX_CELLS).contains(&count) { return Err("invalid worksheet point count"); }
        Ok(Self { groups: ArrayGroupCursor { check_only: true, ..Default::default() }, count, inserted: 0, closing: false })
    }

    /// ⏭ Validates at most the granted work over one unchanged worksheet and indexed point set.
    pub fn advance(&mut self, root: &XmlNode, point: impl FnOnce(usize) -> Option<(u32, u32)>, work: usize) -> Result<(usize, ArrayGroupStatus), &'static str> {
        if self.closing { return Err("worksheet point exclusion is closing"); }
        if self.groups.candidate.is_none() || self.inserted == self.count { return self.groups.advance(root, work); }
        if work < 2 { return Ok((0, ArrayGroupStatus::NeedBudget(2))); }
        let (row, column) = point(self.inserted).ok_or("worksheet point missing")?;
        if !(1..=XLSX_MAX_ROW).contains(&row) || column > XLSX_MAX_COLUMN { return Err("invalid worksheet point"); }
        let (spent, status) = self.groups.overlap.record_step([row, column, row, column], work - 1);
        let status = match status {
            OverlapRecordStatus::Progress => ArrayGroupStatus::Progress,
            OverlapRecordStatus::NeedStorage(demand) => ArrayGroupStatus::NeedStorage(demand),
            OverlapRecordStatus::Inserted => { self.inserted += 1; ArrayGroupStatus::Progress }
            OverlapRecordStatus::Duplicate | OverlapRecordStatus::Mismatch => return Err("invalid or duplicate worksheet point"),
        };
        Ok((spent + 1, status))
    }

    /// 💾 Admits one storage request when the caller can perform cold allocation.
    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> {
        if self.closing { return Err("worksheet point exclusion is closing"); }
        self.groups.reserve(demand)
    }

    /// 🧱 Starts a separately paid backing replacement.
    pub fn select_growth(&self, demand: OverlapStorage) -> Result<OverlapGrowth, ValueError> {
        if self.closing { return Err(ValueError::invariant("worksheet point exclusion is closing")); }
        OverlapGrowth::new(&self.groups.overlap, demand)
    }

    /// 📏 Quotes the next allocation, copy, or release in the pending replacement.
    pub fn growth_demand(&self, growth: &OverlapGrowth) -> Result<RetirementDemand, ValueError> {
        growth.demand(&self.groups.overlap)
    }

    /// 🔄 Performs one original retained backing step.
    pub fn advance_growth(&mut self, growth: &mut OverlapGrowth, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.closing {
            return RetainedWorkOutcome { result: Err(ValueError::invariant("worksheet point exclusion is closing")), work: 0 };
        }
        growth.advance(&mut self.groups.overlap, effect)
    }

    /// 📉 Quotes the next backing release and the fixed state it updates.
    pub fn release_demand(&self) -> RetirementDemand {
        RetirementDemand {
            release_bytes: self.groups.overlap.next_release_bytes(),
            copy_bytes: self.groups.overlap.next_release_copy_bytes() + std::mem::size_of::<bool>(),
            depth: 1, ..Default::default()
        }
    }

    /// ♻️ Releases one admitted backing and closes the cursor to future scanning.
    pub fn release_storage(&mut self, granted: usize) -> usize {
        let released = self.groups.overlap.release_storage(granted);
        self.closing |= released != 0;
        released
    }
}

/// 🔎 Validates all selected points in one worksheet and interval scan.
pub fn validate_array_points(root: &XmlNode, count: usize, point: impl Fn(usize) -> Option<(u32, u32)>) -> Result<(), String> {
    let mut cursor = ArrayPointExclusionCursor::new(count)?;
    loop {
        match cursor.advance(root, &point, usize::MAX)?.1 {
            ArrayGroupStatus::Complete => return Ok(()),
            ArrayGroupStatus::NeedStorage(demand) => { cursor.reserve(demand)?; }
            _ => {}
        }
    }
}
