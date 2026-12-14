//! 🧵️ Unpublished ordered original segment custody for one lane.
use super::{invalid, reservation_failure, Bytes, PageFrontier, Pages, VerifiedSegment};
use semio_framework_value::{PagedList, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use std::mem::size_of;
use ui_contract::window_resource::WindowResource;

#[path = "🪪️manifest/🦀️.rs"]
pub mod manifest;

#[derive(semio_framework_value::RetireOwned)]
struct SegmentRecord { identity: [u64; 8], pages: Pages }
type Records = PagedList<SegmentRecord, {usize::MAX}>;

const HASH_CHUNK: usize = 256;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
#[derive(Clone, Copy)]
struct HashCursor { phase: u8, segment: usize, page: usize, offset: usize, page_count: usize, page_bytes: usize, outer_depth: usize, pages_depth: usize, byte_depth: usize, hashed: usize, hash: u64 }
impl Default for HashCursor { fn default() -> Self { Self { phase: 0, segment: 0, page: 0, offset: 0, page_count: 0, page_bytes: 0, outer_depth: 0, pages_depth: 0, byte_depth: 0, hashed: 0, hash: FNV_OFFSET } } }
fn lookup_work(depth: usize) -> Result<u64, ValueError> { u64::try_from(depth).map_err(|_| invalid())?.checked_mul(2).and_then(|n| n.checked_add(3)).ok_or_else(invalid) }

/// 🧵️ Holds ordered authenticated segments until an independent lane digest is proved.
pub struct CandidateLane {
    frontier: PageFrontier,
    expected_segments: usize,
    expected_bytes: usize,
    expected_hash: u64,
    hash_cursor: HashCursor,
    received_bytes: usize,
    next_segment: usize,
    staged: ControlledRetirement<SegmentRecord>,
    records: ControlledRetirement<Records>,
    closing: bool,
}
impl CandidateLane {
    /// 🌱️ Binds the parent to the inspected lane descriptor and exact session.
    pub fn new(frontier: PageFrontier, segments: usize, bytes: usize, hash: u64) -> Self {
        Self { frontier, expected_segments: segments, expected_bytes: bytes, expected_hash: hash, hash_cursor: HashCursor::default(), received_bytes: 0, next_segment: 0, staged: ControlledRetirement::empty(), records: ControlledRetirement::retain(Records::default()), closing: false }
    }
    pub fn expected_hash(&self) -> u64 { self.expected_hash }
    pub fn received_bytes(&self) -> usize { self.received_bytes }
    pub fn segment_count(&self) -> usize { self.next_segment }
    /// ⏳️ Counts ordered custody only; the independent lane digest is not yet proved.
    pub fn all_segments_received(&self) -> bool { !self.closing && self.staged.terminal_is_empty() && self.next_segment == self.expected_segments && self.received_bytes == self.expected_bytes }
    /// 📏️ Quotes the next structural backing allocation.
    pub fn reserve_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.next_segment >= self.expected_segments || !self.staged.terminal_is_empty() { return Err(invalid()); }
        let records = self.records.original().ok_or_else(invalid)?;
        Ok(RetirementDemand { copy_bytes: records.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: records.next_allocation_bytes().map_err(ValueError::from)?, depth: records.next_reserve_depth_demand().map_err(ValueError::from)?, ..Default::default() })
    }
    pub fn reserve_work_demand(&self) -> Result<u64, ValueError> { self.reserve_demand()?; self.records.original().ok_or_else(invalid)?.reserve_one_work_demand().map_err(ValueError::from) }
    /// 🧱️ Admits a parent slot before any segment can leave its donor.
    pub fn reserve_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.reserve_demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        match self.records.original_mut().ok_or_else(invalid)?.reserve_one_funded(effect).result.map_err(reservation_failure)? {
            PagedListReservationOutcome::Denied => Ok(RetainedCloneStep::Progress(Default::default())),
            PagedListReservationOutcome::Ready(progress) => Ok(RetainedCloneStep::Complete(progress)),
        }
    }
    /// 📏️ Checks an ordinal and resource supplied by the authenticated manifest owner, then quotes the original-owner move.
    pub fn stage_demand(&self, frontier: PageFrontier, ordinal: usize, expected: WindowResource, donor: &VerifiedSegment) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.frontier != frontier || donor.frontier != frontier || donor.closing || donor.resource != expected || donor.byte_len != expected.bytes as usize || !donor.pages.original_is_untouched() || ordinal != self.next_segment || ordinal >= self.expected_segments || !self.staged.terminal_is_empty() || !self.records.original().ok_or_else(invalid)?.has_reserved_slot() { return Err(invalid()); }
        if self.received_bytes.checked_add(donor.byte_len).filter(|bytes| *bytes <= self.expected_bytes).is_none() { return Err(invalid()); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Pages>>() + size_of::<Option<SegmentRecord>>() + size_of::<bool>(), depth: 1, ..Default::default() })
    }
    /// ⛽️ Quotes the staged original-owner move.
    pub fn stage_work_demand(&self, frontier: PageFrontier, ordinal: usize, expected: WindowResource, donor: &VerifiedSegment) -> Result<u64, ValueError> { self.stage_demand(frontier, ordinal, expected, donor)?; Ok(1) }
    /// 🫴️ Moves the original page-list into an explicitly retained staging owner.
    pub fn stage(&mut self, frontier: PageFrontier, ordinal: usize, expected: WindowResource, donor: &mut VerifiedSegment, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.stage_demand(frontier, ordinal, expected, donor)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let slot = self.staged.original_slot_mut().ok_or_else(invalid)?;
        let pages = donor.pages.take_original().ok_or_else(invalid)?;
        *slot = Some(SegmentRecord { identity: [frontier.window_generation, frontier.document_generation, frontier.document_revision, frontier.surface, expected.owner, expected.digest, u64::from(expected.bytes), ordinal as u64], pages });
        donor.closing = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📏️ Quotes placement of the staged original through the paged-list owner.
    pub fn place_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.staged.original().is_none() { return Err(invalid()); }
        let records = self.records.original().ok_or_else(invalid)?;
        let mut demand = records.push_reserved_source_demand().map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(2 * size_of::<usize>()).ok_or_else(invalid)?;
        Ok(demand)
    }
    pub fn place_work_demand(&self) -> Result<u64, ValueError> {
        self.place_demand()?; self.records.original().ok_or_else(invalid)?.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(invalid)
    }
    /// 📥️ Commits a staged record to the already admitted parent slot.
    pub fn place_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.place_demand()?;
        let work = self.place_work_demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let extent = self.staged.original().ok_or_else(invalid)?.identity[6] as usize;
        let metadata = 2 * size_of::<usize>();
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - metadata, ..effect.grant() };
        let slot = self.staged.original_slot_mut().ok_or_else(invalid)?;
        let turn = self.records.original_mut().ok_or_else(invalid)?.push_reserved_effect(slot, &mut effect.nested(child));
        match turn.result? {
            RetainedCloneStep::Progress(progress) => Ok(RetainedCloneStep::Progress(progress)),
            RetainedCloneStep::Complete(mut progress) => { self.received_bytes += extent; self.next_segment += 1; progress.copied_bytes += metadata; Ok(RetainedCloneStep::Complete(progress)) }
        }
    }
    /// 📏️ Quotes the next bounded content-hash turn against the same session.
    pub fn hash_demand(&self, frontier: PageFrontier) -> Result<(RetirementDemand, u64), ValueError> {
        if self.frontier != frontier || !self.all_segments_received() || self.hash_cursor.phase == 4 { return Err(invalid()); }
        let c = self.hash_cursor;
        if c.phase == 3 { return Ok((RetirementDemand::default(), 0)); }
        let records = self.records.original().ok_or_else(invalid)?;
        let (depth, work) = match c.phase {
            0 if c.segment == self.expected_segments => (1, 1),
            0 => { let d = records.next_get_depth_demand(c.segment).map_err(ValueError::from)?; (d.max(1), lookup_work(d)?) },
            1 if c.page == c.page_count => (1, 1),
            1 => (c.outer_depth.checked_add(c.pages_depth).ok_or_else(invalid)?.max(1), lookup_work(c.outer_depth)?.checked_add(lookup_work(c.pages_depth)?).ok_or_else(invalid)?),
            2 if c.offset == c.page_bytes => (1, 1),
            2 => {
                let work = lookup_work(c.outer_depth)?.checked_add(lookup_work(c.pages_depth)?).and_then(|n| n.checked_add(lookup_work(c.byte_depth).ok()?)).and_then(|n| n.checked_add(c.page_bytes.saturating_sub(c.offset).min(HASH_CHUNK) as u64)).ok_or_else(invalid)?;
                (c.outer_depth.checked_add(c.pages_depth).and_then(|n| n.checked_add(c.byte_depth)).ok_or_else(invalid)?.max(1), work)
            },
            _ => return Err(invalid()),
        };
        Ok((RetirementDemand { copy_bytes: 2 * size_of::<HashCursor>(), depth, ..Default::default() }, work))
    }
    /// 🔐️ Folds one selected span, preserving byte/page boundaries and original ownership.
    pub fn hash_step(&mut self, frontier: PageFrontier, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = self.hash_demand(frontier)?;
        if self.hash_cursor.phase == 3 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let c = &mut self.hash_cursor;
        let records = self.records.original().ok_or_else(invalid)?;
        match c.phase {
            0 if c.segment == self.expected_segments => {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if c.hashed != self.expected_bytes || c.hash != self.expected_hash { c.phase = 4; return Err(invalid().with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
                c.phase = 3;
            }
            0 => {
                let depth = records.next_get_depth_demand(c.segment).map_err(ValueError::from)?;
                if !effect.performed(lookup_work(depth)?)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let record = records.get(c.segment).ok_or_else(invalid)?;
                c.outer_depth = depth; c.page_count = record.pages.len(); c.pages_depth = record.pages.next_get_depth_demand(0).map_err(ValueError::from)?; c.page = 0; c.phase = 1;
            }
            1 if c.page == c.page_count => { if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); } c.segment += 1; c.phase = 0; }
            1 => {
                let lookup = lookup_work(c.outer_depth)?.checked_add(lookup_work(c.pages_depth)?).ok_or_else(invalid)?;
                if !effect.performed(lookup)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let page = records.get(c.segment).and_then(|record| record.pages.get(c.page)).ok_or_else(invalid)?;
                c.page_bytes = page.len(); c.byte_depth = page.retained_bytes().next_get_depth_demand(0).map_err(ValueError::from)?; c.offset = 0; c.phase = 2;
            }
            2 if c.offset == c.page_bytes => { if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); } c.page += 1; c.phase = 1; }
            2 => {
                let lookup = lookup_work(c.outer_depth)?.checked_add(lookup_work(c.pages_depth)?).and_then(|n| n.checked_add(lookup_work(c.byte_depth).ok()?)).ok_or_else(invalid)?;
                if !effect.performed(lookup)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let page = records.get(c.segment).and_then(|record| record.pages.get(c.page)).ok_or_else(invalid)?;
                let span = page.contiguous_at(c.offset).ok_or_else(invalid)?;
                let count = span.len().min(HASH_CHUNK).min(c.page_bytes - c.offset);
                if count == 0 { return Err(invalid()); }
                if !effect.performed(count as u64)? { return Err(invalid()); }
                for byte in &span[..count] { c.hash = (c.hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME); }
                c.offset += count; c.hashed = c.hashed.checked_add(count).ok_or_else(invalid)?;
            }
            _ => return Err(invalid()),
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if c.phase == 3 { Ok(RetainedCloneStep::Complete(progress)) } else { Ok(RetainedCloneStep::Progress(progress)) }
    }
    /// ✅️ The bytes match the lane descriptor; segment descriptors still require their manifest authority.
    pub fn content_hash_verified(&self) -> bool { !self.closing && self.hash_cursor.phase == 3 }
    /// 🔬️ Borrows a page for bounded lane verification, never for publication.
    pub fn verification_page(&self, segment: usize, page: usize) -> Option<&Bytes> { if self.closing { None } else { self.records.original()?.get(segment)?.pages.get(page) } }
    pub fn cancel(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(invalid()); }
        if !self.staged.terminal_is_empty() { self.staged.next_demand(body) } else { self.records.next_demand(body) }
    }
    /// ⛽️ Quotes work for the same selected retirement body.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(invalid()); }
        if !self.staged.terminal_is_empty() { self.staged.next_computational_work(body) } else { self.records.next_computational_work(body) }
    }
    /// ♻️ Returns a staged donor before nested committed records and list backing.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        if !self.closing { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        if !self.staged.terminal_is_empty() { self.staged.step(body, effect) } else { self.records.step(body, effect) }
    }
    pub fn terminal_is_empty(&self) -> bool { self.staged.terminal_is_empty() && self.records.terminal_is_empty() }
}
