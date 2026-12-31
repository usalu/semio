//! 📇️ Bounded saved-head verification against one immutable committed History source.

use semio_framework_hash::Hasher;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
use protocol::codec::{HistoryReadLimits, OriginalWireSourceIdentity, RetainedWireByteSource};
use semio_os_history::{RetainedHistorySourceFrame, RetainedHistorySourceFrames};

#[path = "⏱️job.rs"]
mod job;
pub use job::{HistoryHeadJobStage, RetainedHistoryHeadJob};

const PREAMBLE: usize = 81;

/// 📇️ A verified state range, relative to the original source, and the edit prefix it covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifiedHistoryHead {
    source: OriginalWireSourceIdentity,
    state: (usize, usize),
    edits: usize,
    later_edits: usize,
}

impl VerifiedHistoryHead {
    pub fn source(&self) -> OriginalWireSourceIdentity { self.source }
    pub fn state(&self) -> (usize, usize) { self.state }
    pub fn edits(&self) -> usize { self.edits }
    /// ✅️ Whether this head covers every edit and transition in the verified committed span.
    pub fn is_exact_current(&self) -> bool { self.later_edits == 0 }
    pub fn later_edits(&self) -> usize { self.later_edits }
}

/// 🧭️ A missing or unusable optional head leaves the event history as the source of truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryHeadResult { Absent, Unusable, Current(VerifiedHistoryHead) }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Discover, Preamble, State, Header, Prefix, Transitions, Others, Done, Closing, Closed }

/// 🧾️ One retained, source-bound scanner. Its receipt must be received after every advancing turn.
pub struct RetainedHistoryHeadScan {
    source: OriginalWireSourceIdentity,
    control: (semio_framework_value::retained_clone::NativeAllocationIdentity, Option<u64>),
    range: (usize, usize),
    limits: HistoryReadLimits,
    phase: Phase,
    frames: Option<RetainedHistorySourceFrames>,
    frame: Option<RetainedHistorySourceFrame>,
    receipt: Option<(RetainedCloneGrant, RetainedCloneProgress)>,
    work: u64,
    head: Option<(usize, usize)>,
    others: usize,
    others_at_head: usize,
    edits: usize,
    transitions: usize,
    preamble: [u8; PREAMBLE],
    position: usize,
    covered_edits: usize,
    covered_transitions: usize,
    binding_expected: [u8; 32],
    state_expected: [u8; 32],
    state: (usize, usize),
    hash: Hasher,
    pending: Hasher,
    binding: Hasher,
    prefix: Option<[u8; 32]>,
    local_edits: usize,
    seen_doc: bool,
    result: Option<HistoryHeadResult>,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
fn digest(hash: &Hasher) -> [u8; 32] { *hash.finalize().as_bytes() }
fn read<S: RetainedWireByteSource + ?Sized>(source: &S, start: usize, output: &mut [u8]) -> Result<(), ValueError> {
    let mut filled = 0;
    while filled < output.len() {
        let at = start + filled;
        if let Some(prefix) = source.contiguous_prefix(at, output.len() - filled).filter(|prefix| !prefix.is_empty()) {
            let count = prefix.len().min(output.len() - filled);
            output[filled..filled + count].copy_from_slice(&prefix[..count]);
            filled += count;
        } else {
            output[filled] = source.byte_at(at).ok_or_else(|| invalid("history source byte is absent"))?;
            filled += 1;
        }
    }
    Ok(())
}
fn other(kind: u8) -> bool { matches!(kind, semio_os_history::REC_COMPOSITION | semio_os_history::REC_CONFLICT | semio_os_history::REC_VIEWER) }

impl RetainedHistoryHeadScan {
    /// 🌱️ Quotes the fixed receiving owner; no source bytes are inspected here.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 🎟️ Binds the exact immutable source and requested committed span.
    pub fn admit<S: RetainedWireByteSource + ?Sized>(source: &S, range: (usize, usize), limits: HistoryReadLimits, control: &NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<Option<Self>, ValueError> {
        limits.validate()?;
        let identity = source.original_source_identity();
        if range.0 > range.1 || range.1 > identity.extent || range.1 - range.0 < 32 { return Err(invalid("history head source range is invalid")); }
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, Self::birth_demand()) { return Ok(None); }
        Ok(Some(Self { source: identity, control: (control.ledger_identity(), control.retirement_recipient_identity()), range, limits, phase: Phase::Discover, frames: None, frame: None,
            receipt: Some((grant, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() })), work: 1,
            head: None, others: 0, others_at_head: 0, edits: 0, transitions: 0, preamble: [0; PREAMBLE], position: 0,
            covered_edits: 0, covered_transitions: 0, binding_expected: [0; 32], state_expected: [0; 32], state: (0, 0),
            hash: Hasher::new(), pending: Hasher::new(), binding: Hasher::new(), prefix: None, local_edits: 0, seen_doc: false, result: None }))
    }

