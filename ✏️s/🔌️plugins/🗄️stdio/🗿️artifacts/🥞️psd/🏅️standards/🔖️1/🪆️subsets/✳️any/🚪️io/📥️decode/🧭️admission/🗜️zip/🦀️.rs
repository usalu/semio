//! 🗜️ Funded zlib PSD/PSB merged-image decoding.
use super::{PsdColorMode, PsdError, PsdOwnedAdmission, PsdRawImage};
use semio_framework_deflate::{checksum::adler32_update, InflateRunBudget, Inflater, RetainedInflateCloseStep, RetainedInflateFundedError, RETAINED_INFLATE_WINDOW_BYTES};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::{RetireOwned, RetirementCursor, RetirementStep};
use std::mem::size_of;

struct PsdInflater(Inflater);
struct PsdInflaterRetirement { owner: Option<PsdInflater> }
impl RetireOwned for PsdInflater {
    type RetirementCursor = PsdInflaterRetirement;
    fn retirement_seed(self) -> Self::RetirementCursor { PsdInflaterRetirement { owner: Some(self) } }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<PsdInflaterRetirement>()) }
    fn controlled_retirement_supported() -> bool { true }
}
impl PsdInflaterRetirement {
    fn close_step(&mut self, _: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetirementStep {
        let grant = effect.grant(); let Some(owner) = self.owner.as_mut() else { return RetirementStep::Complete(0) };
        let demand = if owner.0.retained_terminal_is_empty() { RetirementDemand { depth: 1, ..Default::default() } } else { owner.0.retained_retirement_demands() };
        let remaining = match effect.remaining_work_units() { Ok(work) => work, Err(error) => return RetirementStep::Failure(error.into(), 0) };
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || remaining == 0 { return RetirementStep::BudgetExhausted }
        if owner.0.retained_terminal_is_empty() {
            match effect.performed(1) { Ok(true) => {}, Ok(false) => return RetirementStep::BudgetExhausted, Err(error) => return RetirementStep::Failure(error.into(), 0) }
            self.owner = None; return RetirementStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }, 1)
        }
        let step = owner.0.close_retained_step(grant.maximum_items, grant.maximum_release_bytes); let work = owner.0.last_retained_close_work();
        if work == 0 { return RetirementStep::BudgetExhausted }
        let released = match step { RetainedInflateCloseStep::Complete => 0, RetainedInflateCloseStep::Pending { released_bytes, .. } => released_bytes };
        match effect.performed(work) { Ok(true) => {}, Ok(false) => return RetirementStep::Failure(ValueError::literal(ValueRefusalKind::WorkLimit, "PSD inflater close exceeded its work").into(), u128::from(work)), Err(error) => return RetirementStep::Failure(error.into(), u128::from(work)) }
        RetirementStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: released, ..Default::default() }, u128::from(work))
    }
}
impl RetirementCursor for PsdInflaterRetirement {
    semio_framework_value::native_retirement_reply!();
    fn next_demand(&self, _: usize) -> Result<RetirementDemand, ValueError> { Ok(self.owner.as_ref().map_or(Default::default(), |owner| if owner.0.retained_terminal_is_empty() { RetirementDemand { depth: 1, ..Default::default() } } else { owner.0.retained_retirement_demands() })) }
    fn next_computational_work(&self, _: usize) -> Result<u64, ValueError> { Ok(1) }
    fn terminal_is_empty(&self) -> bool { self.owner.is_none() }
    fn next_close_byte_demand(&self) -> Option<usize> { Some(self.owner.as_ref().and_then(|owner| owner.0.next_retained_release_allocation_bytes()).unwrap_or(0)) }
    fn next_work_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}

/// 📊️ Bounded zlib composite progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdZipOwnedProgress { pub phase: u8, pub written: usize, pub total: usize, pub done: bool }

