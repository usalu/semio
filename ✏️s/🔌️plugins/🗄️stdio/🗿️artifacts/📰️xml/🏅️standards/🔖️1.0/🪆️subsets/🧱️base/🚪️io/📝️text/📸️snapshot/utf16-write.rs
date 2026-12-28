//! 🪡️ Paid UTF-16 to UTF-8 transfer into an already reserved original output.

use super::{Utf16Decoder, Utf16Order};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedUtf8Buffer, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 🧵️ Borrows one immutable byte owner and appends no more than one source byte per paid step.
#[derive(Clone, Copy, Debug)]
pub struct Utf16Write {
    source: usize,
    length: usize,
    position: usize,
    decoder: Utf16Decoder,
    complete: bool,
}

impl Utf16Write {
    /// 🆕️ Binds the exact source allocation after any byte-order mark.
    pub fn new(source: &[u8], order: Utf16Order, skip: usize) -> Result<Self, ValueError> {
        if skip > source.len() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "UTF-16 input prefix exceeds source")); }
        Ok(Self { source: source.as_ptr() as usize, length: source.len(), position: skip, decoder: Utf16Decoder::new(order), complete: false })
    }

    /// 🏁️ Whether every input byte and the final surrogate state were accepted.
    pub fn complete(&self) -> bool { self.complete }

    /// 📏️ Quotes fixed state, one source byte and at most one four-byte output scalar.
    pub fn demand(&self, sink: &RetainedUtf8Buffer) -> Result<RetirementDemand, ValueError> {
        let fixed = 2 * size_of::<Self>() + 1;
        let append = if self.position < self.length { sink.append_demand("😀", 0)? } else { RetirementDemand::default() };
        Ok(RetirementDemand { copy_bytes: fixed.saturating_add(append.copy_bytes), depth: 1, ..Default::default() })
    }

    /// ▶️ Revalidates source custody and performs one funded byte or finalization.
    pub fn step(&mut self, source: &[u8], sink: &mut RetainedUtf8Buffer, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if source.as_ptr() as usize != self.source || source.len() != self.length { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 source owner changed")); }
        if self.complete { return Ok(Default::default()); }
        let demand = self.demand(sink)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        let fixed = 2 * size_of::<Self>() + 1;
        let mut next = self.decoder;
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: fixed, ..Default::default() };
        if self.position == self.length {
            next.finish().map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "invalid UTF-16 input").with_retained_progress(progress))?;
            self.decoder = next;
            self.complete = true;
            return Ok(progress);
        }
        next.push(source[self.position]).map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "invalid UTF-16 input").with_retained_progress(progress))?;
        if let Some(character) = next.pop() {
            let mut bytes = [0; 4];
            let encoded = character.encode_utf8(&mut bytes);
            let written = sink.append(encoded, 0, effect.grant()).map_err(|error| error.with_retained_progress(progress))?;
            if written.end_byte != encoded.len() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 output grant changed").with_retained_progress(progress)); }
            progress.copied_bytes = progress.copied_bytes.saturating_add(written.progress.copied_bytes);
        }
        self.decoder = next;
        self.position += 1;
        Ok(progress)
    }
}
