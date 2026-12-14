//! 📍️ Paid offset index over authenticated, noncontiguous lane pages.
use super::{ManifestBoundLane, invalid};
use semio_framework_value::{PagedList, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

type Rows = PagedList<[usize; 4], {usize::MAX}>;

/// 📍️ Indexes page ranges without owning or copying their payload.
pub struct IndexedLane {
    owner: ManifestBoundLane,
    issuer: semio_framework_value_source_turn::OriginalSourceTurnIssuer,
    rows: ControlledRetirement<Rows>,
    phase: u8, segment: usize, page: usize, page_count: usize, offset: usize,
    outer_work: u64, page_work: u64, outer_depth: usize, page_depth: usize,
    pending: Option<[usize; 4]>, closing: bool,
}
impl IndexedLane {
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<ManifestBoundLane>>(), depth: 1, ..Default::default() } }
    /// 🌱️ An index may only borrow the current lane after its aggregate content proof.
    pub fn birth(owner: &mut Option<ManifestBoundLane>, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || !owner.as_ref().ok_or_else(invalid)?.verified(document, generation) { return Err(invalid()); }
        let demand = Self::birth_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let issuer = semio_framework_value_source_turn::OriginalSourceTurnIssuer::new();
        *output = Some(Self { owner: owner.take().ok_or_else(invalid)?, issuer, rows: ControlledRetirement::retain(Rows::default()), phase: 0, segment: 0, page: 0, page_count: 0, offset: 0, outer_work: 0, page_work: 0, outer_depth: 0, page_depth: 0, pending: None, closing: false });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn current(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> Result<(), ValueError> { if self.closing || !self.owner.verified(document, generation) { Err(invalid()) } else { Ok(()) } }
    pub fn ready(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> bool { self.current(document, generation).is_ok() && self.phase == 5 }
    /// 📏️ Quotes the selected page probe, backing reservation or index-row move.
    pub fn demand(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> Result<(RetirementDemand, u64), ValueError> {
        self.current(document, generation)?;
        let records = self.owner.lane.records.original().ok_or_else(invalid)?;
        let rows = self.rows.original().ok_or_else(invalid)?;
        let metadata = 2 * size_of::<usize>() + size_of::<u8>();
        let (copy, capacity, depth, work) = match self.phase {
            0 if self.segment == self.owner.lane.segment_count() => (metadata, 0, 1, 1),
            0 => { let d = records.next_get_depth_demand(self.segment).map_err(ValueError::from)?; (metadata, 0, d.max(1), records.get_source_work_demand(self.segment).map_err(ValueError::from)?.checked_add(1).ok_or_else(invalid)?) },
            1 if self.page == self.page_count => (metadata, 0, 1, 1),
            1 => (metadata, 0, self.outer_depth.max(1), self.outer_work.checked_add(1).ok_or_else(invalid)?),
            2 => (size_of::<Option<[usize; 4]>>() + metadata, 0, self.outer_depth.checked_add(self.page_depth).ok_or_else(invalid)?.max(1), self.outer_work.checked_add(self.page_work).and_then(|n| n.checked_add(1)).ok_or_else(invalid)?),
            3 if rows.has_reserved_slot() => (metadata, 0, 1, 1),
            3 => (rows.next_reserve_copy_byte_demand().map_err(ValueError::from)?, rows.next_allocation_bytes().map_err(ValueError::from)?, rows.next_reserve_depth_demand().map_err(ValueError::from)?, rows.reserve_one_work_demand().map_err(ValueError::from)?),
            4 => { let d = rows.push_reserved_source_demand().map_err(ValueError::from)?; (d.copy_bytes.checked_add(metadata).ok_or_else(invalid)?, d.capacity_bytes, d.depth, rows.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(invalid)?) },
            5 => return Ok((RetirementDemand::default(), 0)),
            _ => return Err(invalid()),
        };
        Ok((RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, depth, ..Default::default() }, work))
    }
    /// ⏭️ Advances one admitted structural transition; it never copies lane bytes.
    pub fn step(&mut self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = self.demand(document, generation)?;
        if self.phase == 5 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.phase == 3 && !self.rows.original().ok_or_else(invalid)?.has_reserved_slot() {
            return match self.rows.original_mut().ok_or_else(invalid)?.reserve_one_funded(effect).result.map_err(super::super::super::reservation_failure)? {
                PagedListReservationOutcome::Denied => Ok(RetainedCloneStep::Progress(Default::default())),
                PagedListReservationOutcome::Ready(progress) => Ok(RetainedCloneStep::Progress(progress)),
            };
        }
        if self.phase == 4 {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let metadata = 2 * size_of::<usize>() + size_of::<u8>();
            let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - metadata, ..effect.grant() };
            let length = self.pending.as_ref().ok_or_else(invalid)?[1];
            let turn = self.rows.original_mut().ok_or_else(invalid)?.push_reserved_effect(&mut self.pending, &mut effect.nested(child));
            return match turn.result? {
                RetainedCloneStep::Progress(progress) => Ok(RetainedCloneStep::Progress(progress)),
                RetainedCloneStep::Complete(mut progress) => { self.offset = self.offset.checked_add(length).ok_or_else(invalid)?; self.page += 1; self.phase = 1; progress.copied_bytes += metadata; Ok(RetainedCloneStep::Progress(progress)) },
            };
        }
        if !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let records = self.owner.lane.records.original().ok_or_else(invalid)?;
        match self.phase {
            0 if self.segment == self.owner.lane.segment_count() => { if self.offset != self.owner.lane.received_bytes() { return Err(invalid()); } self.phase = 5; },
            0 => { let record = records.get(self.segment).ok_or_else(invalid)?; self.page_count = record.pages.len(); self.outer_work = records.get_source_work_demand(self.segment).map_err(ValueError::from)?; self.outer_depth = records.next_get_depth_demand(self.segment).map_err(ValueError::from)?; self.page = 0; self.phase = 1; },
            1 if self.page == self.page_count => { self.segment += 1; self.phase = 0; },
            1 => { let record = records.get(self.segment).ok_or_else(invalid)?; self.page_work = record.pages.get_source_work_demand(self.page).map_err(ValueError::from)?; self.page_depth = record.pages.next_get_depth_demand(self.page).map_err(ValueError::from)?; self.phase = 2; },
            2 => { let page = records.get(self.segment).and_then(|record| record.pages.get(self.page)).ok_or_else(invalid)?; let length = page.len(); if length == 0 || self.offset.checked_add(length).filter(|end| *end <= self.owner.lane.received_bytes()).is_none() { return Err(invalid()); } self.pending = Some([self.offset, length, self.segment, self.page]); self.phase = 3; },
            3 => self.phase = 4,
            _ => return Err(invalid()),
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if self.phase == 5 { Ok(RetainedCloneStep::Complete(progress)) } else { Ok(RetainedCloneStep::Progress(progress)) }
    }
    /// 🔎️ Quotes a bounded binary index lookup and nested original-page access.
    pub fn lookup_work_demand(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, offset: usize) -> Result<u64, ValueError> {
        if !self.ready(document, generation) || offset >= self.offset { return Err(invalid()); }
        let rows = self.rows.original().ok_or_else(invalid)?;
        if rows.is_empty() { return Err(invalid()); }
        let probes = u64::from(usize::BITS - rows.len().leading_zeros()) + 1;
        let row_work = rows.get_source_work_demand(rows.len() - 1).map_err(ValueError::from)?;
        let max_tree = 4 + 2 * u64::from(usize::BITS.div_ceil(4));
        probes.checked_mul(row_work.checked_add(1).ok_or_else(invalid)?).and_then(|n| n.checked_add(3 * max_tree + 4)).ok_or_else(invalid)
    }
    /// 📏️ Bounds nested lookup depth before observing the indexed payload.
    pub fn lookup_demand(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, offset: usize) -> Result<RetirementDemand, ValueError> {
        self.lookup_work_demand(document, generation, offset)?;
        let rows = self.rows.original().ok_or_else(invalid)?;
        let row_depth = rows.next_get_depth_demand(rows.len() - 1).map_err(ValueError::from)?;
        let maximum_tree_depth = usize::BITS.div_ceil(4) as usize + 1;
        Ok(RetirementDemand { depth: row_depth.checked_add(3 * maximum_tree_depth).ok_or_else(invalid)?, ..Default::default() })
    }
    /// 📖️ Borrows a page span only after the caller has admitted lookup_work_demand.
    pub fn span_at(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, offset: usize) -> Option<&[u8]> {
        if !self.ready(document, generation) || offset >= self.offset { return None; }
        let rows = self.rows.original()?; let mut low = 0; let mut high = rows.len();
        while low < high { let mid = low + (high - low) / 2; let row = rows.get(mid)?; if row[0] <= offset { low = mid + 1; } else { high = mid; } }
        let row = rows.get(low.checked_sub(1)?)?;
        let local = offset.checked_sub(row[0])?; if local >= row[1] { return None; }
        self.owner.lane.records.original()?.get(row[2])?.pages.get(row[3])?.contiguous_at(local)
    }
    pub fn len(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> Option<usize> { self.ready(document, generation).then_some(self.offset) }
    /// 🪪️ Returns the checked session and lane fingerprint for a source-bound range.
    pub fn identity(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> Option<(super::PageFrontier, semio_ui_scene::SceneResourceLane, u64, usize)> { self.ready(document, generation).then(|| (self.owner.frontier, self.owner.manifest.lane(), self.owner.lane.expected_hash(), self.offset)) }
    /// 🏷️ Identifies this original indexed source across owner moves.
    pub fn source_identity(&self, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> Option<semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity> { self.ready(document, generation).then(|| self.issuer.identity()) }
    /// 🧾️ Lends a JSON source only with enough nested lookup depth for this index.
    pub fn json_source<'s>(&'s self, document: &'s semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, grant: semio_framework_value::RetainedCloneGrant) -> Option<IndexedJsonSource<'s>> {
        let len = self.len(document, generation)?;
        let depth = if len == 0 { 1 } else { self.lookup_demand(document, generation, 0).ok()?.depth };
        (grant.maximum_depth >= depth).then_some(IndexedJsonSource { index: self, document, generation, len, depth })
    }
    pub fn cancel(&mut self) { self.closing = true; self.owner.cancel(); }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { if !self.closing { return Err(invalid()); } if !self.rows.terminal_is_empty() { self.rows.next_demand(body) } else { self.owner.close_demand(body) } }
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> { if !self.closing { return Err(invalid()); } if !self.rows.terminal_is_empty() { self.rows.next_computational_work(body) } else { self.owner.close_work_demand(body) } }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { if !self.closing { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); } if !self.rows.terminal_is_empty() { self.rows.step(body, effect) } else { self.owner.close_step(body, effect) } }
    pub fn terminal_is_empty(&self) -> bool { self.rows.terminal_is_empty() && self.owner.terminal_is_empty() }
}

/// 🪢️ A source loan pins the authenticated index and lane for one reader action.
pub struct IndexedJsonSource<'s> { index: &'s IndexedLane, document: &'s semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, len: usize, depth: usize }
impl IndexedJsonSource<'_> {
    pub fn depth_demand(&self) -> usize { self.depth }
    pub fn identity(&self) -> Option<(super::super::PageFrontier, semio_ui_scene::SceneResourceLane, u64, usize)> { self.index.identity(self.document, self.generation) }
}
impl semio_framework_pack_json_core::JsonReadSource for IndexedJsonSource<'_> {
    fn byte_len(&self) -> usize { self.len }
    fn byte_at(&self, offset: usize) -> Option<u8> { self.index.span_at(self.document, self.generation, offset)?.first().copied() }
    fn byte_work_demand(&self, offset: usize) -> Result<u64, ValueError> { if offset >= self.len { Ok(1) } else { self.index.lookup_work_demand(self.document, self.generation, offset) } }
    fn byte_span_at(&self, offset: usize) -> Option<&[u8]> { self.index.span_at(self.document, self.generation, offset) }
    fn byte_span_work_demand(&self, offset: usize) -> Result<Option<u64>, ValueError> { if offset >= self.len { Ok(None) } else { self.index.lookup_work_demand(self.document, self.generation, offset).map(Some) } }
}
