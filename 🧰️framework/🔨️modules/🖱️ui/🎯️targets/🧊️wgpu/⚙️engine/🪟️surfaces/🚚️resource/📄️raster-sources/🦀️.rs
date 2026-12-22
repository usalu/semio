//! 🖼️ Bounded raster-source tuples over an authenticated indexed lane.
#[cfg(test)]
use super::paged_checkpoint::bank::lane::manifest::index::IndexedLane;
pub use semio_framework_pack_json_core::{JsonError, JsonReadLimits};
use semio_framework_pack_json_core::{JsonReadSource, JsonStringTokenCursor};
use semio_framework_pack_json_member_index::{allocate_vector, Branch, MemberIndex, Selection};
use semio_framework_value::{NativeDecodeControl, PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct UriSpan { start: usize, end: usize, decoded_bytes: usize }
type Rows = PagedList<(String, UriSpan), {usize::MAX}>;
type Pending = (String, UriSpan);

/// 🧾️ One parser turn and the child token's next missing credits.
pub struct RasterSourceTurn {
    pub step: RetainedCloneStep,
    pub needed_items: usize,
    pub needed_copy: usize,
    pub needed_depth: usize,
    pub needed_work: u64,
    pub needed_output: usize,
}
impl RasterSourceTurn {
    fn plain(step: RetainedCloneStep) -> Self { Self { step, needed_items: 0, needed_copy: 0, needed_depth: 0, needed_work: 0, needed_output: 0 } }
}

/// 🪪️ A URI token range borrows its authenticated indexed source.
#[cfg(test)]
pub struct RasterUriRange<'r> { pub start: usize, pub end: usize, pub decoded_bytes: usize, source: &'r IndexedLane, document: &'r semio_ui_retained_tree::tree::UiDocumentTree, generation: u64 }
#[cfg(test)]
impl RasterUriRange<'_> {
    pub fn source(&self, grant: semio_framework_value::RetainedCloneGrant) -> Option<super::paged_checkpoint::bank::lane::manifest::index::IndexedJsonSource<'_>> { self.source.json_source(self.document, self.generation, grant) }
    pub fn identity(&self) -> Option<(super::paged_checkpoint::PageFrontier, semio_ui_scene::SceneResourceLane, u64, usize)> { self.source.identity(self.document, self.generation) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SourceIdentity { #[cfg(test)] Indexed(semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity), Shared(usize) }

/// 🪪️ A URI is either an exact allocation range or needs JSON unescaping.
pub enum SharedRasterUri<'r> { Range { source: &'r semio_framework_value::SharedUtf8, range: std::ops::Range<usize> }, Escaped { start: usize, end: usize, decoded_bytes: usize } }

/// 🖼️ Retains only decoded asset keys and URI token ranges until the whole JSON succeeds.
pub struct RasterSourcesParser {
    source_identity: SourceIdentity, shared: ControlledRetirement<semio_framework_value::SharedUtf8>, generation: u64, source_len: usize, limits: JsonReadLimits,
    phase: u8, offset: usize, rows_seen: u64, token: Option<JsonStringTokenCursor>, token_seen: usize,
    key_start: usize, key_end: usize, key_len: usize, uri_start: usize, uri_end: usize, uri_len: usize,
    scratch: [u8; 256], scratch_len: usize, token_done: bool, compared: usize,
    key: ControlledRetirement<String>, member: ControlledRetirement<MemberIndex>,
    rows: ControlledRetirement<Rows>, pending: ControlledRetirement<Pending>, closing: bool, failed: bool, last_failure_progress: RetainedCloneProgress,
}
fn invalid() -> ValueError { ValueError::invariant("raster-source tuple refused") }
fn credit(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(false); }
    effect.performed(work)
}
fn moved(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
impl RasterSourcesParser {
    fn new(source_identity: SourceIdentity, shared: ControlledRetirement<semio_framework_value::SharedUtf8>, generation: u64, source_len: usize, limits: JsonReadLimits) -> Self {
        Self { source_identity, shared, generation, source_len, limits, phase: 0, offset: 0, rows_seen: 0, token: None, token_seen: 0, key_start: 0, key_end: 0, key_len: 0, uri_start: 0, uri_end: 0, uri_len: 0, scratch: [0; 256], scratch_len: 0, token_done: false, compared: 0, key: ControlledRetirement::empty(), member: ControlledRetirement::retain(MemberIndex::default()), rows: ControlledRetirement::retain(Rows::default()), pending: ControlledRetirement::empty(), closing: false, failed: false, last_failure_progress: Default::default() }
    }
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    /// 🌱️ Binds the parser to the current verified source and caller limits.
    #[cfg(test)]
    pub fn birth(source: &IndexedLane, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, limits: JsonReadLimits, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, JsonError> {
        let len = source.len(document, generation).ok_or_else(invalid)?;
        let (_, lane, _, _) = source.identity(document, generation).ok_or_else(invalid)?;
        if lane != semio_ui_scene::SceneResourceLane::Canvas2d(semio_ui_scene::Canvas2dSceneLane::RasterSources) { return Err(invalid().into()); }
        let source_identity = SourceIdentity::Indexed(source.source_identity(document, generation).ok_or_else(invalid)?);
        if output.is_some() || len as u128 > u128::from(limits.maximum_bytes) || limits.maximum_depth < 2 { return Err(invalid().into()); }
        let demand = Self::birth_demand(); if !credit(effect, demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *output = Some(Self::new(source_identity, ControlledRetirement::empty(), generation, len, limits));
        Ok(RetainedCloneStep::Complete(moved(demand)))
    }
    #[cfg(test)]
    pub fn complete(&self, source: &IndexedLane, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> bool { !self.closing && !self.failed && self.phase == 20 && source.source_identity(document, generation).map(SourceIdentity::Indexed) == Some(self.source_identity) && self.generation == generation }
    #[cfg(test)]
    pub fn len(&self, source: &IndexedLane, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64) -> Option<usize> { self.complete(source, document, generation).then(|| self.rows.original().map_or(0, Rows::len)) }
    /// 📏️ Quotes the original key/range row lookup before borrowing it.
    #[cfg(test)]
    pub fn row_demand(&self, source: &IndexedLane, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, index: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.complete(source, document, generation) { return Err(invalid()); }
        let rows = self.rows.original().ok_or_else(invalid)?;
        Ok((RetirementDemand { depth: rows.next_get_depth_demand(index).map_err(ValueError::from)?.max(1), ..Default::default() }, rows.get_source_work_demand(index).map_err(ValueError::from)?))
    }
    /// 📖️ Borrows a row after the caller admits its quoted source lookup.
    #[cfg(test)]
    pub fn row<'r>(&'r self, source: &'r IndexedLane, document: &'r semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, index: usize) -> Option<(&'r str, RasterUriRange<'r>)> { if !self.complete(source, document, generation) { return None; } let (key, range) = self.rows.original()?.get(index)?; Some((key.as_str(), RasterUriRange { start: range.start, end: range.end, decoded_bytes: range.decoded_bytes, source, document, generation })) }
    /// 🌱️ Admits a lease on the exact shared allocation for its index lifetime.
    pub fn birth_shared(source: &semio_framework_value::SharedUtf8, generation: u64, limits: JsonReadLimits, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, JsonError> {
        let len = source.len();
        if !source.has_owner() || len < 2 || output.is_some() || len as u128 > u128::from(limits.maximum_bytes) || limits.maximum_depth < 2 { return Err(invalid().into()); }
        let demand = Self::birth_demand();
        if effect.grant().maximum_items < 2 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let (lease, _) = source.admit_clone(effect).result?;
        if !credit(effect, demand, 1)? { return Err(invalid().into()); }
        *output = Some(Self::new(SourceIdentity::Shared(source.as_ptr() as usize), ControlledRetirement::retain(lease), generation, len, limits));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 2, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn birth_from_retained(source: &semio_framework_value::SharedUtf8, generation: u64, limits: JsonReadLimits, lease: &mut Option<semio_framework_value::SharedUtf8>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, JsonError> {
        let len = source.len();
        if !source.has_owner() || len < 2 || output.is_some() || len as u128 > u128::from(limits.maximum_bytes) || limits.maximum_depth < 2 || lease.as_ref().is_none_or(|held| !held.same_allocation(source)) { return Err(invalid().into()); }
        let mut demand = Self::birth_demand();
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<semio_framework_value::SharedUtf8>>()).ok_or_else(invalid)?;
        if !credit(effect, demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let lease = lease.take().ok_or_else(invalid)?;
        *output = Some(Self::new(SourceIdentity::Shared(source.as_ptr() as usize), ControlledRetirement::retain(lease), generation, len, limits));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn matches_shared(&self, source: &semio_framework_value::SharedUtf8, generation: u64) -> bool { source.has_owner() && self.source_identity == SourceIdentity::Shared(source.as_ptr() as usize) && self.source_len == source.len() && self.generation == generation }
    pub fn complete_shared(&self, source: &semio_framework_value::SharedUtf8, generation: u64) -> bool { !self.closing && !self.failed && self.phase == 20 && self.matches_shared(source, generation) }
    pub fn len_shared(&self, source: &semio_framework_value::SharedUtf8, generation: u64) -> Option<usize> { self.complete_shared(source, generation).then(|| self.rows.original().map_or(0, Rows::len)) }
    pub fn row_demand_shared(&self, source: &semio_framework_value::SharedUtf8, generation: u64, index: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.complete_shared(source, generation) { return Err(invalid()); }
        let rows = self.rows.original().ok_or_else(invalid)?;
        Ok((RetirementDemand { depth: rows.next_get_depth_demand(index).map_err(ValueError::from)?.max(1), ..Default::default() }, rows.get_source_work_demand(index).map_err(ValueError::from)?))
    }
    pub fn row_shared<'r>(&'r self, source: &'r semio_framework_value::SharedUtf8, generation: u64, index: usize) -> Option<(&'r str, SharedRasterUri<'r>)> {
        if !self.complete_shared(source, generation) { return None; }
        let (key, span) = self.rows.original()?.get(index)?;
        let uri = if span.end.checked_sub(span.start)?.checked_sub(2)? == span.decoded_bytes { SharedRasterUri::Range { source, range: span.start + 1..span.end - 1 } } else { SharedRasterUri::Escaped { start: span.start, end: span.end, decoded_bytes: span.decoded_bytes } };
        Some((key.as_str(), uri))
    }
    /// ▶️ Advances one paid syntax, token, key-index or original-owner step.
    #[cfg(test)]
    pub fn step(&mut self, source: &IndexedLane, document: &semio_ui_retained_tree::tree::UiDocumentTree, generation: u64, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> {
        if self.closing || self.failed || generation != self.generation || source.source_identity(document, generation).map(SourceIdentity::Indexed) != Some(self.source_identity) { return Err(invalid().into()); }
        let grant = effect.grant();
        let lookup_grant = if matches!(self.phase, 4 | 6 | 11) { semio_framework_value::RetainedCloneGrant { maximum_depth: usize::MAX, ..grant } } else { grant };
        let Some(reader) = source.json_source(document, generation, lookup_grant) else { return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(Default::default()))); };
        let depth = reader.depth_demand(); self.step_reader(&reader, depth, control, effect)
    }
    pub fn last_failure_progress(&self) -> RetainedCloneProgress { self.last_failure_progress }
    /// ⛽️ Quotes the next shared-source turn before moving its decoder continuation.
    pub fn next_work_shared(&self, source: &semio_framework_value::SharedUtf8, generation: u64) -> Result<u64, ValueError> {
        if self.closing || self.failed || !self.matches_shared(source, generation) { return Err(invalid()); }
        if self.phase == 20 { return Ok(0); }
        if matches!(self.phase, 4 | 6 | 11) {
            let token = self.token.as_ref().ok_or_else(invalid)?;
            if token.position() != self.token_seen { return Ok(1); }
            return source.as_str().byte_work_demand(token.position().min(self.source_len - 1))?.checked_mul(16).and_then(|work| work.checked_add(1)).ok_or_else(invalid);
        }
        if self.phase == 7 { return Ok(self.scratch_len as u64 + 1); }
        if self.phase == 8 {
            let rows = self.rows.original().ok_or_else(invalid)?;
            let mut demand = RetirementDemand { copy_bytes: 2 * size_of::<usize>() + size_of::<u8>(), depth: 1, ..Default::default() };
            self.member.original().ok_or_else(invalid)?.demand(rows, &mut demand)?;
            let work = (demand.depth as u64).checked_mul(2).and_then(|n| n.checked_add(5)).ok_or_else(invalid)?;
            let reserve = if demand.capacity_bytes == 0 { 0 } else { PagedList::<Branch, {usize::MAX}>::default().reserve_one_work_demand().map_err(ValueError::from)? };
            return work.checked_add(reserve).ok_or_else(invalid);
        }
        if self.phase == 13 {
            let rows = self.rows.original().ok_or_else(invalid)?;
            return if rows.has_reserved_slot() { Ok(1) } else { rows.reserve_one_work_demand().map_err(ValueError::from) };
        }
        if self.phase == 14 { return self.rows.original().ok_or_else(invalid)?.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(invalid); }
        if self.phase == 5 { return Ok(1); }
        let lookup = if self.offset < self.source_len { source.as_str().byte_work_demand(self.offset)? } else { 0 };
        lookup.checked_add(1).ok_or_else(invalid)
    }
    pub fn step_shared(&mut self, source: &semio_framework_value::SharedUtf8, generation: u64, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> {
        if self.closing || self.failed || !self.matches_shared(source, generation) { return Err(invalid().into()); }
        self.step_reader(&source.as_str(), 1, control, effect)
    }
    fn step_reader<S: JsonReadSource>(&mut self, source: &S, depth: usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> {
        control.checkpoint()?; control.admit_turn_capacity(effect.grant().maximum_capacity_bytes)?;
        let result = if matches!(self.phase, 4 | 6 | 11) { self.token_step(source, depth, control, effect) } else { self.step_inner(source, depth, control, effect).map(RasterSourceTurn::plain) };
        if let Err(error) = &result {
            if let JsonError::Native(error) = error {
                let child = error.retained_progress();
                self.last_failure_progress.copied_items = self.last_failure_progress.copied_items.saturating_add(child.copied_items);
                self.last_failure_progress.copied_bytes = self.last_failure_progress.copied_bytes.saturating_add(child.copied_bytes);
                self.last_failure_progress.retained_capacity_bytes = self.last_failure_progress.retained_capacity_bytes.saturating_add(child.retained_capacity_bytes);
                self.last_failure_progress.released_bytes = self.last_failure_progress.released_bytes.saturating_add(child.released_bytes);
            }
            self.failed = true;
        }
        result
    }
    fn step_inner<S: JsonReadSource>(&mut self, source: &S, depth: usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, JsonError> {
        if self.phase == 20 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.phase == 7 {
            let count = self.scratch_len;
            let text = std::str::from_utf8(&self.scratch[..count]).map_err(|_| JsonError::InvalidUtf8)?;
            let key = self.key.original().ok_or_else(invalid)?;
            if key.capacity().saturating_sub(key.len()) < count { return Err(invalid().into()); }
            if self.token_done {
                let token = self.token.as_ref().ok_or_else(invalid)?;
                if token.position() != self.key_end || key.len().checked_add(count) != Some(self.key_len) || self.member.original().is_none() { return Err(invalid().into()); }
            }
            let final_bytes = if self.token_done { 2 * size_of::<usize>() + size_of::<Option<JsonStringTokenCursor>>() + size_of::<MemberIndex>() + size_of::<bool>() } else { 0 };
            let demand = RetirementDemand { copy_bytes: count + size_of::<usize>() + size_of::<u8>() + final_bytes, depth: 1, ..Default::default() };
            if !credit(effect, demand, count as u64 + 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.key.original_mut().ok_or_else(invalid)?.push_str(text); self.scratch_len = 0;
            if self.token_done {
                self.offset = self.token.as_ref().ok_or_else(invalid)?.position();
                self.token = None; self.token_done = false; self.member.original_mut().ok_or_else(invalid)?.begin(); self.compared = 0; self.phase = 8;
            } else { self.phase = 6; }
            return Ok(RetainedCloneStep::Progress(moved(demand)));
        }
        if self.phase == 5 {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<Option<JsonStringTokenCursor>>() + size_of::<usize>() + size_of::<u8>(), capacity_bytes: self.key_len, depth: 1, ..Default::default() };
            if !credit(effect, demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let vector = allocate_vector::<u8>(control, self.key_len, effect)?;
            let allocated = vector.capacity(); let key = String::from_utf8(vector).map_err(|_| invalid())?;
            *self.key.original_slot_mut().ok_or_else(invalid)? = Some(key);
            self.token = Some(JsonStringTokenCursor::new(self.key_start, self.source_len, self.limits, 2, self.limits.maximum_allocation_bytes)?); self.token_seen = self.key_start; self.phase = 6;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: allocated, ..Default::default() }));
        }
        if self.phase == 8 {
            let rows = self.rows.original().ok_or_else(invalid)?; let member = self.member.original().ok_or_else(invalid)?;
            let mut demand = RetirementDemand { copy_bytes: 2 * size_of::<usize>() + size_of::<u8>(), depth: 1, ..Default::default() }; member.demand(rows, &mut demand)?;
            let work = (demand.depth as u64).checked_mul(2).and_then(|n| n.checked_add(5)).ok_or_else(invalid)?;
            let reserve_work = if demand.capacity_bytes == 0 { 0 } else { PagedList::<Branch, {usize::MAX}>::default().reserve_one_work_demand().map_err(ValueError::from)? };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work.checked_add(reserve_work).ok_or_else(invalid)? || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * size_of::<usize>() + size_of::<u8>(), ..Default::default() };
            match self.member.original_mut().ok_or_else(invalid)?.advance(rows, self.key.original().ok_or_else(invalid)?, &mut self.compared, control, effect, &mut receipt)? {
                Selection::Pending => {}, Selection::New => self.phase = 9, Selection::Existing(_) => return Err(invalid().with_retained_progress(receipt).into()),
            }
            return Ok(RetainedCloneStep::Progress(receipt));
        }
        if self.phase == 13 {
            let rows = self.rows.original().ok_or_else(invalid)?;
            if !rows.has_reserved_slot() {
                let demand = RetirementDemand { copy_bytes: rows.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: rows.next_allocation_bytes().map_err(ValueError::from)?, depth: rows.next_reserve_depth_demand().map_err(ValueError::from)?, ..Default::default() };
                if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
                match self.rows.original_mut().ok_or_else(invalid)?.reserve_one_funded(effect).result {
                    Ok(PagedListReservationOutcome::Denied) => return Ok(RetainedCloneStep::Progress(Default::default())),
                    Ok(PagedListReservationOutcome::Ready(progress)) => return Ok(RetainedCloneStep::Progress(progress)),
                    Err(PagedListReservationFailure::Work(error)) => return Err(error.into()),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, error.reason).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() }).into()),
                }
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<Option<Pending>>(), depth: 1, ..Default::default() };
            if !credit(effect, demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let key = self.key.take_original().ok_or_else(invalid)?;
            *self.pending.original_slot_mut().ok_or_else(invalid)? = Some((key, UriSpan { start: self.uri_start, end: self.uri_end, decoded_bytes: self.uri_len })); self.phase = 14;
            return Ok(RetainedCloneStep::Progress(moved(demand)));
        }
        if self.phase == 14 {
            let rows = self.rows.original().ok_or_else(invalid)?; let mut demand = rows.push_reserved_source_demand().map_err(ValueError::from)?; demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<u8>()).ok_or_else(invalid)?;
            let work = rows.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(invalid)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - size_of::<u8>(), ..effect.grant() };
            let turn = self.rows.original_mut().ok_or_else(invalid)?.push_reserved_effect(self.pending.original_slot_mut().ok_or_else(invalid)?, &mut effect.nested(child));
            return match turn.result? { RetainedCloneStep::Progress(p) => Ok(RetainedCloneStep::Progress(p)), RetainedCloneStep::Complete(mut p) => { self.phase = 15; p.copied_bytes += size_of::<u8>(); Ok(RetainedCloneStep::Progress(p)) } };
        }
        self.syntax_step(source, depth, effect)
    }
    fn token_step<S: JsonReadSource>(&mut self, source: &S, depth: usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> {
        let token = self.token.as_ref().ok_or_else(invalid)?;
        if token.position() != self.token_seen {
            if self.phase == 6 && token.is_complete() && token.last_turn_written() == 0 && (token.position() != self.key_end || self.key.original().ok_or_else(invalid)?.len() != self.key_len || self.member.original().is_none()) { return Err(invalid().into()); }
            let demand = RetirementDemand { copy_bytes: 5 * size_of::<usize>() + size_of::<Option<JsonStringTokenCursor>>() + size_of::<MemberIndex>() + size_of::<u8>() + size_of::<bool>(), depth, ..Default::default() };
            if !credit(effect, demand, 1)? { return Ok(RasterSourceTurn { step: RetainedCloneStep::Progress(Default::default()), needed_items: 1, needed_copy: demand.copy_bytes, needed_depth: demand.depth, needed_work: 1, needed_output: 0 }); }
            let token = self.token.as_ref().ok_or_else(invalid)?;
            self.token_seen = token.position();
            if self.phase == 6 && token.last_turn_written() != 0 { self.scratch_len = token.last_turn_written(); self.token_done = token.is_complete(); self.phase = 7; }
            else if token.is_complete() {
                self.offset = token.position();
                match self.phase {
                    4 => { self.key_end = self.offset; self.key_len = token.decoded_bytes(); self.token = None; self.phase = 5; },
                    6 => { if self.offset != self.key_end || self.key.original().ok_or_else(invalid)?.len() != self.key_len { return Err(invalid().into()); } self.token = None; self.member.original_mut().ok_or_else(invalid)?.begin(); self.compared = 0; self.phase = 8; },
                    11 => { self.uri_end = self.offset; self.uri_len = token.decoded_bytes(); self.token = None; self.phase = 12; },
                    _ => return Err(invalid().into()),
                }
            }
            return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(moved(demand))));
        }
        let lookup = source.byte_work_demand(token.position().min(self.source_len - 1))?;
        let demand = token.next_demand();
        let minimum_work = lookup.checked_add(1).ok_or_else(invalid)?;
        let mut needed = RasterSourceTurn { step: RetainedCloneStep::Progress(Default::default()), needed_items: 1, needed_copy: demand.copy_bytes, needed_depth: depth, needed_work: minimum_work, needed_output: 0 };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.grant().maximum_items == 0 || effect.remaining_work_units()? < minimum_work { return Ok(needed); }
        let token = self.token.as_mut().ok_or_else(invalid)?;
        let units = if effect.remaining_work_units()? < lookup.saturating_mul(16).saturating_add(1) { 1 } else { 64 };
        let turn = token.advance(source, &mut self.scratch, units, control, effect);
        let result = match turn.result { Ok(result) => result, Err(error) => { self.last_failure_progress = token.last_turn_progress(); return Err(error); } };
        if result.progress.copied_items == 0 && result.written == 0 && !result.complete {
            needed.needed_work = if result.needed_work == 0 { minimum_work } else { result.needed_work };
            needed.needed_copy = if result.needed_copy == 0 { demand.copy_bytes } else { result.needed_copy };
            needed.needed_output = result.needed_output;
            return Ok(needed);
        }
        Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(result.progress)))
    }
    fn syntax_step<S: JsonReadSource>(&mut self, source: &S, depth: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, JsonError> {
        let lookup = if self.offset < self.source_len { source.byte_work_demand(self.offset)? } else { 0 };
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<usize>() + size_of::<u8>() + size_of::<Option<JsonStringTokenCursor>>(), depth: depth.max(1), ..Default::default() };
        if !credit(effect, demand, lookup.checked_add(1).ok_or_else(invalid)?)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let byte = source.byte_at(self.offset);
        if matches!(byte, Some(b' ' | b'\t' | b'\r' | b'\n')) { self.offset += 1; return Ok(RetainedCloneStep::Progress(moved(demand))); }
        let offset = self.offset; let bad = || match byte { Some(found) => JsonError::UnexpectedByte { found, offset }, None => JsonError::UnexpectedEof };
        match self.phase {
            0 if byte == Some(b'[') => { self.offset += 1; self.phase = 1; },
            1 if byte == Some(b']') => { self.offset += 1; self.phase = 17; },
            1 | 2 if byte == Some(b'[') => { if self.limits.maximum_items < 2 { return Err(invalid().into()); } self.rows_seen = self.rows_seen.checked_add(1).filter(|n| *n <= self.limits.maximum_items).ok_or_else(invalid)?; self.offset += 1; self.phase = 3; },
            3 if byte == Some(b'"') => { self.key_start = self.offset; self.token = Some(JsonStringTokenCursor::new(self.offset, self.source_len, self.limits, 2, self.limits.maximum_allocation_bytes)?); self.token_seen = self.offset; self.phase = 4; },
            9 if byte == Some(b',') => { self.offset += 1; self.phase = 10; },
            10 if byte == Some(b'"') => { self.uri_start = self.offset; let uri_limits = JsonReadLimits { maximum_allocation_bytes: self.source_len, ..self.limits }; self.token = Some(JsonStringTokenCursor::new(self.offset, self.source_len, uri_limits, 2, self.source_len)?); self.token_seen = self.offset; self.phase = 11; },
            12 if byte == Some(b']') => { self.offset += 1; self.phase = 13; },
            15 if byte == Some(b',') => { self.offset += 1; self.phase = 2; },
            15 if byte == Some(b']') => { self.offset += 1; self.phase = 17; },
            17 if byte.is_none() => { self.phase = 20; return Ok(RetainedCloneStep::Complete(moved(demand))); },
            17 => return Err(JsonError::TrailingData(self.offset)),
            _ => return Err(bad()),
        }
        Ok(RetainedCloneStep::Progress(moved(demand)))
    }
    pub fn cancel(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(invalid()); }
        if !self.pending.terminal_is_empty() { self.pending.next_demand(body) } else if !self.key.terminal_is_empty() { self.key.next_demand(body) } else if !self.member.terminal_is_empty() { self.member.next_demand(body) } else if !self.rows.terminal_is_empty() { self.rows.next_demand(body) } else { self.shared.next_demand(body) }
    }
    /// ⛽️ Quotes the same selected retirement owner and body.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(invalid()); }
        if !self.pending.terminal_is_empty() { self.pending.next_computational_work(body) } else if !self.key.terminal_is_empty() { self.key.next_computational_work(body) } else if !self.member.terminal_is_empty() { self.member.next_computational_work(body) } else if !self.rows.terminal_is_empty() { self.rows.next_computational_work(body) } else { self.shared.next_computational_work(body) }
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        if !self.closing { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        if !self.pending.terminal_is_empty() { self.pending.step(body, effect) } else if !self.key.terminal_is_empty() { self.key.step(body, effect) } else if !self.member.terminal_is_empty() { self.member.step(body, effect) } else if !self.rows.terminal_is_empty() { self.rows.step(body, effect) } else { self.shared.step(body, effect) }
    }
    pub fn terminal_is_empty(&self) -> bool { self.pending.terminal_is_empty() && self.key.terminal_is_empty() && self.member.terminal_is_empty() && self.rows.terminal_is_empty() && self.shared.terminal_is_empty() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🧱️roster/🦀️.rs"]
mod roster;
pub use roster::MountedRasterRoster;
