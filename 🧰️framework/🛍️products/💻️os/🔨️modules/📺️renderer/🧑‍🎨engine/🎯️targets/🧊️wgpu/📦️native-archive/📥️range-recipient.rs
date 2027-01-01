//! 📥️ A Source-paid resident Vec recipient for a verified native range handback.
use crate::range_handback::NativeRangeHandback;
use semio_framework_replication_mutation::{parse_byte_file_url, ByteReference};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, RetainedCloneClose};
use std::mem::{size_of, ManuallyDrop};
use std::sync::atomic::{AtomicU64, Ordering};

const FRAGMENT_BYTES: usize = 256;
static NEXT_BODY_OWNER: AtomicU64 = AtomicU64::new(1);

/// 🔖️ Names the locally complete verified range and its actual work Source turn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NativeRangeBodyIdentity {
    owner: u64,
    source: OriginalSourceTurnIdentity,
    file: ByteReference,
    from: u64,
    to: u64,
}

/// 🔏️ Proves that a specific verified range still resides in its paid recipient.
#[must_use]
pub struct NativeRangeCompletedBody<'a> {
    identity: NativeRangeBodyIdentity,
    bytes: &'a [u8],
}

const NATIVE_RANGE_FRAGMENT_MAXIMUM: usize = 256;

fn fragment_end(length: usize, offset: usize, maximum: usize) -> Option<usize> {
    if maximum == 0 || maximum > NATIVE_RANGE_FRAGMENT_MAXIMUM || offset >= length { return None; }
    Some(offset.checked_add(maximum)?.min(length))
}

/// 🧷️ A short borrowed fragment of the same completed paid range.
pub struct NativeRangeBodyFragment<'a> { bytes: &'a [u8] }

impl NativeRangeBodyFragment<'_> {
    /// 📄️ Borrows the fixed bounded fragment without transferring its owner.
    pub fn bytes(&self) -> &[u8] { self.bytes }
}

impl<'a> NativeRangeCompletedBody<'a> {
    /// 🔖️ Records the opaque body binding while an external actor query is pending.
    pub fn identity(&self) -> NativeRangeBodyIdentity { self.identity }

    /// 📏️ The exact number of verified bytes held in the recipient.
    pub fn len(&self) -> usize { self.bytes.len() }

    /// 🎯 Checks the exact root, full file size and requested half-open interval.
    pub fn matches(&self, file: ByteReference, from: u64, to: u64) -> bool {
        self.identity.file == file && self.identity.from == from && self.identity.to == to
            && to.checked_sub(from) == Some(self.bytes.len() as u64)
    }

    /// 🪪️ Checks this body's origin against the actual borrowed host effect.
    pub fn matches_source(&self, effect: &RetainedAllocationEffect<'_>) -> bool {
        effect.work_source_turn() == Some(self.identity.source)
    }

    /// 📄️ Pays bounded read work and borrows only from the actual original Source effect.
    pub fn fragment(&self, effect: &mut RetainedAllocationEffect<'_>, offset: usize, maximum: usize) -> Result<Option<NativeRangeBodyFragment<'a>>, ValueError> {
        if !self.matches_source(effect) { return Err(ValueError::invariant("native range fragment Source changed")); }
        let bytes: &'a [u8] = self.bytes;
        let Some(end) = fragment_end(bytes.len(), offset, maximum) else { return Ok(None) };
        let work = (end - offset) as u64;
        let demand = RetirementDemand { depth: 1, ..Default::default() };
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(None); }
        Ok(bytes.get(offset..end).map(|bytes| NativeRangeBodyFragment { bytes }))
    }

    /// 🔗️ Checks the source URL and interval named by the original packet.
    pub fn matches_url(&self, url: &str, from: u64, to: u64) -> bool {
        parse_byte_file_url(url).is_some_and(|file| self.matches(file, from, to))
    }
}

