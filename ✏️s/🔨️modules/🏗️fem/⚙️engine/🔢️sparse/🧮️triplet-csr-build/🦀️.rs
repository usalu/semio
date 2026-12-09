//! 🧮️ Funded triplet to CSR conversion: in-place row bucketing, a sequence-ordered heap sort of every row, duplicate merge and row pointers, one admitted action per call.

use super::*;

const CSR_TRIPLET_QUOTE: &[u8] = b"fem.triplet-csr-quote";

fn n_plus_one(n: usize) -> Result<usize, &'static [u8]> {
    n.checked_add(1).ok_or(CSR_TRIPLET_QUOTE)
}

/// 🔁️ Most in-place units one quoted step runs back to back; each unit is still quoted against the same grant, so a denied axis ends the batch.
const CSR_UNITS_PER_STEP: usize = 256;

/// 🧱️ One element-matrix contribution; its global assembly sequence orders duplicate coordinates so accumulation is deterministic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparseTriplet {
    pub sequence: u64,
    pub row: u32,
    pub col: u32,
    pub value: f64,
}

impl SparseTriplet {
    fn key(&self) -> (u32, u32, u64) {
        (self.row, self.col, self.sequence)
    }
}

/// 🪜️ The phases of the funded triplet to CSR conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsrTripletBuildStage {
    ReserveRows,
    InitializeRows,
    ReserveStarts,
    CountRows,
    StartRows,
    PlaceRows,
    ResetRows,
    SortRows,
    CountUnique,
    ReserveIndices,
    ReserveValues,
    Merge,
    ReleaseEntries,
    ReserveIndptr,
    Indptr,
    Complete,
}

impl CsrTripletBuildStage {
    /// 🔁️ Whether every unit of the phase only reads and writes reserved slots, so one quoted step may batch several units without allocating.
    fn is_in_place(self) -> bool {
        matches!(self, Self::InitializeRows | Self::CountRows | Self::StartRows | Self::PlaceRows | Self::ResetRows | Self::SortRows | Self::CountUnique | Self::Merge | Self::ReleaseEntries | Self::Indptr)
    }
}

/// 🧵️ Retained triplet to CSR conversion. The triplets are first bucketed by row in place (one counting pass, one prefix pass, one cycle-leader
/// placement pass of at most two units per triplet), then every row is heap-sorted on its own by column and assembly sequence, so a unit costs
/// `O(log row length)` instead of `O(log triplets)`; the result is the exact `(row, column, sequence)` order of one global sort. Every placement,
/// comparison and swap, duplicate merge, row count and output entry advances under its own quoted grant, so a denied item, copy, capacity or depth
/// axis leaves the build exactly as it was.
pub struct CsrTripletBuild {
    pub entries: PagedList<SparseTriplet, SPARSE_INDEX_SPACE>,
    pub stage: CsrTripletBuildStage,
    pub sort: HeapSortCursor,
    pub sort_row: usize,
    pub sort_base: usize,
    pub bucket_cursor: usize,
    pub bucket_running: u32,
    pub starts: PagedList<u32, SPARSE_INDEX_SPACE>,
    pub count_cursor: usize,
    pub unique_count: usize,
    pub count_key: Option<(u32, u32)>,
    pub merge_cursor: usize,
    pub row_cursor: usize,
    pub row_counts: PagedList<u32, SPARSE_INDEX_SPACE>,
    pub indptr: PagedList<u32, SPARSE_INDEX_SPACE>,
    pub indices: PagedList<u32, SPARSE_INDEX_SPACE>,
    pub values: PagedList<f64, SPARSE_INDEX_SPACE>,
    pub last_key: Option<(u32, u32)>,
    pub matrix: Option<Csr>,
    pub n: usize,
    pub released_bytes: usize,
}

impl CsrTripletBuild {
    /// 🏗️ Takes ownership of the unsorted triplets of an order-`n` matrix.
    pub fn new(n: usize, entries: PagedList<SparseTriplet, SPARSE_INDEX_SPACE>) -> Self {
        Self {
            entries,
            stage: CsrTripletBuildStage::ReserveRows,
            sort: HeapSortCursor::new(0),
            sort_row: 0,
            sort_base: 0,
            bucket_cursor: 0,
            bucket_running: 0,
            starts: PagedList::default(),
            count_cursor: 0,
            unique_count: 0,
            count_key: None,
            merge_cursor: 0,
            row_cursor: 0,
            row_counts: PagedList::default(),
            indptr: PagedList::default(),
            indices: PagedList::default(),
            values: PagedList::default(),
            last_key: None,
            matrix: None,
            n,
            released_bytes: 0,
        }
    }

