//! 🪞️ Funded expansion of the retained upper-triangle full stiffness into the free-by-free symmetric CSR the solver consumes.

use super::*;
use semio_framework_value_persistent::list::PagedListReservationOutcome;
use semio_s_fem_payload_turns::numerical_grant_covers;
use semio_s_fem_sparse::SPARSE_INDEX_SPACE;

const EXPANSION_QUOTE: &[u8] = b"fem.free-expansion-quote";

/// 🔁️ Most in-place units one quoted step runs back to back; each unit is quoted against the same grant, so a denied axis ends the batch.
const EXPANSION_UNITS_PER_STEP: usize = 256;

type Owner<T> = PagedList<T, SPARSE_INDEX_SPACE>;

/// 🪜️ The phases of the funded expansion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreeExpansionStage {
    ReserveCounts,
    InitializeCounts,
    CountEntries,
    ReserveIndptr,
    Indptr,
    ReserveIndices,
    ReserveValues,
    InitializeIndices,
    InitializeValues,
    RewindCounts,
    Fill,
    Complete,
}

impl FreeExpansionStage {
    fn is_in_place(self) -> bool {
        !matches!(self, Self::ReserveCounts | Self::ReserveIndptr | Self::ReserveIndices | Self::ReserveValues | Self::Complete)
    }
}

enum Visit {
    Done,
    RowEnd,
    Entry { value: f64, free_row: Option<usize>, free_col: Option<usize>, depth: usize },
}

/// 🧵️ Retained expansion of the upper-triangle full CSR (`upper`, kept for reaction recovery) into the free-by-free CSR holding both triangles.
/// Free equations keep the order of the full ones, so every free row is its lower part (gathered while earlier rows are walked) followed by its
/// own upper part, both ascending: no sort and no triplet copy is needed, and mirrored entries are bit-identical.
pub struct FreeExpansion {
    pub upper: Option<Csr>,
    pub stage: FreeExpansionStage,
    n: usize,
    row: usize,
    entry: usize,
    cursor: usize,
    counts: Owner<u32>,
    indptr: Owner<u32>,
    indices: Owner<u32>,
    values: Owner<f64>,
    matrix: Option<Csr>,
}

fn depth_of<T>(owner: &Owner<T>, index: usize) -> Result<usize, &'static [u8]> {
    owner.next_get_depth_demand(index).map_err(|_| EXPANSION_QUOTE)
}

fn push_depth_of<T>(owner: &Owner<T>) -> Result<usize, &'static [u8]> {
    owner.next_push_depth_demand().map_err(|_| EXPANSION_QUOTE)
}

fn unit(copy_bytes: usize, depth: usize) -> Result<RetirementDemand, &'static [u8]> {
    Ok(RetirementDemand { copy_bytes: copy_bytes.max(1), depth: depth.max(1), ..Default::default() })
}

fn reserve_quote<T>(owner: &Owner<T>, target: usize) -> Result<RetirementDemand, &'static [u8]> {
    let refused = |_| EXPANSION_QUOTE;
    Ok(RetirementDemand {
        copy_bytes: size_of::<usize>() + owner.next_capacity_copy_byte_demand(target).map_err(refused)?,
        capacity_bytes: owner.next_capacity_allocation_bytes(target).map_err(refused)?.unwrap_or(0),
        release_bytes: 0,
        depth: owner.next_capacity_depth_demand(target).map_err(refused)?.max(1),
    })
}

