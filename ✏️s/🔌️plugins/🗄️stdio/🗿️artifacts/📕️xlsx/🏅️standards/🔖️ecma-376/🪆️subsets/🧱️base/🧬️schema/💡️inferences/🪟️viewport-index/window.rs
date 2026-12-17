//! 🔎 Paid lower-bound queries over the physical worksheet index.

use super::{invalid, Index, PhysicalWorksheetIndex};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, retained_clone::{retained_clone_grant_admits, RetainedCloneProgress, RetainedCloneStep}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of, sync::Arc};

/// 📐 Inclusive worksheet bounds with one-based rows and zero-based columns.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysicalWindowBounds {
    pub first_row: u32,
    pub last_row: u32,
    pub first_col: u32,
    pub last_col: u32,
}

/// 📍 First physical cell at one logical coordinate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysicalWindowCell {
    pub row: u32,
    pub col: u32,
    pub path: [usize; 3],
}

/// 🧭 Retains one window's row-major position without borrowing the indexed worksheet.
pub struct PhysicalWindowCursor {
    index: usize,
    source: usize,
    part: usize,
    generation: u64,
    bounds: PhysicalWindowBounds,
    seek: Option<(usize, usize, u128)>,
    rank: usize,
    previous: Option<(u32, u32)>,
    done: bool,
}

impl PhysicalWorksheetIndex {
    fn window_map(&self, source: &Arc<XlsxSnapshot>, generation: u64) -> Result<&Index, ValueError> {
        if !self.matches_source(source, generation) || !self.physical_complete() {
            return Err(invalid("physical window requires the complete current index"));
        }
        self.state.map.as_ref().ok_or_else(|| invalid("physical window index missing"))
    }

    /// 📥 Admits one viewport query on the exact current physical index.
    pub fn begin_window(
        &self, source: &Arc<XlsxSnapshot>, generation: u64, bounds: PhysicalWindowBounds,
        cursor: &mut Option<PhysicalWindowCursor>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let map = self.window_map(source, generation)?;
        if cursor.is_some() || bounds.first_row == 0 || bounds.first_row > bounds.last_row || bounds.first_col > bounds.last_col {
            return Err(invalid("physical window bounds or cursor slot invalid"));
        }
        let demand = PhysicalWindowCursor::birth_demand();
        if !admit(effect, demand)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *cursor = Some(PhysicalWindowCursor {
            index: std::ptr::from_ref(self) as usize,
            source: Arc::as_ptr(source) as usize,
            part: self.state.part,
            generation,
            bounds,
            seek: Some((0, map.len(), key_at(bounds.first_row, bounds.first_col))),
            rank: 0,
            previous: None,
            done: false,
        });
        Ok(paid(demand, false))
    }
}

impl PhysicalWindowCursor {
    /// 📏 Quotes fixed window cursor admission.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📏 Quotes one comparison, physical cell or cursor transition.
    pub fn demand(&self) -> RetirementDemand {
        if self.done { return RetirementDemand::default(); }
        RetirementDemand {
            copy_bytes: size_of::<Option<(usize, usize, u128)>>() + size_of::<usize>()
                + size_of::<Option<(u32, u32)>>() + size_of::<bool>() + size_of::<Option<PhysicalWindowCell>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// ⏭ Performs at most one map probe and returns at most one cell.
    pub fn advance(
        &mut self, index: &PhysicalWorksheetIndex, source: &Arc<XlsxSnapshot>, generation: u64,
        output: &mut Option<PhysicalWindowCell>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let map = index.window_map(source, generation)?;
        if self.index != std::ptr::from_ref(index) as usize || self.source != Arc::as_ptr(source) as usize
            || self.part != index.state.part || self.generation != generation || output.is_some()
        {
            return Err(invalid("physical window cursor source or output changed"));
        }
        if self.done { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.demand();
        if !admit(effect, demand)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if let Some((low, high, key)) = self.seek {
            if low == high {
                self.rank = low;
                self.seek = None;
            } else {
                let middle = low + (high - low) / 2;
                let (found, _) = map.get_index(middle).ok_or_else(|| invalid("physical window search lost its index"))?;
                self.seek = Some(if *found < key { (middle + 1, high, key) } else { (low, middle, key) });
            }
        } else if let Some((key, path)) = map.get_index(self.rank) {
            let row = (*key >> 96) as u32;
            let col = (*key >> 64) as u32;
            self.rank += 1;
            if row > self.bounds.last_row {
                self.done = true;
            } else if col < self.bounds.first_col {
                self.seek = Some((self.rank, map.len(), key_at(row, self.bounds.first_col)));
            } else if col > self.bounds.last_col {
                if row == self.bounds.last_row { self.done = true; }
                else { self.seek = Some((self.rank, map.len(), key_at(row + 1, self.bounds.first_col))); }
            } else if self.previous != Some((row, col)) {
                self.previous = Some((row, col));
                *output = Some(PhysicalWindowCell { row, col, path: *path });
            } else {
                let next_coordinate = (*key & (u128::MAX << 64)) + (1 << 64);
                self.seek = Some((self.rank, map.len(), next_coordinate));
            }
        } else {
            self.done = true;
        }
        Ok(paid(demand, self.done))
    }
}

fn key_at(row: u32, col: u32) -> u128 { (u128::from(row) << 96) | (u128::from(col) << 64) }

fn admit(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(false); }
    effect.performed(1)
}

fn paid(demand: RetirementDemand, complete: bool) -> RetainedCloneStep {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
    if complete { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }
}
