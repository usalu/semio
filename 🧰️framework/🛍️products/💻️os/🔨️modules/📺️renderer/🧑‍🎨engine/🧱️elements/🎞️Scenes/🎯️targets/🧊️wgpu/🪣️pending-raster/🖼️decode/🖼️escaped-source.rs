//! 🖼️ Funded incremental decoding of one authenticated JSON raster URI.

use super::RasterDecodeMime;
use semio_framework_pack_json::{JsonError, JsonReadLimits, JsonStringTokenCursor};
use semio_framework_value::{
    native_decoding::NativeDecodeControl,
    paged::{PagedUtf8, PagedUtf8AppendCursor},
    retirement::controlled::ControlledRetirement,
    ErasedSnapshotRetirement, OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant,
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll,
    RetirementDemand, SharedUtf8, ValueError,
};
use semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity;
use std::{mem::size_of, ops::Range};

type Text = PagedUtf8<{ usize::MAX }>;

/// 🧵️ Holds the source lease, token cursor, stable scratch and paged decoded bytes.
pub struct EscapedRasterSource {
    source: ControlledRetirement<SharedUtf8>,
    generation: u64,
    issuer: OriginalSourceTurnIssuerIdentity,
    range: Range<usize>,
    expected: usize,
    token: JsonStringTokenCursor,
    token_seen: usize,
    scratch: [u8; 256],
    written: usize,
    token_done: bool,
    append: PagedUtf8AppendCursor,
    output: ControlledRetirement<Text>,
    boxed: ControlledRetirement<Box<Text>>,
    failure: Option<ControlledRetirement<JsonError>>,
    address: Option<usize>,
    ready: bool,
    taken: bool,
    mime: Option<RasterDecodeMime>,
    closing: bool,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn progress(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
fn turn(result: Result<RetainedCloneStep, OriginalRetirementFailure>, work: u128) -> OriginalRetirementPoll {
    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
}

impl EscapedRasterSource {
    /// 🌱️ Retains the exact original JSON allocation before exposing a stable owner.
    pub fn admit(source: &SharedUtf8, generation: u64, range: Range<usize>, decoded: usize, limits: JsonReadLimits, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, JsonError> {
        if !source.has_owner() || range.start >= range.end || source.as_str().get(range.clone()).is_none() {
            return Err(invalid("escaped raster source range changed").into());
        }
        let issuer = effect.work_source_turn().ok_or_else(|| invalid("escaped raster requires original source turn"))?.issuer();
        let token_seen = range.start;
        let token = JsonStringTokenCursor::new(range.start, source.len(), limits, 2, decoded)?;
        let bytes = size_of::<Option<Self>>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 2)? { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let (lease, mut receipt) = source.admit_clone(effect).result?;
        receipt.copied_items = receipt.copied_items.max(1);
        receipt.copied_bytes = receipt.copied_bytes.checked_add(bytes).ok_or_else(|| invalid("escaped raster admission receipt overflow"))?;
        Ok(Some((Self {
            source: ControlledRetirement::retain(lease), generation, issuer, range, expected: decoded,
            token, token_seen, scratch: [0; 256], written: 0, token_done: false,
            append: PagedUtf8AppendCursor::default(), output: ControlledRetirement::retain(Text::default()), boxed: ControlledRetirement::empty(),
            failure: None, address: None, ready: false, taken: false, mime: None, closing: false,
        }, receipt)))
    }

    /// 🪪️ Returns only the original allocation and token range, never the decoded allocation.
    pub fn source_identity(&self) -> Option<(&SharedUtf8, u64, Range<usize>)> {
        Some((self.source.original()?, self.generation, self.range.clone()))
    }

    /// 👓️ Lends the decoded pages only after the entire original token is validated.
    pub fn decoded(&self) -> Option<&Text> {
        if self.ready && !self.closing && self.failure.is_none() { self.output.original() } else { None }
    }

    pub fn failed(&self) -> bool { self.failure.is_some() }

    pub fn selected_mime(&self) -> Option<RasterDecodeMime> { self.mime }

    /// 🏷️ Retains the validated MIME across boxing and offer turns.
    pub fn select_mime(&mut self, mime: RasterDecodeMime, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.ready || self.closing || self.mime.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.address != Some(self as *const Self as usize) { return Err(invalid("escaped raster MIME authority changed")); }
        let bytes = size_of::<Option<RasterDecodeMime>>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? || !effect.performed(1)? { return Ok(None); }
        self.mime = Some(mime);
        Ok(Some(progress(bytes)))
    }

    /// ▶️ Advances one token, page append, or append-retirement turn.
    pub fn advance(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let before = effect.performed_work();
        let pointer = self as *const Self as usize;
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.closing || self.taken || self.failure.is_some() || self.address.is_some_and(|original| original != pointer) {
            return turn(Err(invalid("escaped raster owner changed or is closing").into()), 0);
        }
        if self.ready { return turn(Ok(RetainedCloneStep::Complete(Default::default())), 0); }
        if self.address.is_none() {
            let bytes = size_of::<Option<usize>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            return match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                Ok(true) => { self.address = Some(pointer); turn(Ok(RetainedCloneStep::Progress(progress(bytes))), effect.performed_work() - before) }
                Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                Err(error) => turn(Err(error.into()), effect.performed_work() - before),
            };
        }
        if self.written != 0 {
            if self.append.complete {
                if !self.append.close_started() {
                    let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                    return match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                        Ok(true) => { self.append.begin_close(); turn(Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes))), effect.performed_work() - before) }
                        Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                        Err(error) => turn(Err(error.into()), effect.performed_work() - before),
                    };
                }
                if !self.append.terminal_is_empty() { return self.append.close_step(effect.grant().maximum_copy_bytes, effect); }
                let bytes = size_of::<PagedUtf8AppendCursor>() + size_of::<usize>();
                let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
                return match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                    Ok(true) => { self.append = PagedUtf8AppendCursor::default(); self.written = 0; turn(Ok(RetainedCloneStep::Progress(progress(bytes))), effect.performed_work() - before) }
                    Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                    Err(error) => turn(Err(error.into()), effect.performed_work() - before),
                };
            }
            let Ok(text) = std::str::from_utf8(&self.scratch[..self.written]) else { return turn(Err(invalid("escaped raster chunk is not UTF-8").into()), 0) };
            let Some(output) = self.output.original_mut() else { return turn(Err(invalid("escaped raster output is retiring").into()), 0) };
            let result = self.append.advance_funded(text, output, effect.grant().maximum_copy_bytes, effect);
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.result.map_err(OriginalRetirementFailure::from), work: result.work });
        }
        if self.token_done {
            if self.token.position() != self.range.end || self.token.decoded_bytes() != self.expected || self.output.original().map(Text::len) != Some(self.expected) {
                return turn(Err(invalid("escaped raster token extent changed").into()), 0);
            }
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            return match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                Ok(true) => { self.ready = true; turn(Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes))), effect.performed_work() - before) }
                Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                Err(error) => turn(Err(error.into()), effect.performed_work() - before),
            };
        }
        if self.token.position() != self.token_seen {
            let bytes = 2 * size_of::<usize>() + size_of::<bool>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            return match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                Ok(true) => { self.token_seen = self.token.position(); self.written = self.token.last_turn_written(); self.token_done = self.token.is_complete(); turn(Ok(RetainedCloneStep::Progress(progress(bytes))), effect.performed_work() - before) },
                Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                Err(error) => turn(Err(error.into()), effect.performed_work() - before),
            };
        }
        let overhead = size_of::<Option<ControlledRetirement<JsonError>>>();
        let token_copy = self.token.next_demand().copy_bytes;
        let grant = effect.grant();
        let multi = grant.maximum_items >= 2 && grant.maximum_copy_bytes >= overhead.saturating_add(token_copy);
        let bytes = if multi { overhead.saturating_add(token_copy) } else { overhead.max(token_copy) };
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
            Ok(true) => {},
            Ok(false) => return turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
            Err(error) => return turn(Err(error.into()), effect.performed_work() - before),
        }
        let Some(source) = self.source.original() else { return turn(Err(invalid("escaped raster source is retiring").into()), effect.performed_work() - before) };
        let result = if multi {
            let mut child = grant; child.maximum_items -= 1; child.maximum_copy_bytes -= overhead;
            self.token.advance(source.as_str(), &mut self.scratch, 256, control, &mut effect.nested(child))
        } else {
            self.token.advance(source.as_str(), &mut self.scratch, 1, control, effect)
        };
        match result.result {
            Ok(step) => turn(Ok(RetainedCloneStep::Progress(step.progress)), effect.performed_work() - before),
            Err(error) => {
                let mut receipt = self.token.last_turn_progress();
                self.failure = Some(ControlledRetirement::retain(error));
                if receipt != RetainedCloneProgress::default() {
                    receipt.copied_items = receipt.copied_items.saturating_add(1);
                    receipt.copied_bytes = receipt.copied_bytes.saturating_add(overhead);
                    if !multi { return turn(Err(invalid("escaped raster scalar failed after mutation").with_retained_progress(receipt).into()), effect.performed_work() - before); }
                    return turn(Ok(RetainedCloneStep::Progress(receipt)), effect.performed_work() - before);
                }
                turn(Ok(RetainedCloneStep::Progress(progress(overhead))), effect.performed_work() - before)
            },
        }
    }

    /// 📏️ Quotes the separately funded boxed page transfer.
    pub fn box_demand() -> (RetirementDemand, u64) {
        (RetirementDemand { copy_bytes: size_of::<Option<Text>>() + size_of::<Option<Box<Text>>>() + size_of::<bool>(), capacity_bytes: size_of::<Text>(), depth: 1, ..Default::default() }, 1)
    }

    /// 📦️ Funds the boxed page owner under the same retained custody.
    pub fn box_decoded(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.ready || self.taken || self.closing || self.output.original().is_none() || !self.boxed.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.address != Some(self as *const Self as usize) { return Err(invalid("escaped raster transfer authority changed")); }
        let bytes = size_of::<Option<Text>>() + size_of::<Option<Box<Text>>>() + size_of::<bool>();
        let capacity = size_of::<Text>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, capacity_bytes: capacity, depth: 1, ..Default::default() }, 1)? { return Ok(None); }
        if effect.actual().is_some() { return Err(invalid("escaped raster box allocation marker occupied")); }
        if !effect.performed(1)? { return Ok(None); }
        let text = self.output.take_original().ok_or_else(|| invalid("escaped raster pages already transferred"))?;
        *effect.actual() = Some(0);
        *self.boxed.original_slot_mut().ok_or_else(|| invalid("escaped raster box is retiring"))? = Some(Box::new(text));
        *effect.actual() = Some(capacity);
        self.taken = true;
        Ok(Some(RetainedCloneProgress { retained_capacity_bytes: capacity, ..progress(bytes) }))
    }

    /// 📤️ Lends the funded box slot to the exact original checked source.
    pub fn boxed_slot(&mut self, effect: &RetainedAllocationEffect<'_>) -> Result<Option<&mut Option<Box<Text>>>, ValueError> {
        if self.closing || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.address != Some(self as *const Self as usize) { return Err(invalid("escaped raster transfer authority changed")); }
        if !self.taken { return Ok(None); }
        Ok(self.boxed.original_slot_mut())
    }

    pub fn boxed_ready(&self) -> bool { self.taken && self.boxed.original().is_some() }
    pub fn boxed_attached(&self) -> bool { self.taken && self.boxed.original().is_none() }

    /// 🛑️ Starts the original bounded close without discarding either source.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.address.is_some_and(|original| original != self as *const Self as usize) { return Err(invalid("escaped raster close authority changed")); }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
        if self.closing { return Ok(Some(Default::default())); }
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
        self.closing = true;
        Ok(Some(progress(demand.copy_bytes)))
    }

    fn active_child(&self) -> Option<&dyn ErasedSnapshotRetirement> {
        if let Some(failure) = self.failure.as_ref() { if !failure.terminal_is_empty() { return Some(failure); } return None; }
        if !self.append.close_started() { return None; }
        if !self.append.terminal_is_empty() { return Some(&self.append); }
        if !self.boxed.terminal_is_empty() { return Some(&self.boxed); }
        if !self.output.terminal_is_empty() { return Some(&self.output); }
        if !self.source.terminal_is_empty() { return Some(&self.source); }
        None
    }

    fn active_child_mut(&mut self) -> Option<&mut dyn ErasedSnapshotRetirement> {
        if let Some(failure) = self.failure.as_mut() { if !failure.terminal_is_empty() { return Some(failure); } return None; }
        if !self.append.close_started() { return None; }
        if !self.append.terminal_is_empty() { return Some(&mut self.append); }
        if !self.boxed.terminal_is_empty() { return Some(&mut self.boxed); }
        if !self.output.terminal_is_empty() { return Some(&mut self.output); }
        if !self.source.terminal_is_empty() { return Some(&mut self.source); }
        None
    }

    /// 📏️ Quotes the selected child or fixed close transition.
    pub fn close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(child) = self.active_child() { return Ok((child.next_demand(body)?, child.next_computational_work(body)?)); }
        let bytes = if self.failure.is_some() { size_of::<Option<ControlledRetirement<JsonError>>>() } else if !self.append.close_started() { size_of::<bool>() } else { 0 };
        Ok((RetirementDemand { copy_bytes: bytes, depth: usize::from(bytes != 0), ..Default::default() }, u64::from(bytes != 0)))
    }

    pub fn requires_original_birth(&self) -> bool { self.active_child().is_some_and(|child| child.requires_original_birth()) }
    pub fn requires_original_control(&self) -> bool { self.active_child().is_some_and(|child| child.requires_original_control()) }
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        match self.active_child_mut() { Some(child) => child.close_original_birth_step(original, grant), None => turn(Err(invalid("escaped raster has no selected original birth").into()), 0) }
    }
    pub fn close_original_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.address.is_some_and(|address| address != self as *const Self as usize) { return turn(Err(invalid("escaped raster close authority changed").into()), 0); }
        match self.active_child_mut() { Some(child) => child.close_original_step(original, body, effect), None => self.close_step(body, effect) }
    }

    /// ♻️ Releases the same failure, append state, pages and source lease under original custody.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.address.is_some_and(|original| original != self as *const Self as usize) { return turn(Err(invalid("escaped raster close authority changed").into()), 0); }
        if let Some(failure) = self.failure.as_mut() {
            if !failure.terminal_is_empty() { return failure.step(body, effect); }
            let bytes = size_of::<Option<ControlledRetirement<JsonError>>>();
            let before = effect.performed_work();
            return match effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                Ok(true) => { self.failure = None; turn(Ok(RetainedCloneStep::Progress(progress(bytes))), effect.performed_work() - before) }
                Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                Err(error) => turn(Err(error.into()), effect.performed_work() - before),
            };
        }
        if !self.append.close_started() {
            let before = effect.performed_work();
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            return match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                Ok(true) => { self.append.begin_close(); turn(Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes))), effect.performed_work() - before) }
                Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                Err(error) => turn(Err(error.into()), effect.performed_work() - before),
            };
        }
        if !self.append.terminal_is_empty() { return self.append.close_step(body, effect); }
        if !self.boxed.terminal_is_empty() { return self.boxed.step(body, effect); }
        if !self.output.terminal_is_empty() { return self.output.step(body, effect); }
        if !self.source.terminal_is_empty() { return self.source.step(body, effect); }
        turn(Ok(RetainedCloneStep::Complete(Default::default())), 0)
    }

    pub fn close_started(&self) -> bool { self.closing }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.failure.is_none() && self.append.terminal_is_empty() && self.boxed.terminal_is_empty() && self.output.terminal_is_empty() && self.source.terminal_is_empty()
    }
}