    /// 📐️ A caller may offer any positive page budget; metadata steps require one item and depth.
    pub fn turn_upper_demand(&self, body: usize) -> RetirementDemand {
        let frame_bytes = self.frame.as_ref().is_some_and(|frame| {
            let kind = frame.kind();
            self.phase == Phase::Prefix && kind != protocol::REC_COMMIT || self.phase == Phase::Transitions && kind == semio_os_history::REC_TRANSITION || self.phase == Phase::Others && other(kind)
        });
        let source_bytes = frame_bytes || matches!(self.phase, Phase::Preamble | Phase::State | Phase::Header) || self.frames.as_ref().is_some_and(|frames| !frames.verified());
        RetirementDemand { copy_bytes: if source_bytes { body.min(4096).max(1) } else { 0 }, depth: 1, ..Default::default() }
    }

    /// 📐️ The exact demand under the original source and native control.
    pub fn demands<S: RetainedWireByteSource + ?Sized>(&self, source: &S, control: &NativeDecodeControl<'_>, body: usize) -> Result<RetirementDemand, ValueError> {
        self.validate(source)?;
        if self.receipt.is_some() || matches!(self.phase, Phase::Done | Phase::Closed) { return Ok(RetirementDemand::default()); }
        if self.frame.is_none() && !matches!(self.phase, Phase::Preamble | Phase::State | Phase::Header | Phase::Closing) {
            if let Some(frames) = &self.frames { return frames.demands(source, control, body); }
        }
        Ok(self.turn_upper_demand(body))
    }

    /// 🧾️ Receives the exact grant and progress of the last turn before another turn may start.
    pub fn take_receipt(&mut self) -> Option<(RetainedCloneGrant, RetainedCloneProgress)> { self.receipt.take() }
    /// ⏱️ Work units performed by the last turn, including byte hashing.
    pub fn last_work(&self) -> u64 { self.work }
    /// 📇️ The verified result is available only after all frame owners have closed.
    pub fn result(&self) -> Option<HistoryHeadResult> { if self.phase == Phase::Done && self.receipt.is_none() { self.result } else { None } }
    /// 🛑️ Requests bounded closure, retaining any unfinished frame owner.
    pub fn cancel(&mut self) { if !matches!(self.phase, Phase::Closed | Phase::Closing) { self.phase = Phase::Closing; if let Some(frames) = self.frames.as_mut() { frames.cancel(); } } }
    /// ✅️ The scanner can be dropped only after its own closure receipt is received.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed && self.frames.is_none() && self.frame.is_none() && self.receipt.is_none() }

    fn publish(&mut self, grant: RetainedCloneGrant, progress: RetainedCloneProgress) -> Result<(), ValueError> {
        self.work = u64::try_from(progress.copied_bytes.max(1)).unwrap_or(u64::MAX);
        self.receipt = Some((grant, progress));
        if !progress.fits(grant) { return Err(invalid("history head receipt exceeded the caller grant").with_retained_progress(progress)); }
        Ok(())
    }

    fn item(&mut self, grant: RetainedCloneGrant) -> Result<(), ValueError> { self.publish(grant, RetainedCloneProgress { copied_items: 1, ..Default::default() }) }
    fn finish(&mut self, result: HistoryHeadResult) { self.result = Some(result); self.phase = Phase::Done; }
    fn validate<S: RetainedWireByteSource + ?Sized>(&self, source: &S) -> Result<(), ValueError> {
        if source.original_source_identity() != self.source { Err(invalid("history head changed its original source")) } else { Ok(()) }
    }

