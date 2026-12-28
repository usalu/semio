//! 🚰️ Retained, bounded ZIP-entry decoding over caller-owned input and output slices.
use super::*;
use crate::{InflateRunBudget, Inflater, RetainedInflateAllocationError, RetainedInflateAllocationStep, RetainedInflateCloseStep, RETAINED_INFLATE_WINDOW_BYTES};

const MAX_BATCH_BYTES: usize = 64 * 1024;

/// 🚨️ A bounded entry's allocation-free decoding refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZipEntryDecodeError { Truncated, TrailingData, Crc, Inflate(DeflateError), InvalidBudget, Closed }

/// 🚪️ An indexed entry cannot be opened within the requested bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZipEntryOpenError { TooLarge, InvalidRange, Unvalidated, UnsupportedMethod(u16), Inflate(DeflateError) }

/// 🧾️ Exact effects of one bounded entry turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZipEntryProgress { pub actions: usize, pub copy_bytes: usize, pub work: u64, pub read: usize, pub written: usize, pub done: bool }

/// 🧭️ Owns decoding state only; the caller retains the immutable archive and output storage.
pub struct ZipEntryDecoder {
    range: std::ops::Range<usize>,
    method: u16,
    raw_len: usize,
    expected_crc: u32,
    read: usize,
    written: usize,
    crc: u32,
    pending: Option<u8>,
    inflater: Option<Inflater>,
    complete: bool,
    closing: bool,
    closed: bool,
    fault: Option<ZipEntryDecodeError>,
}

impl ZipArchive<'_> {
    /// 📍️ Admits a directory entry without copying its source or output bytes.
    pub fn entry_decoder(&self, header: &ZipEntryHeader, max_len: usize) -> Result<ZipEntryDecoder, ZipArchiveError> {
        let range = self.data_range(header)?;
        ZipEntryDecoder::from_index(range, header.method, header.raw_len as usize, header.crc, max_len).map_err(|error| match error {
            ZipEntryOpenError::TooLarge => ZipArchiveError::TooLarge(header.name.clone()),
            ZipEntryOpenError::InvalidRange => ZipArchiveError::Truncated("local member range"),
            ZipEntryOpenError::UnsupportedMethod(method) => ZipArchiveError::UnsupportedMethod(method),
            ZipEntryOpenError::Inflate(error) => ZipArchiveError::Inflate(header.name.clone(), error),
            ZipEntryOpenError::Unvalidated => ZipArchiveError::Truncated("entry data"),
        })
    }
}

impl ZipEntryDecoder {
    /// 📦️ Opens a member from a verified container index; the caller must supply the original payload range in order.
    pub fn from_index(range: std::ops::Range<usize>, method: u16, raw_len: usize, expected_crc: u32, max_len: usize) -> Result<Self, ZipEntryOpenError> {
        if range.start > range.end { return Err(ZipEntryOpenError::InvalidRange); }
        if raw_len > max_len { return Err(ZipEntryOpenError::TooLarge); }
        let inflater = match method {
            METHOD_STORED => None,
            METHOD_DEFLATED => Some(Inflater::try_new_retained(raw_len, RETAINED_INFLATE_WINDOW_BYTES).map_err(ZipEntryOpenError::Inflate)?),
            method => return Err(ZipEntryOpenError::UnsupportedMethod(method)),
        };
        Ok(Self { range, method, raw_len, expected_crc, read: 0, written: 0, crc: 0, pending: None, inflater, complete: false, closing: false, closed: false, fault: None })
    }

