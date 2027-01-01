//! 📥️ Source-bound incremental verification of one caller-supplied byte-tree blob.
use super::{span, ByteTreeBoundedRead, ByteTreeBoundedReader, ByteTreeError, ByteTreeKind, ByteTreeLink, BYTE_CHUNK_BYTES, BYTE_FILE_MAXIMUM_BYTES};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;

const TURN_BYTES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State { Receiving, Verified, Rejected }

struct VerifierCore {
    link: ByteTreeLink,
    expected: usize,
    bytes: [u8; BYTE_CHUNK_BYTES],
    length: usize,
    hasher: semio_framework_hash::Hasher,
    state: State,
}

fn blob_length(link: &ByteTreeLink) -> Result<usize, ByteTreeError> {
    match link.kind {
        ByteTreeKind::Chunk { bytes } if (1..=BYTE_CHUNK_BYTES as u32).contains(&bytes) => Ok(bytes as usize),
        ByteTreeKind::Node { level, byte_size } if (1..=2).contains(&level) && byte_size > 0 && byte_size <= BYTE_FILE_MAXIMUM_BYTES && byte_size <= span(level) =>
            Ok(byte_size.div_ceil(span(level - 1)) as usize * 32),
        _ => Err(ByteTreeError::Size),
    }
}

impl VerifierCore {
    fn new(link: ByteTreeLink) -> Result<Self, ByteTreeError> {
        Ok(Self { expected: blob_length(&link)?, link, bytes: [0; BYTE_CHUNK_BYTES], length: 0, hasher: semio_framework_hash::Hasher::new(), state: State::Receiving })
    }

    fn append(&mut self, input: &[u8]) -> usize {
        if self.state != State::Receiving { return 0; }
        let count = input.len().min(TURN_BYTES).min(self.expected - self.length);
        let end = self.length + count;
        self.bytes[self.length..end].copy_from_slice(&input[..count]);
        self.hasher.update(&input[..count]);
        self.length = end;
        count
    }

    fn finish(&mut self) -> Result<bool, ByteTreeError> {
        if self.state != State::Receiving || self.length != self.expected { return Err(ByteTreeError::Length); }
        let valid = *self.hasher.finalize().as_bytes() == self.link.hash;
        self.state = if valid { State::Verified } else { State::Rejected };
        Ok(valid)
    }

    fn verified(&self) -> Option<&[u8]> {
        (self.state == State::Verified).then_some(&self.bytes[..self.length])
    }
}

/// 📐️ A bounded action and its complete Source demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteTreeVerifyAction { Input(usize), AwaitInput, InvalidInput, Finalize, Verified, Rejected }

/// 🪙️ A quoted physical move and work charge before one verifier action.
#[derive(Clone, Copy, Debug)]
pub struct ByteTreeVerifyQuote { pub action: ByteTreeVerifyAction, pub demand: RetirementDemand, pub work: u64 }

/// 🔐️ Owns one supplied blob and binds every verification step to the original Source turn.
pub struct ByteTreeReceiptVerifier {
    turn: OriginalSourceTurnIdentity,
    core: VerifierCore,
}

/// 🪢️ A verified frontier stage bound to the same Source turn as its retained bytes.
pub struct ByteTreeReceiptRangeStep<'a, 'b> {
    turn: OriginalSourceTurnIdentity,
    staged: Option<ByteTreeBoundedRead<'a, 'b>>,
}

impl ByteTreeReceiptRangeStep<'_, '_> {
    /// 📤️ Borrows the verified requested intersection while its source owner remains resident.
    pub fn output(&self) -> Option<&[u8]> { self.staged.as_ref().and_then(ByteTreeBoundedRead::output) }

    /// 📏️ Quotes the fixed frontier commit and stage withdrawal.
    pub fn commit_quote(&self) -> (RetirementDemand, u64) {
        let bytes = 3 * std::mem::size_of::<Option<ByteTreeBoundedRead<'static, 'static>>>() + std::mem::size_of::<usize>();
        (demand(bytes), bytes as u64)
    }