    /// 🚶️ Advances one paid page or metadata action. Caller supplies a grant capped by its fuel and checks cancellation before each call.
    pub fn step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, control: &mut NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        self.work = 0;
        self.validate(source)?;
        if self.control != (control.ledger_identity(), control.retirement_recipient_identity()) { return Err(invalid("history head changed its receiving owner")); }
        if self.receipt.is_some() || matches!(self.phase, Phase::Done | Phase::Closed) || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(()); }
        if self.phase == Phase::Closing { return self.close_step(source, control, grant); }
        control.checkpoint()?;
        if matches!(self.phase, Phase::Preamble | Phase::State | Phase::Header) { return self.source_step(source, grant); }
        if self.frame.is_some() { return self.frame_step(source, grant); }
        if let Some(frames) = self.frames.as_mut() {
            if frames.terminal_is_empty() {
                self.frames = None;
                self.pass_complete();
                return self.item(grant);
            }
            if frames.is_ready() { frames.cancel(); }
            if frames.frame_is_receivable() {
                frames.take_frame_into(source, control, &mut self.frame, grant)?;
            } else if frames.verified() && frames.consumed_end() == self.range.1 {
                frames.close_step(source, control, grant)?;
            } else {
                let result = frames.step(source, control, grant);
                if let Some((issued, progress)) = frames.take_receipt() { self.publish(issued, progress)?; }
                return result.map(|_| ());
            }
            if let Some((issued, progress)) = frames.take_receipt() { self.publish(issued, progress)?; }
            return Ok(());
        }
        if let Some(mut frames) = RetainedHistorySourceFrames::admit(source, self.range, self.limits, control, grant)? {
            let (issued, progress) = frames.take_receipt().expect("admitted frames have a receipt");
            self.frames = Some(frames);
            self.publish(issued, progress)?;
        }
        Ok(())
    }

    fn pass_complete(&mut self) {
        match self.phase {
            Phase::Discover => match self.head {
                None => self.finish(HistoryHeadResult::Absent),
                Some((start, end)) if end.saturating_sub(start) < PREAMBLE || self.others != self.others_at_head => self.finish(HistoryHeadResult::Unusable),
                Some((start, _)) => { self.position = start; self.phase = Phase::Preamble; }
            },
            Phase::Prefix => match self.prefix {
                None => self.finish(HistoryHeadResult::Unusable),
                Some(prefix) => { self.binding = Hasher::new(); self.binding.update(&prefix); self.phase = Phase::Transitions; }
            },
            Phase::Transitions => self.phase = Phase::Others,
            Phase::Others => {
                let result = if digest(&self.binding) == self.binding_expected { HistoryHeadResult::Current(VerifiedHistoryHead { source: self.source, state: self.state, edits: self.covered_edits, later_edits: self.edits - self.covered_edits }) } else { HistoryHeadResult::Unusable };
                self.finish(result);
            }
            _ => {}
        }
    }

    fn source_step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        let (start, end) = match self.phase {
            Phase::Preamble => { let (start, _) = self.head.expect("head selected"); (start, start + PREAMBLE) },
            Phase::State => self.state,
            Phase::Header => (self.range.0, self.range.0 + 32),
            _ => unreachable!(),
        };
        let count = (end - self.position).min(grant.maximum_copy_bytes).min(4096);
        if count == 0 && self.position != end { return Ok(()); }
        let mut bytes = [0u8; 4096];
        read(source, self.position, &mut bytes[..count])?;
        if self.phase == Phase::Preamble { self.preamble[self.position - start..self.position - start + count].copy_from_slice(&bytes[..count]); } else { self.hash.update(&bytes[..count]); }
        self.position += count;
        if self.position == end {
            match self.phase {
                Phase::Preamble => {
                    let edits = u64::from_le_bytes(self.preamble[1..9].try_into().unwrap());
                    let transitions = u64::from_le_bytes(self.preamble[9..17].try_into().unwrap());
                    if self.preamble[0] != 1 || usize::try_from(edits).ok().is_none_or(|v| v > self.edits) || usize::try_from(transitions).ok() != Some(self.transitions) {
                        self.finish(HistoryHeadResult::Unusable);
                    } else {
                        self.covered_edits = edits as usize; self.covered_transitions = transitions as usize;
                        self.binding_expected.copy_from_slice(&self.preamble[17..49]); self.state_expected.copy_from_slice(&self.preamble[49..81]);
                        self.state = (end, self.head.unwrap().1); self.position = end; self.hash = Hasher::new(); self.phase = Phase::State;
                    }
                }
                Phase::State => if digest(&self.hash) != self.state_expected { self.finish(HistoryHeadResult::Unusable); } else { self.hash = Hasher::new(); self.position = self.range.0; self.phase = Phase::Header; },
                Phase::Header => { self.pending = Hasher::new(); self.pending.update(&digest(&self.hash)); self.position = 0; self.phase = Phase::Prefix; },
                _ => unreachable!(),
            }
        }
        self.publish(grant, RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })
    }

    fn frame_step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        let frame = self.frame.as_ref().unwrap();
        let kind = frame.kind();
        if self.phase == Phase::Discover {
            if kind == protocol::REC_EDIT { self.edits += 1; }
            if kind == semio_os_history::REC_TRANSITION { self.transitions += 1; }
            if other(kind) { self.others += 1; }
            if kind == semio_os_history::REC_HEAD { self.head = Some(frame.payload_range()); self.others_at_head = self.others; }
            self.frame = None;
            return self.item(grant);
        }
        if self.phase == Phase::Prefix && kind == protocol::REC_COMMIT {
            self.pending = { let mut next = Hasher::new(); next.update(&digest(&self.pending)); next };
            self.frame = None;
            return self.item(grant);
        }
        let selected = self.phase == Phase::Prefix || self.phase == Phase::Transitions && kind == semio_os_history::REC_TRANSITION || self.phase == Phase::Others && other(kind);
        if !selected { self.frame = None; return self.item(grant); }
        let range = if self.phase == Phase::Prefix { frame.original_range() } else { frame.payload_range() };
        if self.position < range.0 || self.position > range.1 { self.position = range.0; self.hash = Hasher::new(); }
        let count = (range.1 - self.position).min(grant.maximum_copy_bytes).min(4096);
        if count == 0 && self.position != range.1 { return Ok(()); }
        let mut bytes = [0u8; 4096];
        read(source, self.position, &mut bytes[..count])?;
        self.hash.update(&bytes[..count]); self.position += count;
        if self.position == range.1 {
            let hash = digest(&self.hash);
            if self.phase == Phase::Prefix {
                self.pending.update(&hash);
                if kind == protocol::REC_DOC { self.seen_doc = true; self.local_edits = 0; self.prefix = if self.covered_edits == 0 { Some(digest(&self.pending)) } else { None }; }
                if kind == protocol::REC_EDIT && self.seen_doc { self.local_edits += 1; if self.local_edits == self.covered_edits && self.prefix.is_none() { self.prefix = Some(digest(&self.pending)); } }
            } else { self.binding.update(&hash); }
            self.frame = None; self.position = 0;
        }
        self.publish(grant, RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })
    }

    /// ♻️ Closes the retained frames on the original retirement turn, even after cancellation.
    pub fn close_step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, control: &dyn NativeDecodeCloseControl, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        self.validate(source)?;
        if self.control != (control.ledger_identity(), control.retirement_recipient_identity()) { return Err(invalid("history head changed its retirement owner")); }
        if self.phase != Phase::Closing || self.receipt.is_some() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(()); }
        if let Some(frames) = self.frames.as_mut() {
            if !frames.terminal_is_empty() {
                frames.cancel();
                let result = frames.close_step(source, control, grant);
                if let Some((issued, progress)) = frames.take_receipt() { self.publish(issued, progress)?; }
                return result.map(|_| ());
            }
            self.frames = None;
        }
        self.frame = None; self.phase = Phase::Closed; self.item(grant)
    }
}