    /// 📍️ The original archive range whose next byte is `start + compressed_read()`.
    pub fn data_range(&self) -> std::ops::Range<usize> { self.range.clone() }
    pub fn compressed_read(&self) -> usize { self.read }
    /// 📏️ Bytes written so far, including provisional bytes written in a failing turn.
    pub fn decoded_len(&self) -> usize { self.written }
    /// ⛽️ Minimum one-action grant for the next turn; `None` means terminal, missing history/input/output, or invalid arithmetic.
    pub fn next_step_budget(&self, input_available: bool, output_available: bool, copy_overhead: usize, read_work: u64) -> Option<InflateRunBudget> {
        if self.closing || self.complete || self.fault.is_some() || self.next_allocation_bytes().is_some() || read_work > u64::MAX - 2 || copy_overhead.checked_add(std::mem::size_of::<Inflater>()).and_then(|value| value.checked_add(1)).is_none() { return None; }
        if self.method == METHOD_STORED && self.range.len() != self.raw_len { return Some(InflateRunBudget { actions: 1, copy_bytes: 0, copy_overhead, work: 1, read_work }); }
        if self.read < self.range.len() && !input_available && self.pending.is_none() { return None; }
        if self.written < self.raw_len && !output_available { return None; }
        let reads = input_available && self.read < self.range.len() && self.pending.is_none();
        let (copy_bytes, work) = match &self.inflater {
            Some(inflater) => (inflater.next_advance_copy_byte_demand().checked_add(copy_overhead)?.checked_add(1)?, 2u64.checked_mul(1u64.checked_add(if reads { read_work } else { 0 })?)?),
            None if self.range.is_empty() => (0, 1),
            None => (1usize.checked_add(copy_overhead)?, 2u64.checked_add(read_work)?),
        };
        Some(InflateRunBudget { actions: 1, copy_bytes, copy_overhead, work, read_work })
    }
    pub fn next_allocation_bytes(&self) -> Option<usize> { if self.closing || self.complete || self.fault.is_some() { None } else { self.inflater.as_ref().and_then(Inflater::next_retained_allocation_bytes) } }
    pub fn reserve_history(&mut self, maximum_bytes: usize) -> Result<RetainedInflateAllocationStep, RetainedInflateAllocationError> {
        if self.closing || self.complete || self.fault.is_some() { return Err(RetainedInflateAllocationError { kind: semio_framework_value::ValueRefusalKind::InvariantViolated, allocated_bytes: self.inflater.as_ref().map_or(0, Inflater::retained_allocated_bytes), reason: "terminal zip decoder cannot allocate" }); }
        match &mut self.inflater { Some(inflater) => inflater.reserve_retained_history(maximum_bytes), None => Ok(RetainedInflateAllocationStep::default()) }
    }

    /// 📐️ Quotes the next original retained-history funding action.
    pub fn history_funding_demand(&self) -> Option<(semio_framework_value::RetirementDemand, u64)> {
        if self.closing || self.complete || self.fault.is_some() { return None; }
        self.inflater.as_ref().and_then(Inflater::retained_history_funding_demand)
    }