/// 🧺️ Owns the exact response vector until a separately authorized recipient takes it.
pub struct NativeRangeRecipient {
    owner: u64,
    source: OriginalSourceTurnIdentity,
    file: ByteReference,
    from: u64,
    to: u64,
    expected: usize,
    output: ManuallyDrop<Option<Vec<u8>>>,
    pending: usize,
    reserved: bool,
    failed: bool,
    retirement: RetainedCloneClose,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn demand(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

impl NativeRangeRecipient {
    /// 📏️ Quotes the empty resident recipient and its controls.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        let bytes = size_of::<Option<Self>>() + size_of::<Option<Vec<u8>>>();
        (demand(bytes), bytes as u64)
    }

    /// 🌱️ Binds a vacant recipient to the exact original Source and range.
    pub fn admit(handback: &NativeRangeHandback, slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if slot.is_some() { return Err(invalid("native range recipient slot is occupied")); }
        let source = effect.work_source_turn().ok_or_else(|| invalid("native range recipient has no original Source"))?;
        let (original, file, from, to) = handback.binding();
        if source != original || handback.offset() != 0 || handback.is_drained() { return Err(invalid("native range recipient source or cursor differs")); }
        let expected = handback.len();
        if expected == 0 || to.checked_sub(from) != Some(expected as u64) { return Err(invalid("native range recipient extent differs")); }
        let (d, work) = Self::admission_quote();
        if !effect.funds(d, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        let owner = NEXT_BODY_OWNER.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
            .map_err(|_| invalid("native range body owner identities exhausted"))?;
        *slot = Some(Self { owner, source, file, from, to, expected, output: ManuallyDrop::new(Some(Vec::new())), pending: 0, reserved: false, failed: false, retirement: RetainedCloneClose::default() });
        Ok(progress(d))
    }

    fn validate(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn() != Some(self.source) { return Err(invalid("native range recipient Source changed")); }
        if self.failed || !self.retirement.is_empty() { return Err(invalid("native range recipient is closing or failed")); }
        Ok(())
    }

    fn matches(&self, handback: &NativeRangeHandback) -> bool {
        handback.binding() == (self.source, self.file, self.from, self.to) && handback.len() == self.expected
    }

    /// 📐️ Quotes the one exact Vec backing allocation before any response byte moves.
    pub fn reserve_quote(&self) -> (RetirementDemand, u64) {
        (RetirementDemand { copy_bytes: size_of::<Option<Vec<u8>>>() + 2 * size_of::<bool>(), capacity_bytes: self.expected, depth: 1, ..Default::default() }, 1)
    }

    /// 🧱️ Allocates into the resident owner and records the actual allocator capacity.
    pub fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        if self.reserved { return Err(invalid("native range recipient already reserved")); }
        let (d, work) = self.reserve_quote();
        if effect.grant().maximum_release_bytes < self.expected || !effect.funds(d, work)? { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(invalid("native range allocation marker is occupied")); }
        if !effect.performed(work)? { return Ok(Default::default()); }
        let output = self.output.as_mut().ok_or_else(|| invalid("native range recipient output is absent"))?;
        *effect.actual() = Some(0);
        let result = output.try_reserve_exact(self.expected);
        let actual = output.capacity();
        *effect.actual() = Some(actual);
        let accepted = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
        if result.is_err() { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "native range response allocation failed").with_retained_progress(accepted)); }
        if actual > effect.grant().maximum_capacity_bytes || actual > effect.grant().maximum_release_bytes {
            self.failed = true;
            return Err(invalid("native range allocator exceeded its admitted capacity").with_retained_progress(accepted));
        }
        self.reserved = true;
        Ok(accepted)
    }

    /// 📐️ Quotes a staged fragment plus one paid copy or acknowledgement.
    pub fn next_quote(&self, handback: &NativeRangeHandback) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.matches(handback) || !self.reserved || self.failed || handback.is_drained() { return Err(invalid("native range recipient is not ready for this source")); }
        let output = self.output.as_ref().ok_or_else(|| invalid("native range recipient output is absent"))?;
        if output.len() != handback.offset().checked_add(self.pending).ok_or_else(|| invalid("native range pending extent overflow"))? {
            return Err(invalid("native range recipient and source offsets differ"));
        }
        let (stage, stage_work) = handback.prepare_quote();
        let (commit, commit_work) = NativeRangeHandback::fragment_commit_quote();
        let extra = (FRAGMENT_BYTES + size_of::<Vec<u8>>() + size_of::<usize>()).max(commit.copy_bytes + size_of::<usize>());
        let bytes = stage.copy_bytes.checked_add(extra).ok_or_else(|| invalid("native range response quote overflow"))?;
        let extra_work = (FRAGMENT_BYTES + extra) as u64 + commit_work;
        let work = stage_work.checked_add(extra_work).ok_or_else(|| invalid("native range response work overflow"))?;
        Ok((demand(bytes), work))
    }

    /// 👣️ Copies one fragment or acknowledges the previously copied exact fragment.
    pub fn step(&mut self, handback: &mut NativeRangeHandback, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        let (whole, work) = self.next_quote(handback)?;
        if effect.grant().maximum_items < 3 || !effect.funds(whole, work)? { return Ok(Default::default()); }
        let (stage, staged) = handback.prepare(effect)?;
        let Some(mut stage) = stage else { return Ok(staged); };
        let bytes = stage.bytes().ok_or_else(|| invalid("native range source fragment is absent").with_retained_progress(staged))?;
        let output = self.output.as_mut().ok_or_else(|| invalid("native range response is absent").with_retained_progress(staged))?;
        if self.pending == 0 {
            let count = bytes.len();
            if count == 0 || count > FRAGMENT_BYTES || output.len().checked_add(count).is_none_or(|end| end > self.expected || end > output.capacity()) {
                return Err(invalid("native range response fragment extent differs").with_retained_progress(staged));
            }
            let d = demand(count + size_of::<Vec<u8>>() + size_of::<usize>());
            let copy_work = d.copy_bytes as u64;
            if !effect.funds(d, copy_work).map_err(|error| error.with_retained_progress(staged))? { return Ok(staged); }
            if !effect.performed(copy_work).map_err(|error| error.with_retained_progress(staged))? { return Ok(staged); }
            output.extend_from_slice(bytes);
            self.pending = count;
            return staged.checked_add(progress(d));
        }
        let start = output.len().checked_sub(self.pending).ok_or_else(|| invalid("native range pending prefix differs").with_retained_progress(staged))?;
        let control = demand(size_of::<usize>());
        let check_work = self.pending as u64 + control.copy_bytes as u64;
        if !effect.funds(control, check_work).map_err(|error| error.with_retained_progress(staged))? { return Ok(staged); }
        if !effect.performed(check_work).map_err(|error| error.with_retained_progress(staged))? { return Ok(staged); }
        if bytes != &output[start..] { return Err(invalid("native range pending fragment changed").with_retained_progress(staged)); }
        let (done, committed) = stage.commit(effect).map_err(|error| {
            let total = staged.saturating_add(error.retained_progress());
            error.with_retained_progress(total)
        })?;
        if !done { return staged.checked_add(committed); }
        self.pending = 0;
        staged.checked_add(committed)?.checked_add(progress(control))
    }

    /// 📊️ Bytes retained privately in the response owner.
    pub fn copied(&self) -> usize { self.output.as_ref().map_or(0, Vec::len) }
    /// ⏳️ Bytes copied but not yet acknowledged by the original source.
    pub fn pending(&self) -> usize { self.pending }

    /// ✅️ The local byte/control transfer is complete; publication authority remains external.
    pub fn locally_complete(&self, handback: &NativeRangeHandback) -> bool {
        self.matches(handback) && self.reserved && !self.failed && self.retirement.is_empty()
            && self.pending == 0 && handback.is_drained() && self.output.as_ref().is_some_and(|bytes| bytes.len() == self.expected)
    }

    /// 🛑️ Borrows proof only after every copied fragment was acknowledged under this range's Source.
    pub fn completed_body<'a>(&'a self, handback: &'a NativeRangeHandback) -> Option<NativeRangeCompletedBody<'a>> {
        if !self.locally_complete(handback) { return None; }
        let bytes = self.output.as_deref()?;
        let identity = NativeRangeBodyIdentity { owner: self.owner, source: self.source, file: self.file, from: self.from, to: self.to };
        Some(NativeRangeCompletedBody { identity, bytes })
    }

    /// 📏️ Quotes the two resident Vec slot moves.
    pub fn take_quote() -> (RetirementDemand, u64) {
        let d = demand(2 * size_of::<Option<Vec<u8>>>());
        (d, d.copy_bytes as u64)
    }

    /// 📤️ Moves a complete Vec into a vacant resident slot after external authorization.
    pub fn take_into(&mut self, handback: &NativeRangeHandback, expected: NativeRangeBodyIdentity, output: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        if output.is_some() || self.completed_body(handback).is_none_or(|body| body.identity() != expected) {
            return Err(invalid("native range response identity differs or destination is occupied"));
        }
        let (d, work) = Self::take_quote();
        if !effect.funds(d, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        *output = self.output.take();
        Ok(progress(d))
    }

    /// 🏁️ Whether the resident vector and its retirement cursor are both closed.
    pub fn terminal_is_empty(&self) -> bool { self.output.is_none() && self.retirement.is_empty() }

    pub(crate) fn is_reserved(&self) -> bool { self.reserved }

    pub(crate) fn retirement_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let work = self.retirement.next_owner_work::<Vec<u8>>(self.output.is_some(), &None, body)?;
        Ok((self.retirement_demand(body)?, work))
    }

    /// 📏️ Quotes controlled cancellation or retirement of the exact resident vector.
    pub fn retirement_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<Vec<u8>>(self.output.is_some(), &None, body)
    }

    /// ♻️ Returns the resident response under its original Source without publishing it.
    pub fn retire_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if effect.work_source_turn() != Some(self.source) {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Err(invalid("native range retirement Source changed").into()) });
        }
        if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
        if self.output.is_some() {
            let turn = self.retirement.begin_granted(&mut self.output, effect);
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into) });
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) })
    }
}

impl semio_framework_value::retirement::RetireOwned for NativeRangeRecipient {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_ready(&self) -> bool { self.output.is_none() && self.retirement.is_empty() }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { (self.output.is_none() && self.retirement.is_empty()).then_some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

#[cfg(test)]
#[path = "native-range-fragment-tests.rs"]
mod fragment_tests;