impl Drop for RetainedHistoryHeadScan { fn drop(&mut self) { assert!(self.terminal_is_empty() || std::thread::panicking(), "history head scanner abandoned its retained owner"); } }

/// 📐️ A verified state header and its original JSON position and Pack snapshot ranges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryHeadStateLayout {
    pub source: OriginalWireSourceIdentity,
    pub through: u64,
    pub revision: [u8; 32],
    pub position: (usize, usize),
    pub snapshot: (usize, usize),
    pub edits: usize,
}

/// 🪟️ A bounded parser for the fixed state header; position and snapshot stay in their verified source.
pub struct RetainedHistoryHeadStateLayout {
    head: VerifiedHistoryHead,
    control: (semio_framework_value::retained_clone::NativeAllocationIdentity, Option<u64>),
    version: u32,
    bytes: [u8; 52],
    offset: usize,
    result: Option<Option<HistoryHeadStateLayout>>,
    receipt: Option<(RetainedCloneGrant, RetainedCloneProgress)>,
    work: u64,
    closing: bool,
    closed: bool,
}

impl RetainedHistoryHeadStateLayout {
    /// 🌱️ Quotes the fixed source-bound state parser.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 🎟️ Admits only a head issued by the committed-span verifier.
    pub fn admit<S: RetainedWireByteSource + ?Sized>(head: VerifiedHistoryHead, version: u32, source: &S, control: &NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<Option<Self>, ValueError> {
        if source.original_source_identity() != head.source { return Err(invalid("history state changed its verified source")); }
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, Self::birth_demand()) { return Ok(None); }
        Ok(Some(Self { head, control: (control.ledger_identity(), control.retirement_recipient_identity()), version, bytes: [0; 52], offset: 0,
            result: None, receipt: Some((grant, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() })), work: 1, closing: false, closed: false }))
    }
    /// 📐️ Quotes one bounded fragment of the 52-byte state header.
    pub fn turn_upper_demand(body: usize) -> RetirementDemand { RetirementDemand { copy_bytes: body.min(52).max(1), depth: 1, ..Default::default() } }

    /// 📐️ The exact demand of the current header fragment or closure.
    pub fn demands(&self, body: usize) -> RetirementDemand {
        if self.receipt.is_some() || self.closed || self.result.is_some() && !self.closing { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: if self.closing { 0 } else { (52 - self.offset).min(body).max(1) }, depth: 1, ..Default::default() }
    }
    pub fn take_receipt(&mut self) -> Option<(RetainedCloneGrant, RetainedCloneProgress)> { self.receipt.take() }
    pub fn last_work(&self) -> u64 { self.work }
    /// 📤️ `Some(None)` means the optional head has an unknown or malformed state format.
    pub fn result(&self) -> Option<Option<HistoryHeadStateLayout>> { if self.receipt.is_none() { self.result } else { None } }
    pub fn cancel(&mut self) { self.closing = true; }
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.receipt.is_none() }
    /// ♻️ Closes the fixed header owner on its original retirement turn.
    pub fn close_step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, control: &dyn NativeDecodeCloseControl, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        if source.original_source_identity() != self.head.source || self.control != (control.ledger_identity(), control.retirement_recipient_identity()) { return Err(invalid("history state changed its retirement owner")); }
        if !self.closing || self.receipt.is_some() || self.closed || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(()); }
        self.closed = true; self.work = 1;
        self.receipt = Some((grant, RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        Ok(())
    }
    /// 🚶️ Copies one paid header fragment or closes its fixed metadata without reading source bytes.
    pub fn step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, control: &mut NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        self.work = 0;
        if source.original_source_identity() != self.head.source || self.control != (control.ledger_identity(), control.retirement_recipient_identity()) { return Err(invalid("history state changed its source or receiving owner")); }
        if self.receipt.is_some() || self.closed || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(()); }
        if self.closing { return self.close_step(source, control, grant); }
        if self.result.is_some() { return Ok(()); }
        control.checkpoint()?;
        let length = self.head.state.1 - self.head.state.0;
        let count = if length < 52 { 0 } else { (52 - self.offset).min(grant.maximum_copy_bytes) };
        if count == 0 && length >= 52 && self.offset != 52 { return Ok(()); }
        read(source, self.head.state.0 + self.offset, &mut self.bytes[self.offset..self.offset + count])?;
        self.offset += count;
        if length < 52 { self.result = Some(None); }
        else if self.offset == 52 {
            let version = u32::from_le_bytes(self.bytes[..4].try_into().unwrap());
            let through = u64::from_le_bytes(self.bytes[4..12].try_into().unwrap());
            let mut revision = [0; 32]; revision.copy_from_slice(&self.bytes[12..44]);
            let position_bytes = u64::from_le_bytes(self.bytes[44..52].try_into().unwrap());
            let position_start = self.head.state.0 + 52;
            let position_end = usize::try_from(position_bytes).ok().and_then(|length| position_start.checked_add(length)).filter(|end| *end <= self.head.state.1);
            self.result = Some(if version == self.version { position_end.map(|end| HistoryHeadStateLayout { source: self.head.source, through, revision, position: (position_start, end), snapshot: (end, self.head.state.1), edits: self.head.edits }) } else { None });
        }
        self.work = count.max(1) as u64;
        self.receipt = Some((grant, RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() }));
        Ok(())
    }
}

impl Drop for RetainedHistoryHeadStateLayout { fn drop(&mut self) { assert!(self.terminal_is_empty() || std::thread::panicking(), "history state layout abandoned its retained owner"); } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