    /// 🎟️ Reserves deflate history using the same original allocation and Work effect.
    pub fn reserve_history_funded(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress, crate::RetainedInflateFundedError> {
        if self.closing || self.complete || self.fault.is_some() { return semio_framework_value::RetainedWorkOutcome { result: Err(crate::RetainedInflateFundedError::Work(semio_framework_value::ValueError::invariant("terminal zip decoder cannot allocate"))), work: 0 }; }
        match &mut self.inflater { Some(inflater) => inflater.reserve_retained_history_funded(effect), None => semio_framework_value::RetainedWorkOutcome { result: Ok(Default::default()), work: 0 } }
    }

    fn fail(&mut self, error: ZipEntryDecodeError) -> ZipEntryDecodeError { self.fault = Some(error); error }

    /// ⏩️ Consumes the next contiguous compressed fragment and writes only to the caller's granted output.
    /// `input_complete` says no more source bytes exist after this fragment; the caller must supply the unchanged original range in order.
    /// Decoded output remains provisional until `done` and a successful result; even a failing call may touch the output slice.
    pub fn advance(&mut self, input: &[u8], input_complete: bool, output: &mut [u8], budget: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> (ZipEntryProgress, Result<(), ZipEntryDecodeError>) {
        let mut step = ZipEntryProgress::default();
        if self.closing { return (step, Err(ZipEntryDecodeError::Closed)); }
        if let Some(error) = self.fault { return (step, Err(error)); }
        if self.complete { step.done = true; return (step, Ok(())); }
        if budget.actions == 0 || budget.work == 0 || !continue_work() { return (step, Ok(())); }
        if budget.read_work > u64::MAX - 2 || budget.copy_overhead.checked_add(std::mem::size_of::<Inflater>()).and_then(|value| value.checked_add(1)).is_none() {
            let error = self.fail(ZipEntryDecodeError::InvalidBudget); return (step, Err(error));
        }
        if self.next_allocation_bytes().is_some() { return (step, Ok(())); }
        let remaining = self.range.len() - self.read;
        let supplied = input.len().min(remaining);
        if input_complete && supplied < remaining { let error = self.fail(ZipEntryDecodeError::Truncated); return (step, Err(error)); }
        let available = supplied.min(MAX_BATCH_BYTES);
        let input = &input[..available];
        if self.method == METHOD_STORED {
            if self.range.len() != self.raw_len { step.actions = 1; step.work = 1; let error = self.fail(ZipEntryDecodeError::Crc); return (step, Err(error)); }
            let work_per = 2u64.saturating_add(budget.read_work);
            let copy_per = 1usize.saturating_add(budget.copy_overhead);
            let count = available.min(output.len()).min(MAX_BATCH_BYTES).min(budget.actions).min(budget.copy_bytes / copy_per).min(usize::try_from(budget.work / work_per).unwrap_or(usize::MAX));
            if count > 0 {
                output[..count].copy_from_slice(&input[..count]);
                self.crc = crate::checksum::crc32_update(self.crc, &output[..count]);
                self.read += count; self.written += count;
                step.actions = count; step.copy_bytes = count * copy_per; step.work = count as u64 * work_per; step.read = count; step.written = count;
            }
            if self.read == self.range.len() {
                if count == 0 { step.actions = 1; step.work = 1; }
                if self.crc != self.expected_crc { let error = self.fail(ZipEntryDecodeError::Crc); return (step, Err(error)); }
                self.complete = true; step.done = true;
            }
            return (step, Ok(()));
        }
        let mut probe = [0u8; 1];
        let remaining_output = self.raw_len - self.written;
        let probing = remaining_output == 0;
        let destination = if probing { &mut probe[..] } else { let length = output.len().min(remaining_output).min(MAX_BATCH_BYTES); &mut output[..length] };
        let limited = InflateRunBudget { work: budget.work / 2, copy_overhead: budget.copy_overhead + 1, ..budget };
        let inflater = self.inflater.as_mut().expect("deflated decoder");
        let (run, result) = inflater.advance_run(&mut self.pending, input, available == remaining, destination, limited, continue_work);
        self.read += run.read;
        step.actions = run.actions; step.copy_bytes = run.copy_bytes; step.work = run.work + run.written as u64; step.read = run.read;
        if !probing && run.written != 0 {
            self.crc = crate::checksum::crc32_update(self.crc, &output[..run.written]);
            self.written += run.written; step.written = run.written;
        }
        if let Err(error) = result { let error = self.fail(ZipEntryDecodeError::Inflate(error)); return (step, Err(error)); }
        if probing && run.written != 0 { let error = self.fail(ZipEntryDecodeError::Inflate(DeflateError::OutputLimitExceeded)); return (step, Err(error)); }
        if run.done {
            if self.read != self.range.len() || self.pending.is_some() || inflater.terminal_unused_bytes() != Some(0) {
                let error = self.fail(ZipEntryDecodeError::TrailingData); return (step, Err(error));
            }
            if self.written != self.raw_len || self.crc != self.expected_crc { let error = self.fail(ZipEntryDecodeError::Crc); return (step, Err(error)); }
            self.complete = true; step.done = true;
        }
        (step, Ok(()))
    }

    /// 📐️ The next retained decoder close demand, excluding this fixed owner frame.
    pub fn close_demands(&self) -> semio_framework_value::RetirementDemand {
        self.inflater.as_ref().map_or_else(|| semio_framework_value::RetirementDemand { depth: usize::from(!self.closed), ..Default::default() }, Inflater::retained_retirement_demands)
    }
    /// ⏱️ Work spent by the most recent retained inflater close step.
    pub fn last_close_work(&self) -> u64 { self.inflater.as_ref().map_or(0, Inflater::last_retained_close_work) }

    /// 🧹️ The next retained history release, if its close phase has reached the physical backing.
    pub fn next_release_bytes(&self) -> Option<usize> { self.inflater.as_ref().and_then(Inflater::next_retained_release_allocation_bytes) }
    /// 🛑️ Cancels or retires the decoder through the original bounded close grant.
    pub fn close_step(&mut self, maximum_items: usize, maximum_bytes: usize) -> RetainedInflateCloseStep {
        self.closing = true;
        match &mut self.inflater {
            Some(inflater) => { let result = inflater.close_retained_step(maximum_items, maximum_bytes); self.closed = inflater.retained_terminal_is_empty(); result }
            None if maximum_items > 0 => { self.closed = true; RetainedInflateCloseStep::Complete }
            None => RetainedInflateCloseStep::Pending { released_items: 0, released_bytes: 0 },
        }
    }
    pub fn terminal_is_empty(&self) -> bool { self.closed }
}