fn reserve<T>(owner: &mut Owner<T>, target: usize, refusal: &'static [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, &'static [u8]> {
    if owner.capacity() >= target {
        return Ok(true);
    }
    match owner.reserve_capacity_one(target, effect).result { Ok(PagedListReservationOutcome::Ready(progress)) if progress.progressed => Ok(false), _ => Err(refusal) }
}

impl FreeExpansion {
    /// 🏗️ Takes the finished upper-triangle full CSR and expands it into an order-`n` free matrix.
    pub fn new(n: usize, upper: Csr) -> Self {
        Self { upper: Some(upper), stage: FreeExpansionStage::ReserveCounts, n, row: 0, entry: 0, cursor: 0, counts: PagedList::default(), indptr: PagedList::default(), indices: PagedList::default(), values: PagedList::default(), matrix: None }
    }

    /// 📦️ The physical backing the expansion adds beside the retained upper triangle.
    pub fn owned_bytes(&self) -> usize {
        self.counts.allocated_bytes() + self.indptr.allocated_bytes() + self.indices.allocated_bytes() + self.values.allocated_bytes() + self.matrix.as_ref().map_or(0, Csr::allocated_bytes)
    }

    fn begin_walk(&mut self) {
        self.row = 0;
        self.entry = self.upper.as_ref().and_then(|upper| upper.indptr(0)).unwrap_or(0) as usize;
    }

    fn visit(&self, compact: &Owner<Option<usize>>) -> Result<Visit, &'static [u8]> {
        let upper = self.upper.as_ref().ok_or(EXPANSION_QUOTE)?;
        if self.row >= upper.n {
            return Ok(Visit::Done);
        }
        let end = upper.indptr(self.row + 1).ok_or(EXPANSION_QUOTE)? as usize;
        if self.entry >= end {
            return Ok(Visit::RowEnd);
        }
        let col = upper.index(self.entry).ok_or(EXPANSION_QUOTE)? as usize;
        let value = upper.value(self.entry).ok_or(EXPANSION_QUOTE)?;
        let free_row = *compact.get(self.row).ok_or(EXPANSION_QUOTE)?;
        let free_col = *compact.get(col).ok_or(EXPANSION_QUOTE)?;
        let depth = depth_of(&upper.indptr, self.row + 1)? + depth_of(&upper.indices, self.entry)? + depth_of(&upper.vals, self.entry)? + depth_of(compact, self.row)? + depth_of(compact, col)?;
        Ok(Visit::Entry { value, free_row, free_col, depth })
    }

    fn total(&self) -> Result<usize, &'static [u8]> {
        self.indptr.last().copied().map(|total| total as usize).ok_or(EXPANSION_QUOTE)
    }

    /// 💬️ Quotes the item, copy, capacity and depth demand of the next action without changing any owner.
    pub fn next_demands(&self, compact: &Owner<Option<usize>>) -> Result<RetirementDemand, &'static [u8]> {
        match self.stage {
            FreeExpansionStage::ReserveCounts => reserve_quote(&self.counts, self.n),
            FreeExpansionStage::InitializeCounts if self.counts.len() < self.n => unit(size_of::<u32>(), push_depth_of(&self.counts)?),
            FreeExpansionStage::InitializeCounts => unit(size_of::<usize>(), 1),
            FreeExpansionStage::CountEntries | FreeExpansionStage::Fill => match self.visit(compact)? {
                Visit::Done => unit(size_of::<usize>(), 1),
                Visit::RowEnd => unit(size_of::<usize>(), depth_of(&self.upper.as_ref().ok_or(EXPANSION_QUOTE)?.indptr, self.row + 1)?),
                Visit::Entry { free_row, free_col, depth, .. } => {
                    let mut depth = depth;
                    if let (Some(row), Some(col)) = (free_row, free_col) {
                        depth += depth_of(&self.counts, row)? + depth_of(&self.counts, col)?;
                        if self.stage == FreeExpansionStage::Fill {
                            let first = *self.counts.get(row).ok_or(EXPANSION_QUOTE)? as usize;
                            let second = *self.counts.get(col).ok_or(EXPANSION_QUOTE)? as usize;
                            depth += depth_of(&self.indices, first)? + depth_of(&self.values, first)? + depth_of(&self.indices, second)? + depth_of(&self.values, second)?;
                        }
                    }
                    unit(3 * size_of::<u32>() + size_of::<f64>(), depth)
                }
            },
            FreeExpansionStage::ReserveIndptr => reserve_quote(&self.indptr, self.n.checked_add(1).ok_or(EXPANSION_QUOTE)?),
            FreeExpansionStage::Indptr if self.indptr.is_empty() => unit(size_of::<u32>(), push_depth_of(&self.indptr)?),
            FreeExpansionStage::Indptr if self.cursor < self.n => unit(3 * size_of::<u32>(), depth_of(&self.counts, self.cursor)? + depth_of(&self.indptr, self.indptr.len() - 1)? + push_depth_of(&self.indptr)?),
            FreeExpansionStage::Indptr => unit(size_of::<usize>(), 1),
            FreeExpansionStage::ReserveIndices => reserve_quote(&self.indices, self.total()?),
            FreeExpansionStage::ReserveValues => reserve_quote(&self.values, self.total()?),
            FreeExpansionStage::InitializeIndices if self.indices.len() < self.total()? => unit(size_of::<u32>(), push_depth_of(&self.indices)?),
            FreeExpansionStage::InitializeValues if self.values.len() < self.total()? => unit(size_of::<f64>(), push_depth_of(&self.values)?),
            FreeExpansionStage::InitializeIndices | FreeExpansionStage::InitializeValues => unit(size_of::<usize>(), 1),
            FreeExpansionStage::RewindCounts if self.cursor < self.n => unit(2 * size_of::<u32>(), depth_of(&self.indptr, self.cursor)? + depth_of(&self.counts, self.cursor)?),
            FreeExpansionStage::RewindCounts => unit(size_of::<usize>(), 1),
            FreeExpansionStage::Complete => Ok(RetirementDemand::default()),
        }
    }

    fn bump(&mut self, index: usize) -> Result<usize, &'static [u8]> {
        let slot = self.counts.get_mut(index).ok_or(b"fem.free-expansion-row-bound" as &'static [u8])?;
        let previous = *slot;
        *slot = previous.checked_add(1).ok_or(b"fem.free-expansion-row-overflow" as &'static [u8])?;
        Ok(previous as usize)
    }

    fn place(&mut self, row: usize, col: usize, value: f64) -> Result<(), &'static [u8]> {
        let position = self.bump(row)?;
        *self.indices.get_mut(position).ok_or(b"fem.free-expansion-index-bound" as &'static [u8])? = col as u32;
        *self.values.get_mut(position).ok_or(b"fem.free-expansion-value-bound" as &'static [u8])? = value;
        Ok(())
    }

    fn advance(&mut self, compact: &Owner<Option<usize>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(), &'static [u8]> {
        let n = self.n;
        match self.stage {
            FreeExpansionStage::ReserveCounts => {
                if reserve(&mut self.counts, n, b"fem.free-expansion-count-allocation", effect)? { self.stage = FreeExpansionStage::InitializeCounts; }
            }
            FreeExpansionStage::InitializeCounts => {
                if self.counts.len() < n {
                    self.counts.push_reserved(0).map_err(|_| b"fem.free-expansion-count-placement" as &'static [u8])?;
                } else {
                    self.begin_walk();
                    self.stage = FreeExpansionStage::CountEntries;
                }
            }
            FreeExpansionStage::CountEntries => match self.visit(compact)? {
                Visit::Done => self.stage = FreeExpansionStage::ReserveIndptr,
                Visit::RowEnd => self.row += 1,
                Visit::Entry { free_row, free_col, .. } => {
                    if let (Some(row), Some(col)) = (free_row, free_col) {
                        self.bump(row)?;
                        if row != col { self.bump(col)?; }
                    }
                    self.entry += 1;
                }
            },
            FreeExpansionStage::ReserveIndptr => {
                if reserve(&mut self.indptr, n + 1, b"fem.free-expansion-indptr-allocation", effect)? {
                    self.cursor = 0;
                    self.stage = FreeExpansionStage::Indptr;
                }
            }
            FreeExpansionStage::Indptr => {
                if self.indptr.is_empty() {
                    self.indptr.push_reserved(0).map_err(|_| b"fem.free-expansion-indptr-placement" as &'static [u8])?;
                } else if self.cursor < n {
                    let count = *self.counts.get(self.cursor).ok_or(b"fem.free-expansion-row-bound" as &'static [u8])?;
                    let next = self.indptr.last().copied().ok_or(EXPANSION_QUOTE)?.checked_add(count).ok_or(b"fem.free-expansion-indptr-overflow" as &'static [u8])?;
                    self.indptr.push_reserved(next).map_err(|_| b"fem.free-expansion-indptr-placement" as &'static [u8])?;
                    self.cursor += 1;
                } else {
                    self.stage = FreeExpansionStage::ReserveIndices;
                }
            }
            FreeExpansionStage::ReserveIndices => {
                let total = self.total()?;
                if reserve(&mut self.indices, total, b"fem.free-expansion-index-allocation", effect)? { self.stage = FreeExpansionStage::ReserveValues; }
            }
            FreeExpansionStage::ReserveValues => {
                let total = self.total()?;
                if reserve(&mut self.values, total, b"fem.free-expansion-value-allocation", effect)? { self.stage = FreeExpansionStage::InitializeIndices; }
            }
            FreeExpansionStage::InitializeIndices => {
                if self.indices.len() < self.total()? {
                    self.indices.push_reserved(0).map_err(|_| b"fem.free-expansion-index-placement" as &'static [u8])?;
                } else {
                    self.stage = FreeExpansionStage::InitializeValues;
                }
            }
            FreeExpansionStage::InitializeValues => {
                if self.values.len() < self.total()? {
                    self.values.push_reserved(0.0).map_err(|_| b"fem.free-expansion-value-placement" as &'static [u8])?;
                } else {
                    self.cursor = 0;
                    self.stage = FreeExpansionStage::RewindCounts;
                }
            }
            FreeExpansionStage::RewindCounts => {
                if self.cursor < n {
                    let start = *self.indptr.get(self.cursor).ok_or(b"fem.free-expansion-row-bound" as &'static [u8])?;
                    *self.counts.get_mut(self.cursor).ok_or(b"fem.free-expansion-row-bound" as &'static [u8])? = start;
                    self.cursor += 1;
                } else {
                    self.begin_walk();
                    self.stage = FreeExpansionStage::Fill;
                }
            }
            FreeExpansionStage::Fill => match self.visit(compact)? {
                Visit::Done => {
                    self.matrix = Some(Csr::from_paged_parts(n, std::mem::take(&mut self.indptr), std::mem::take(&mut self.indices), std::mem::take(&mut self.values)));
                    self.stage = FreeExpansionStage::Complete;
                }
                Visit::RowEnd => self.row += 1,
                Visit::Entry { value, free_row, free_col, .. } => {
                    if let (Some(row), Some(col)) = (free_row, free_col) {
                        self.place(row, col, value)?;
                        if row != col { self.place(col, row, value)?; }
                    }
                    self.entry += 1;
                }
            },
            FreeExpansionStage::Complete => {}
        }
        Ok(())
    }

    /// 🎟️ Runs the next quoted action only when the effect's grant covers every axis of its quote; a denied axis changes nothing and reports no progress.
    pub fn step_one_in(&mut self, compact: &Owner<Option<usize>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), &'static [u8]> {
        if self.stage == FreeExpansionStage::Complete {
            return Ok((true, RetainedCloneProgress::default()));
        }
        let demand = self.next_demands(compact)?;
        if !numerical_grant_covers(effect.grant(), demand) {
            return Ok((false, RetainedCloneProgress::default()));
        }
        let before = self.owned_bytes();
        let mut copy_bytes = demand.copy_bytes;
        self.advance(compact, effect)?;
        for _ in 1..EXPANSION_UNITS_PER_STEP {
            if self.stage == FreeExpansionStage::Complete || !self.stage.is_in_place() { break; }
            let next = self.next_demands(compact)?;
            if !numerical_grant_covers(effect.grant(), next) { break; }
            copy_bytes = copy_bytes.max(next.copy_bytes);
            self.advance(compact, effect)?;
        }
        Ok((self.stage == FreeExpansionStage::Complete, RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: self.owned_bytes().saturating_sub(before), released_bytes: 0 }))
    }

    /// 🧾️ Quotes the copy of the finished matrix out of this expansion, or `None` before it exists.
    pub fn take_demands(&self) -> Option<RetirementDemand> {
        (self.stage == FreeExpansionStage::Complete && self.matrix.is_some()).then(|| RetirementDemand { copy_bytes: size_of::<Csr>(), depth: 1, ..Default::default() })
    }

    /// 📤️ Transfers the finished free matrix only under a grant that covers its quote.
    pub fn take_complete(&mut self, grant: RetainedCloneGrant) -> Option<(Csr, RetainedCloneProgress)> {
        let demand = self.take_demands()?;
        if !numerical_grant_covers(grant, demand) {
            return None;
        }
        self.matrix.take().map(|matrix| (matrix, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🧹️ Releases one owner item or physical backing per call, the untaken matrix and the retained upper triangle last.
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        for owner in [&mut self.counts, &mut self.indptr, &mut self.indices] {
            match close_paged_owner_step(owner, maximum_bytes) {
                Ok(Some((items, bytes))) => return (false, items, bytes),
                Err(()) => return (false, 0, 0),
                Ok(None) => {}
            }
        }
        match close_paged_owner_step(&mut self.values, maximum_bytes) {
            Ok(Some((items, bytes))) => return (false, items, bytes),
            Err(()) => return (false, 0, 0),
            Ok(None) => {}
        }
        for slot in [&mut self.matrix, &mut self.upper] {
            if let Some(matrix) = slot.as_mut() {
                let step = matrix.close_step(maximum_bytes);
                if !step.0 {
                    return step;
                }
                *slot = None;
                return (false, 1, 0);
            }
        }
        (true, 0, 0)
    }
}