    /// ✅️ Commits only under the original Source; denial keeps this stage retryable.
    pub fn commit(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if effect.work_source_turn() != Some(self.turn) { return Err(invalid("byte range original Source turn changed")); }
        if self.staged.is_none() { return Err(invalid("byte range stage is already committed")); }
        let (d, work) = self.commit_quote();
        if !effect.funds(d, work)? { return Ok((false, Default::default())); }
        if !effect.performed(work)? { return Err(invalid("byte range commit is unfunded")); }
        self.staged.take().ok_or_else(|| invalid("byte range stage disappeared").with_retained_progress(progress(d)))?.commit();
        Ok((true, progress(d)))
    }
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn demand(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn progress(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

impl ByteTreeReceiptVerifier {
    /// 📏️ Computes the exact valid physical blob length before opening a source.
    pub fn expected_len(link: &ByteTreeLink) -> Result<usize, ByteTreeError> { blob_length(link) }

    /// 📏️ Quotes the fixed storage owner and its physical move.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        let bytes = std::mem::size_of::<Self>();
        (demand(bytes), bytes as u64)
    }

    /// 🌱️ Admits a shaped link only under its actual original Source turn.
    pub fn admit(link: ByteTreeLink, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        blob_length(&link).map_err(|_| invalid("byte verifier link shape is invalid"))?;
        let turn = effect.work_source_turn().ok_or_else(|| invalid("byte verifier requires its original Source turn"))?;
        let (d, work) = Self::admission_quote();
        if !effect.funds(d, work)? { return Ok((None, Default::default())); }
        if !effect.performed(work)? { return Err(invalid("byte verifier admission is unfunded")); }
        let core = VerifierCore::new(link).map_err(|_| invalid("byte verifier link shape changed"))?;
        Ok((Some(Self { turn, core }), progress(d)))
    }

    fn validate(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn() != Some(self.turn) { return Err(invalid("byte verifier original Source turn changed")); }
        Ok(())
    }

    /// 📐️ Quotes one copy-and-hash fragment or final verification without touching input.
    pub fn quote(&self, available: usize) -> ByteTreeVerifyQuote {
        let (action, bytes, work) = match self.core.state {
            State::Verified => (ByteTreeVerifyAction::Verified, 0, 0),
            State::Rejected => (ByteTreeVerifyAction::Rejected, 0, 0),
            State::Receiving if available > self.core.expected - self.core.length => (ByteTreeVerifyAction::InvalidInput, 0, 0),
            State::Receiving if self.core.length == self.core.expected => {
                let bytes = std::mem::size_of::<State>() + 32;
                (ByteTreeVerifyAction::Finalize, bytes, (std::mem::size_of::<semio_framework_hash::Hasher>() + 32) as u64)
            }
            State::Receiving if available == 0 => (ByteTreeVerifyAction::AwaitInput, 0, 0),
            State::Receiving => {
                let count = available.min(TURN_BYTES).min(self.core.expected - self.core.length);
                let bytes = count + std::mem::size_of::<semio_framework_hash::Hasher>() + std::mem::size_of::<usize>();
                (ByteTreeVerifyAction::Input(count), bytes, count as u64 + 1)
            }
        };
        ByteTreeVerifyQuote { action, demand: if work == 0 { Default::default() } else { demand(bytes) }, work }
    }

    /// ⏭️ Performs at most one funded fragment or final comparison.
    pub fn step(&mut self, input: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<(usize, RetainedCloneProgress), ValueError> {
        self.validate(effect)?;
        let quote = self.quote(input.len());
        if quote.action == ByteTreeVerifyAction::InvalidInput { return Err(invalid("byte verifier input exceeds its exact blob length")); }
        if quote.work == 0 || !effect.funds(quote.demand, quote.work)? { return Ok((0, Default::default())); }
        if !effect.performed(quote.work)? { return Err(invalid("byte verifier action is unfunded")); }
        let used = match quote.action {
            ByteTreeVerifyAction::Input(count) => {
                let used = self.core.append(input);
                if used != count { return Err(invalid("byte verifier input changed").with_retained_progress(progress(quote.demand))); }
                used
            }
            ByteTreeVerifyAction::Finalize => {
                self.core.finish().map_err(|_| invalid("byte verifier completion changed").with_retained_progress(progress(quote.demand)))?;
                0
            }
            _ => return Err(invalid("byte verifier action changed").with_retained_progress(progress(quote.demand))),
        };
        Ok((used, progress(quote.demand)))
    }

    /// 📏️ Quotes an exact-link frontier stage without hashing the verified owner again.
    pub fn handoff_quote(&self, reader: &ByteTreeBoundedReader) -> Result<(RetirementDemand, u64), ValueError> {
        if self.core.verified().is_none() || reader.next() != Some(self.core.link) {
            return Err(invalid("byte range requires its verified exact next link"));
        }
        let bytes = 3 * std::mem::size_of::<ByteTreeReceiptRangeStep<'static, 'static>>();
        Ok((demand(bytes), self.core.expected as u64 + bytes as u64))
    }

    /// 🪢️ Stages one paid frontier step from the retained verified owner.
    pub fn prepare_handoff<'a, 'b>(&'b self, reader: &'a mut ByteTreeBoundedReader, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<ByteTreeReceiptRangeStep<'a, 'b>>, RetainedCloneProgress), ValueError> {
        self.validate(effect)?;
        let (d, work) = self.handoff_quote(reader)?;
        if !effect.funds(d, work)? { return Ok((None, Default::default())); }
        if !effect.performed(work)? { return Err(invalid("byte range handoff is unfunded")); }
        let bytes = self.core.verified().ok_or_else(|| invalid("byte range verified owner disappeared").with_retained_progress(progress(d)))?;
        let staged = reader.prepare_verified(bytes).map_err(|_| invalid("byte range verified topology changed").with_retained_progress(progress(d)))?;
        Ok((Some(ByteTreeReceiptRangeStep { turn: self.turn, staged: Some(staged) }), progress(d)))
    }

    /// 📤️ Borrows the retained original bytes only after the complete address check.
    pub fn verified(&self) -> Option<&[u8]> { self.core.verified() }

    /// 🔗️ Names the exact link checked by this owner.
    pub fn link(&self) -> ByteTreeLink { self.core.link }
}

impl semio_framework_value::retirement::RetireOwned for ByteTreeReceiptVerifier {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