    /// 📦️ The physical backing every owner of this build retains, including the finished matrix until it is taken.
    pub fn allocated_bytes(&self) -> usize {
        self.entries.allocated_bytes() + self.row_counts.allocated_bytes() + self.starts.allocated_bytes() + self.indptr.allocated_bytes() + self.indices.allocated_bytes() + self.values.allocated_bytes() + self.matrix.as_ref().map_or(0, Csr::allocated_bytes)
    }

    fn quote_reserve<T>(owner: &PagedList<T, SPARSE_INDEX_SPACE>, target: usize) -> Result<RetirementDemand, &'static [u8]> {
        let refused = |_| CSR_TRIPLET_QUOTE;
        Ok(RetirementDemand {
            copy_bytes: size_of::<usize>() + owner.next_capacity_copy_byte_demand(target).map_err(refused)?,
            capacity_bytes: owner.next_capacity_allocation_bytes(target).map_err(refused)?.unwrap_or(0),
            release_bytes: 0,
            depth: owner.next_capacity_depth_demand(target).map_err(refused)?.max(1),
        })
    }

    fn quote_get<T>(owner: &PagedList<T, SPARSE_INDEX_SPACE>, index: usize) -> Result<usize, &'static [u8]> {
        owner.next_get_depth_demand(index).map_err(|_| CSR_TRIPLET_QUOTE)
    }

    fn quote_push<T>(owner: &PagedList<T, SPARSE_INDEX_SPACE>) -> Result<usize, &'static [u8]> {
        owner.next_push_depth_demand().map_err(|_| CSR_TRIPLET_QUOTE)
    }

    fn quote(copy_bytes: usize, depth: usize) -> Result<RetirementDemand, &'static [u8]> {
        Ok(RetirementDemand { copy_bytes: copy_bytes.max(1), depth: depth.max(1), ..Default::default() })
    }

    /// 💬️ Quotes the item, copy, capacity and depth demand of the next action without changing any owner.
    pub fn next_demands(&self) -> Result<RetirementDemand, &'static [u8]> {
        let entry = size_of::<SparseTriplet>();
        match self.stage {
            CsrTripletBuildStage::ReserveRows => Self::quote_reserve(&self.row_counts, self.n),
            CsrTripletBuildStage::InitializeRows if self.row_counts.len() < self.n => Self::quote(size_of::<u32>(), Self::quote_push(&self.row_counts)?),
            CsrTripletBuildStage::InitializeRows => Self::quote(size_of::<usize>(), 1),
            CsrTripletBuildStage::ReserveStarts => Self::quote_reserve(&self.starts, n_plus_one(self.n)?),
            CsrTripletBuildStage::CountRows => match self.entries.get(self.bucket_cursor) {
                Some(item) => Self::quote(entry + size_of::<usize>(), Self::quote_get(&self.entries, self.bucket_cursor)? + Self::quote_get(&self.row_counts, item.row as usize)?),
                None => Self::quote(size_of::<usize>(), 1),
            },
            CsrTripletBuildStage::StartRows if self.bucket_cursor < self.n => Self::quote(3 * size_of::<u32>(), Self::quote_get(&self.row_counts, self.bucket_cursor)? + Self::quote_push(&self.starts)?),
            CsrTripletBuildStage::StartRows => Self::quote(size_of::<u32>(), Self::quote_push(&self.starts)?),
            CsrTripletBuildStage::PlaceRows if self.bucket_cursor < self.n => {
                let row = self.bucket_cursor;
                let (Some(position), Some(end)) = (self.row_counts.get(row).copied(), self.starts.get(row + 1).copied()) else { return Self::quote(size_of::<usize>(), 1) };
                let placement = match self.entries.get(position as usize) {
                    Some(item) if position < end => {
                        let target = item.row as usize;
                        let slot = self.row_counts.get(target).copied().unwrap_or(0) as usize;
                        Self::quote_get(&self.entries, position as usize)? + if target == row { 0 } else { Self::quote_get(&self.row_counts, target)? + Self::quote_get(&self.entries, slot)? }
                    }
                    _ => 0,
                };
                Self::quote(2 * entry + 3 * size_of::<u32>(), Self::quote_get(&self.row_counts, row)? + Self::quote_get(&self.starts, row + 1)? + placement)
            }
            CsrTripletBuildStage::PlaceRows => Self::quote(size_of::<usize>(), 1),
            CsrTripletBuildStage::ResetRows if self.bucket_cursor < self.n => Self::quote(size_of::<u32>(), Self::quote_get(&self.row_counts, self.bucket_cursor)?),
            CsrTripletBuildStage::ResetRows => Self::quote(size_of::<usize>(), 1),
            CsrTripletBuildStage::SortRows => match self.sort.next() {
                HeapSortWork::Compare { left, right } | HeapSortWork::Swap { left, right } => Self::quote(size_of::<HeapSortCursor>() + 2 * entry, Self::quote_get(&self.entries, self.sort_base + left)? + Self::quote_get(&self.entries, self.sort_base + right)?),
                HeapSortWork::Advance => Self::quote(size_of::<HeapSortCursor>(), 1),
                HeapSortWork::Complete if self.sort_row < self.n => Self::quote(size_of::<HeapSortCursor>() + 2 * size_of::<u32>(), Self::quote_get(&self.starts, self.sort_row)? + Self::quote_get(&self.starts, self.sort_row + 1)?),
                HeapSortWork::Complete => Self::quote(size_of::<usize>(), 1),
            },
            CsrTripletBuildStage::CountUnique if self.count_cursor < self.entries.len() => Self::quote(entry + 2 * size_of::<usize>(), Self::quote_get(&self.entries, self.count_cursor)?),
            CsrTripletBuildStage::CountUnique => Self::quote(size_of::<usize>(), 1),
            CsrTripletBuildStage::ReserveIndices => Self::quote_reserve(&self.indices, self.unique_count),
            CsrTripletBuildStage::ReserveValues => Self::quote_reserve(&self.values, self.unique_count),
            CsrTripletBuildStage::Merge => match self.entries.get(self.merge_cursor) {
                None => Self::quote(size_of::<usize>(), 1),
                Some(item) => {
                    let placement = if self.last_key == Some((item.row, item.col)) {
                        Self::quote_get(&self.values, self.values.len().saturating_sub(1))?
                    } else {
                        Self::quote_push(&self.indices)? + Self::quote_push(&self.values)? + Self::quote_get(&self.row_counts, item.row as usize)?
                    };
                    Self::quote(entry + size_of::<u32>() + size_of::<f64>(), placement + Self::quote_get(&self.entries, self.merge_cursor)?)
                }
            },
            CsrTripletBuildStage::ReleaseEntries if self.entries.is_empty() => Self::quote(size_of::<usize>(), 1),
            CsrTripletBuildStage::ReleaseEntries => paged_owner_retirement_demand(&self.entries).map_err(|_| CSR_TRIPLET_QUOTE),
            CsrTripletBuildStage::ReserveIndptr => {
                let required = self.n.checked_add(1).ok_or(CSR_TRIPLET_QUOTE)?;
                if self.indptr.capacity() < required { Self::quote_reserve(&self.indptr, required) } else { Self::quote(size_of::<u32>(), Self::quote_push(&self.indptr)?) }
            }
            CsrTripletBuildStage::Indptr if self.row_cursor < self.row_counts.len() => Self::quote(3 * size_of::<u32>(), Self::quote_get(&self.row_counts, self.row_cursor)? + Self::quote_get(&self.indptr, self.indptr.len().saturating_sub(1))? + Self::quote_push(&self.indptr)?),
            CsrTripletBuildStage::Indptr => Self::quote(size_of::<Csr>(), 1),
            CsrTripletBuildStage::Complete => Ok(RetirementDemand::default()),
        }
    }

    fn reserve<T>(owner: &mut PagedList<T, SPARSE_INDEX_SPACE>, target: usize, refusal: &'static [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, &'static [u8]> {
        if owner.capacity() >= target {
            return Ok(true);
        }
        match owner.reserve_capacity_one(target, effect).result { Ok(PagedListReservationOutcome::Ready(progress)) if progress.progressed => Ok(false), _ => Err(refusal) }
    }

    fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, &'static [u8]> {
        let n = self.n;
        match self.stage {
            CsrTripletBuildStage::ReserveRows => {
                if Self::reserve(&mut self.row_counts, n, b"fem.triplet-csr-row-allocation", effect)? {
                    self.stage = CsrTripletBuildStage::InitializeRows;
                }
            }
            CsrTripletBuildStage::InitializeRows => {
                if self.row_counts.len() < n {
                    self.row_counts.push_reserved(0).map_err(|_| b"fem.triplet-csr-row-placement" as &'static [u8])?;
                } else {
                    self.stage = CsrTripletBuildStage::ReserveStarts;
                }
            }
            CsrTripletBuildStage::ReserveStarts => {
                if Self::reserve(&mut self.starts, n.checked_add(1).ok_or(b"fem.triplet-csr-starts-overflow" as &'static [u8])?, b"fem.triplet-csr-starts-allocation", effect)? {
                    self.stage = CsrTripletBuildStage::CountRows;
                }
            }
            CsrTripletBuildStage::CountRows => {
                if let Some(item) = self.entries.get(self.bucket_cursor).copied() {
                    let count = self.row_counts.get_mut(item.row as usize).ok_or(b"fem.triplet-csr-row-bound" as &'static [u8])?;
                    *count = count.checked_add(1).ok_or(b"fem.triplet-csr-row-overflow" as &'static [u8])?;
                    self.bucket_cursor += 1;
                } else {
                    self.bucket_cursor = 0;
                    self.stage = CsrTripletBuildStage::StartRows;
                }
            }
            CsrTripletBuildStage::StartRows => {
                self.starts.push_reserved(self.bucket_running).map_err(|_| b"fem.triplet-csr-starts-placement" as &'static [u8])?;
                if let Some(count) = self.row_counts.get_mut(self.bucket_cursor) {
                    let following = self.bucket_running.checked_add(*count).ok_or(b"fem.triplet-csr-row-overflow" as &'static [u8])?;
                    *count = self.bucket_running;
                    self.bucket_running = following;
                    self.bucket_cursor += 1;
                } else {
                    self.bucket_cursor = 0;
                    self.stage = CsrTripletBuildStage::PlaceRows;
                }
            }
            CsrTripletBuildStage::PlaceRows => {
                let row = self.bucket_cursor;
                if row >= n {
                    self.bucket_cursor = 0;
                    self.stage = CsrTripletBuildStage::ResetRows;
                } else {
                    let position = *self.row_counts.get(row).ok_or(b"fem.triplet-csr-row-bound" as &'static [u8])?;
                    let end = *self.starts.get(row + 1).ok_or(b"fem.triplet-csr-starts-bound" as &'static [u8])?;
                    if position >= end {
                        self.bucket_cursor += 1;
                    } else {
                        let target = self.entries.get(position as usize).ok_or(b"fem.triplet-csr-left-entry" as &'static [u8])?.row as usize;
                        if target == row {
                            *self.row_counts.get_mut(row).ok_or(b"fem.triplet-csr-row-bound" as &'static [u8])? += 1;
                        } else {
                            let slot = self.row_counts.get_mut(target).ok_or(b"fem.triplet-csr-row-bound" as &'static [u8])?;
                            let other = *slot as usize;
                            *slot += 1;
                            if other >= self.entries.len() { return Err(b"fem.triplet-csr-sort-bound"); }
                            self.entries.swap(position as usize, other);
                        }
                    }
                }
            }
            CsrTripletBuildStage::ResetRows => {
                if let Some(count) = self.row_counts.get_mut(self.bucket_cursor) {
                    *count = 0;
                    self.bucket_cursor += 1;
                } else {
                    self.bucket_cursor = 0;
                    self.stage = CsrTripletBuildStage::SortRows;
                }
            }
            CsrTripletBuildStage::SortRows => match self.sort.next() {
                HeapSortWork::Complete if self.sort_row >= n => self.stage = CsrTripletBuildStage::CountUnique,
                HeapSortWork::Complete => {
                    let start = *self.starts.get(self.sort_row).ok_or(b"fem.triplet-csr-starts-bound" as &'static [u8])? as usize;
                    let end = *self.starts.get(self.sort_row + 1).ok_or(b"fem.triplet-csr-starts-bound" as &'static [u8])? as usize;
                    self.sort_base = start;
                    self.sort = HeapSortCursor::new(end.saturating_sub(start));
                    self.sort_row += 1;
                }
                HeapSortWork::Compare { left, right } => {
                    let left_key = self.entries.get(self.sort_base + left).ok_or(b"fem.triplet-csr-left-entry" as &'static [u8])?.key();
                    let right_key = self.entries.get(self.sort_base + right).ok_or(b"fem.triplet-csr-right-entry" as &'static [u8])?.key();
                    self.sort.advance(Some(left_key.cmp(&right_key))).map_err(|_| b"fem.triplet-csr-sort" as &'static [u8])?;
                }
                HeapSortWork::Swap { left, right } => {
                    if self.sort_base + left >= self.entries.len() || self.sort_base + right >= self.entries.len() {
                        return Err(b"fem.triplet-csr-sort-bound");
                    }
                    self.entries.swap(self.sort_base + left, self.sort_base + right);
                    self.sort.advance(None).map_err(|_| b"fem.triplet-csr-sort" as &'static [u8])?;
                }
                HeapSortWork::Advance => self.sort.advance(None).map_err(|_| b"fem.triplet-csr-sort" as &'static [u8])?,
            },
            CsrTripletBuildStage::CountUnique => {
                if let Some(item) = self.entries.get(self.count_cursor).copied() {
                    let key = (item.row, item.col);
                    if self.count_key != Some(key) {
                        self.unique_count = self.unique_count.checked_add(1).ok_or(b"fem.triplet-csr-unique-overflow" as &'static [u8])?;
                        self.count_key = Some(key);
                    }
                    self.count_cursor += 1;
                } else {
                    self.stage = CsrTripletBuildStage::ReserveIndices;
                }
            }
            CsrTripletBuildStage::ReserveIndices => {
                if Self::reserve(&mut self.indices, self.unique_count, b"fem.triplet-csr-index-allocation", effect)? {
                    self.stage = CsrTripletBuildStage::ReserveValues;
                }
            }
            CsrTripletBuildStage::ReserveValues => {
                if Self::reserve(&mut self.values, self.unique_count, b"fem.triplet-csr-value-allocation", effect)? {
                    self.stage = CsrTripletBuildStage::Merge;
                }
            }
            CsrTripletBuildStage::Merge => {
                if let Some(item) = self.entries.get(self.merge_cursor).copied() {
                    let key = (item.row, item.col);
                    if self.last_key == Some(key) {
                        let last = self.values.len().checked_sub(1).ok_or(b"fem.triplet-csr-missing-value" as &'static [u8])?;
                        *self.values.get_mut(last).ok_or(b"fem.triplet-csr-missing-value" as &'static [u8])? += item.value;
                    } else {
                        if !self.indices.has_reserved_slot() || !self.values.has_reserved_slot() {
                            return Err(b"fem.triplet-csr-output-capacity");
                        }
                        let count = self.row_counts.get_mut(item.row as usize).ok_or(b"fem.triplet-csr-row-bound" as &'static [u8])?;
                        *count = count.checked_add(1).ok_or(b"fem.triplet-csr-row-overflow" as &'static [u8])?;
                        self.indices.push_reserved(item.col).map_err(|_| b"fem.triplet-csr-index-placement" as &'static [u8])?;
                        self.values.push_reserved(item.value).map_err(|_| b"fem.triplet-csr-value-placement" as &'static [u8])?;
                        self.last_key = Some(key);
                    }
                    self.merge_cursor += 1;
                } else {
                    self.stage = CsrTripletBuildStage::ReleaseEntries;
                }
            }
            CsrTripletBuildStage::ReleaseEntries => {
                let grant = effect.grant();
                let covered = paged_owner_retirement_demand(&self.entries).is_ok_and(|demand| semio_s_fem_payload_turns::numerical_grant_covers(grant, demand));
                if !covered {
                    self.stage = CsrTripletBuildStage::ReserveIndptr;
                } else {
                    match close_paged_owner_step(&mut self.entries, grant.maximum_release_bytes) {
                        Ok(Some((_, bytes))) => self.released_bytes += bytes,
                        Ok(None) => self.stage = CsrTripletBuildStage::ReserveIndptr,
                        Err(()) => return Err(b"fem.triplet-csr-release"),
                    }
                }
            }
            CsrTripletBuildStage::ReserveIndptr => {
                let required = n.checked_add(1).ok_or(b"fem.triplet-csr-indptr-overflow" as &'static [u8])?;
                if Self::reserve(&mut self.indptr, required, b"fem.triplet-csr-indptr-allocation", effect)? {
                    self.indptr.push_reserved(0).map_err(|_| b"fem.triplet-csr-indptr-placement" as &'static [u8])?;
                    self.stage = CsrTripletBuildStage::Indptr;
                }
            }
            CsrTripletBuildStage::Indptr => {
                if let Some(count) = self.row_counts.get(self.row_cursor).copied() {
                    let previous = self.indptr.last().copied().ok_or(b"fem.triplet-csr-indptr-missing" as &'static [u8])?;
                    let next = previous.checked_add(count).ok_or(b"fem.triplet-csr-indptr-overflow" as &'static [u8])?;
                    self.indptr.push_reserved(next).map_err(|_| b"fem.triplet-csr-indptr-placement" as &'static [u8])?;
                    self.row_cursor += 1;
                } else {
                    self.matrix = Some(Csr::from_paged_parts(n, std::mem::take(&mut self.indptr), std::mem::take(&mut self.indices), std::mem::take(&mut self.values)));
                    self.stage = CsrTripletBuildStage::Complete;
                }
            }
            CsrTripletBuildStage::Complete => {}
        }
        Ok(self.stage == CsrTripletBuildStage::Complete)
    }

    /// 🎟️ Runs the next quoted action inside a standalone effect that this grant funds; turns use `step_one_in` with their own effect.
    pub fn step_one_funded(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), &'static [u8]> {
        match AuthoringWallet::new(grant, 64).run(grant, 64, |effect| self.step_one_in(effect)).map_err(|_| &b"fem.triplet-csr-quote"[..])? {
            Some(done) => done.output,
            None => Ok((false, RetainedCloneProgress::default())),
        }
    }

    /// 🎟️ Runs the next quoted action only when the effect's grant covers every axis of its quote; a denied axis changes nothing and reports no progress.
    pub fn step_one_in(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), &'static [u8]> {
        if self.stage == CsrTripletBuildStage::Complete {
            return Ok((true, RetainedCloneProgress::default()));
        }
        let demand = self.next_demands()?;
        if !numerical_grant_covers(effect.grant(), demand) {
            return Ok((false, RetainedCloneProgress::default()));
        }
        let before = self.allocated_bytes();
        let mut copy_bytes = demand.copy_bytes;
        let mut complete = self.advance(effect)?;
        for _ in 1..CSR_UNITS_PER_STEP {
            if complete || !self.stage.is_in_place() || self.stage == CsrTripletBuildStage::ReleaseEntries && self.entries.is_empty() { break; }
            let next = self.next_demands()?;
            if !numerical_grant_covers(effect.grant(), next) { break; }
            copy_bytes = copy_bytes.max(next.copy_bytes);
            complete = self.advance(effect)?;
        }
        Ok((complete, RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: self.allocated_bytes().saturating_sub(before), released_bytes: std::mem::take(&mut self.released_bytes) }))
    }

    /// 🧾️ Quotes the copy of the finished matrix out of this build, or `None` before it exists.
    pub fn take_demands(&self) -> Option<RetirementDemand> {
        (self.stage == CsrTripletBuildStage::Complete && self.matrix.is_some()).then(|| RetirementDemand { copy_bytes: size_of::<Csr>(), depth: 1, ..Default::default() })
    }

    /// 📤️ Transfers the finished matrix only under a grant that covers its quote.
    pub fn take_complete(&mut self, grant: RetainedCloneGrant) -> Option<(Csr, RetainedCloneProgress)> {
        let demand = self.take_demands()?;
        if !numerical_grant_covers(grant, demand) {
            return None;
        }
        self.matrix.take().map(|matrix| (matrix, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🧹️ Releases one owner item or physical backing per call, entries first and the untaken matrix last.
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        match close_paged_owner_step(&mut self.entries, maximum_bytes) {
            Ok(Some((items, bytes))) => return (false, items, bytes),
            Err(()) => return (false, 0, 0),
            Ok(None) => {}
        }
        for owner in [&mut self.row_counts, &mut self.starts, &mut self.indptr, &mut self.indices] {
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
        if let Some(matrix) = self.matrix.as_mut() {
            let step = matrix.close_step(maximum_bytes);
            if !step.0 {
                return step;
            }
            self.matrix = None;
            return (false, 1, 0);
        }
        (true, 0, 0)
    }
}