/// 📦️ A caller-funded zlib inflater, original PSD source and private RGBA output.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdZipOwnedJob {
    source: PsdOwnedAdmission, inflater: PsdInflater, start: usize, end: usize, read: usize, pending: Option<u8>,
    width: usize, pixels_count: usize, expected: usize, written: usize, expected_adler: u32, adler: u32,
    prediction: bool, previous: u8, pixels: Vec<u8>, phase: u8, faulted: bool, transferred: bool,
    last_items: usize, last_copy: usize, last_capacity: usize, work_failure: Option<ValueError>,
}
impl PsdZipOwnedJob {
    /// 🎟️ Takes an already framed original source after fixed zlib admission.
    pub fn new(source: PsdOwnedAdmission) -> Result<Self, (PsdError, PsdOwnedAdmission)> {
        let checked = (|| -> Result<(usize, usize, usize, usize, u32, bool, Inflater), PsdError> {
            if source.cancelled { return Err(PsdError::Cancelled) }
            if !source.composite_only || source.header.source_color_mode != PsdColorMode::Rgb || source.header.depth != 8 || !(3..=4).contains(&source.header.channels) { return Err(PsdError::Malformed("the ZIP RGB8 composite subset")) }
            let span = source.composite.ok_or(PsdError::Malformed("an unadmitted composite"))?;
            let resources = source.resources.ok_or(PsdError::Malformed("an unadmitted resource section"))?;
            if source.resource_at != resources.end - resources.start { return Err(PsdError::Malformed("unvalidated image resources")) }
            let bytes = &source.bytes[span.start..span.end]; if bytes.len() < 8 { return Err(PsdError::Truncated("the composite image")) }
            let compression = u16::from_be_bytes([bytes[0], bytes[1]]); if compression != 2 && compression != 3 { return Err(PsdError::UnsupportedCompression(compression)) }
            let cmf = bytes[2]; let flags = bytes[3];
            if cmf & 15 != 8 || cmf >> 4 > 7 || ((u16::from(cmf) << 8) | u16::from(flags)) % 31 != 0 || flags & 32 != 0 { return Err(PsdError::Malformed("a zlib stream")) }
            let width = source.header.width as usize; let pixels = width.checked_mul(source.header.height as usize).ok_or(PsdError::Malformed("the composite extent"))?;
            let expected = pixels.checked_mul(usize::from(source.header.channels)).ok_or(PsdError::Malformed("the composite extent"))?;
            let output = pixels.checked_mul(4).ok_or(PsdError::Malformed("the composite extent"))?;
            let retained = output.checked_add(expected.min(RETAINED_INFLATE_WINDOW_BYTES)).ok_or(PsdError::Malformed("the composite extent"))?;
            if retained as u64 > source.maximum_decoded_bytes { return Err(PsdError::Limit { what: "decoded bytes", requested: retained as u64, limit: source.maximum_decoded_bytes }) }
            let expected_adler = u32::from_be_bytes(bytes[bytes.len()-4..].try_into().unwrap());
            let history_limit = usize::try_from(source.maximum_decoded_bytes.saturating_sub(output as u64)).unwrap_or(usize::MAX).min(RETAINED_INFLATE_WINDOW_BYTES);
            let inflater = Inflater::try_new_retained(expected, history_limit).map_err(|_| PsdError::Limit { what: "inflate history", requested: expected as u64, limit: RETAINED_INFLATE_WINDOW_BYTES as u64 })?;
            Ok((span.start + 4, span.end - 4, width, expected, expected_adler, compression == 3, inflater))
        })();
        let (start, end, width, expected, expected_adler, prediction, inflater) = match checked { Ok(value) => value, Err(error) => return Err((error, source)) };
        let pixels_count = width * source.header.height as usize;
        Ok(Self { source, inflater: PsdInflater(inflater), start, end, read: 0, pending: None, width, pixels_count, expected, written: 0, expected_adler, adler: 1, prediction, previous: 0, pixels: Vec::new(), phase: 0, faulted: false, transferred: false, last_items: 0, last_copy: 0, last_capacity: 0, work_failure: None })
    }
    /// 📎️ Borrows the exact original encoded source.
    pub fn source_bytes(&self) -> &[u8] { self.source.bytes() }
    /// 📎️ Borrows private, potentially incomplete output.
    pub fn output(&self) -> &[u8] { &self.pixels }
    /// 📊️ Reports bounded inflate and output progress.
    pub fn progress(&self) -> PsdZipOwnedProgress { PsdZipOwnedProgress { phase: self.phase, written: self.written, total: self.expected, done: self.phase == 3 && !self.source.cancelled && !self.faulted && !self.transferred } }
    /// 📏️ Quotes the next output, history or inflater action.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.faulted || self.source.cancelled || self.transferred || self.phase == 3 { return Default::default() }
        match self.phase {
            0 => RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), capacity_bytes: self.pixels_count * 4, depth: 1, ..Default::default() },
            1 => RetirementDemand { copy_bytes: 4, depth: 1, ..Default::default() },
            2 if self.inflater.0.retained_history_funding_demand().is_some() => self.inflater.0.retained_history_funding_demand().unwrap().0,
            2 => RetirementDemand { copy_bytes: self.inflater.0.next_advance_copy_byte_demand() + size_of::<usize>() * 4 + 2, depth: 1, ..Default::default() },
            _ => Default::default(),
        }
    }
    /// 🧾️ Latest retained capacity and copy receipt, including failures.
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: self.last_items, copied_bytes: self.last_copy, retained_capacity_bytes: self.last_capacity, ..Default::default() } }
    fn remaining(&mut self, effect: &RetainedAllocationEffect<'_>) -> Result<u64, PsdError> {
        match effect.remaining_work_units() { Ok(work) => Ok(work), Err(error) => { self.work_failure = Some(error); self.faulted = true; Err(PsdError::Malformed("the ZIP work receipt")) } }
    }
    fn record(&mut self, effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<bool, PsdError> {
        match effect.performed(work) { Ok(allowed) => Ok(allowed), Err(error) => { self.work_failure = Some(error); self.faulted = true; Err(PsdError::Malformed("the ZIP work receipt")) } }
    }
    /// ▶️ Advances only while the original allocation and work effect admits it.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(PsdZipOwnedProgress, RetainedCloneProgress), PsdError> { self.advance_while(effect, &mut || true) }
    /// ⏱️ Stops before the next action when the caller's cancellation or deadline checkpoint closes.
    pub fn advance_while(&mut self, effect: &mut RetainedAllocationEffect<'_>, keep_going: &mut dyn FnMut() -> bool) -> Result<(PsdZipOwnedProgress, RetainedCloneProgress), PsdError> {
        self.last_items = 0; self.last_copy = 0; self.last_capacity = 0;
        if self.source.cancelled { return Err(PsdError::Cancelled) }
        if self.faulted || self.transferred { return Err(PsdError::Malformed("the ZIP output owner")) }
        let demand = self.next_demand(); let grant = effect.grant();
        let remaining = self.remaining(effect)?;
        if self.progress().done || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || remaining == 0 || !keep_going() { return Ok((self.progress(), self.last_turn_progress())) }
        if self.phase == 2 && self.inflater.0.retained_history_funding_demand().is_some() {
            if effect.actual().is_some() { return Ok((self.progress(), self.last_turn_progress())) }
            let turn = self.inflater.0.reserve_retained_history_funded(effect);
            let receipt = match turn.result { Ok(receipt) => receipt, Err(RetainedInflateFundedError::Allocation { progress, .. }) => { self.last_items = progress.copied_items; self.last_copy = progress.copied_bytes; self.last_capacity = progress.retained_capacity_bytes; self.faulted = true; return Err(PsdError::Limit { what: "inflate history", requested: demand.capacity_bytes as u64, limit: grant.maximum_capacity_bytes as u64 }) }, Err(RetainedInflateFundedError::Work(error)) => { self.work_failure = Some(error); self.faulted = true; return Err(PsdError::Malformed("the ZIP work receipt")) } };
            self.last_items = receipt.copied_items; self.last_copy = receipt.copied_bytes; self.last_capacity = receipt.retained_capacity_bytes;
            return Ok((self.progress(), receipt))
        }
        if self.phase == 2 {
            let available_work = remaining; if available_work < 2 { return Ok((self.progress(), self.last_turn_progress())) }
            let mut chunk = [0_u8; 256]; let probing = self.written == self.expected; let length = if probing { 1 } else { (self.expected - self.written).min(chunk.len()) };
            let overhead = size_of::<usize>() * 4 + 2;
            let budget = InflateRunBudget { actions: grant.maximum_items.min(256), copy_bytes: grant.maximum_copy_bytes, copy_overhead: overhead, work: available_work / 2, read_work: 0 };
            let input = &self.source.bytes[self.start + self.read..self.end];
            let (run, result) = self.inflater.0.advance_run(&mut self.pending, input, true, &mut chunk[..length], budget, keep_going);
            self.read += run.read; self.last_items = run.actions; self.last_copy = run.copy_bytes;
            if !probing && run.written != 0 {
                self.adler = adler32_update(self.adler, &chunk[..run.written]);
                for (offset, raw) in chunk[..run.written].iter().copied().enumerate() {
                    let index = self.written + offset; let channel = index / self.pixels_count; let pixel = index % self.pixels_count;
                    let value = if self.prediction && pixel % self.width != 0 { raw.wrapping_add(self.previous) } else { raw }; self.previous = value; self.pixels[pixel * 4 + channel] = value;
                }
                self.written += run.written;
            }
            let work = run.work + run.written as u64;
            if work != 0 && !self.record(effect, work)? { self.faulted = true; return Err(PsdError::Malformed("the ZIP work receipt")) }
            if result.is_err() || probing && run.written != 0 { self.faulted = true; return Err(PsdError::Malformed("a zlib stream")) }
            if run.done {
                if self.read != self.end - self.start || self.pending.is_some() || self.inflater.0.terminal_unused_bytes() != Some(0) || self.written != self.expected || self.adler != self.expected_adler { self.faulted = true; return Err(PsdError::Malformed("a zlib stream")) }
                self.phase = 3;
            }
            return Ok((self.progress(), self.last_turn_progress()))
        }
        if demand.capacity_bytes != 0 && effect.actual().is_some() { return Ok((self.progress(), self.last_turn_progress())) }
        if self.phase == 0 {
            if !self.record(effect, 1)? { return Ok((self.progress(), self.last_turn_progress())) }
            self.last_items = 1; self.last_copy = demand.copy_bytes;
            if self.pixels.try_reserve_exact(demand.capacity_bytes).is_err() { self.faulted = true; return Err(PsdError::Limit { what: "ZIP output memory", requested: demand.capacity_bytes as u64, limit: 0 }) }
            self.last_capacity = self.pixels.capacity(); *effect.actual() = Some(self.last_capacity);
            if self.last_capacity > grant.maximum_capacity_bytes { self.faulted = true; return Err(PsdError::Limit { what: "ZIP output capacity", requested: self.last_capacity as u64, limit: grant.maximum_capacity_bytes as u64 }) }
            self.phase = 1;
        } else {
            let limit = (self.pixels_count - self.pixels.len() / 4).min(grant.maximum_items).min(grant.maximum_copy_bytes / 4).min(remaining.min(256) as usize);
            while self.last_items < limit && keep_going() {
                if !self.record(effect, 1)? { break }
                self.pixels.extend_from_slice(&[0, 0, 0, 255]); self.last_items += 1; self.last_copy += 4;
            }
            if self.pixels.len() == self.pixels_count * 4 { self.phase = 2; }
        }
        Ok((self.progress(), self.last_turn_progress()))
    }
    /// 🛑️ Cancels while retaining source, output and inflater history for controlled close.
    pub fn cancel(&mut self) { self.source.cancel(); }
    /// 📤️ Transfers only a complete, checksum-verified image under a movement grant.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PsdRawImage, RetainedCloneProgress)>, PsdError> {
        if self.source.cancelled { return Err(PsdError::Cancelled) }
        if !self.progress().done { return Err(PsdError::Malformed("an incomplete ZIP composite")) }
        let grant = effect.grant(); let copy = size_of::<PsdRawImage>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || self.remaining(effect)? == 0 { return Ok(None) }
        if !self.record(effect, 1)? { return Ok(None) }
        let image = PsdRawImage { width: self.width as u32, height: self.source.header.height, pixels: std::mem::take(&mut self.pixels) }; self.transferred = true;
        Ok(Some((image, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
    }
}
