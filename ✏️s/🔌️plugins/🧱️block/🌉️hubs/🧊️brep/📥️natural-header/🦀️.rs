//! 📥️ Funded archive BRep admission over the unchanged original natural-file source.

use super::{parse_source_header, SourceCarrierHeader, SOURCE_CARRIER_HEADER_BYTES};
use super::carrier::{MAX_SOURCE_ID_BYTES, MAX_SOURCE_ID_CHARACTERS};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use semio_plugin::original_media::{natural_source::NaturalPagedRead, with_picker_original_effect};

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
fn demand<T>() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<T>(), depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }

/// 🪢️ Owns the sole reader until the same source is rewound or returned for retirement.
pub struct NaturalBrepHeader<const N: usize> {
    binding: OriginalSourceBinding,
    reader: Option<NaturalPagedRead<N>>,
    prefix: [u8; SOURCE_CARRIER_HEADER_BYTES + MAX_SOURCE_ID_BYTES],
    read: usize,
    header: Option<SourceCarrierHeader>,
    checked: usize,
    characters: usize,
    non_whitespace: bool,
    ready: bool,
}

impl<const N: usize> NaturalBrepHeader<N> {
    /// 🌱️ Admits an untouched reader under its original Source and funded move.
    pub fn admit(input: &mut Option<NaturalPagedRead<N>>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(ValueError::invariant("natural BRep header output occupied").into()); }
        let reader = input.as_ref().ok_or_else(|| ValueError::invariant("natural BRep reader missing"))?;
        reader.validate(cx)?;
        if reader.position() != 0 { return Err(ValueError::invariant("natural BRep reader is not at its beginning").into()); }
        if cx.is_cancelled() { return Ok(false); }
        let binding = OriginalSourceBinding::borrow(cx);
        with_picker_original_effect(cx, |effect| {
            let d = demand::<(Option<NaturalPagedRead<N>>, Option<Self>)>();
            if !effect.funds(d, 1)? { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(ValueError::invariant("natural BRep admission is unfunded")); }
            *output = Some(Self { binding, reader: input.take(), prefix: [0; SOURCE_CARRIER_HEADER_BYTES + MAX_SOURCE_ID_BYTES], read: 0, header: None, checked: 0, characters: 0, non_whitespace: false, ready: false });
            Ok(progress(d))
        })?;
        Ok(output.is_some())
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) { return Err(ValueError::invariant("natural BRep caller changed").into()); }
        Ok(())
    }

    /// ⏭️ Reads bounded fragments and validates one complete UTF-8 scalar per funded turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.ready { return Ok(true); }
        let target = self.header.map_or(SOURCE_CARRIER_HEADER_BYTES, |h| SOURCE_CARRIER_HEADER_BYTES + h.source_id_bytes);
        if self.read < target {
            let reader = self.reader.as_mut().ok_or_else(|| ValueError::invariant("natural BRep reader returned"))?;
            let (mut quote, work) = reader.demand(target - self.read)?;
            let cursor = demand::<usize>();
            quote.copy_bytes = quote.copy_bytes.checked_add(cursor.copy_bytes).ok_or_else(|| ValueError::invariant("natural BRep read quote overflow"))?;
            quote.depth = quote.depth.max(cursor.depth);
            let work = work.checked_add(1).ok_or_else(|| ValueError::invariant("natural BRep read work overflow"))?;
            if cx.fuel_remaining() < work || cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(quote) {
                return Ok(false);
            }
            let mut paid = false;
            with_picker_original_effect(cx, |effect| {
                let d = cursor;
                if !effect.funds(d, 1)? { return Ok(Default::default()); }
                if !effect.performed(1)? { return Err(ValueError::invariant("natural BRep cursor is unfunded")); }
                paid = true; Ok(progress(d))
            })?;
            if !paid { return Ok(false); }
            if let Some(count) = reader.advance(&mut self.prefix[self.read..target], cx)? {
                if count == 0 { return Err(invalid("truncated BRep carrier").into()); }
                self.read += count;
            }
            return Ok(false);
        }
        if self.header.is_none() {
            let extent = self.reader.as_ref().ok_or_else(|| ValueError::invariant("natural BRep reader returned"))?.len()?;
            with_picker_original_effect(cx, |effect| {
                let d = demand::<Option<SourceCarrierHeader>>();
                if !effect.funds(d, 1)? { return Ok(Default::default()); }
                if !effect.performed(1)? { return Err(ValueError::invariant("natural BRep header is unfunded")); }
                self.header = Some(parse_source_header(&self.prefix[..self.read], extent).map_err(|_| invalid("invalid archive BRep carrier header"))?);
                Ok(progress(d))
            })?;
            return Ok(false);
        }
        let header = self.header.expect("checked header");
        let start = SOURCE_CARRIER_HEADER_BYTES + self.checked;
        with_picker_original_effect(cx, |effect| {
            let d = demand::<(usize, usize, bool, bool)>();
            if !effect.funds(d, 1)? { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(ValueError::invariant("natural BRep claim is unfunded")); }
            let bytes = &self.prefix[start..target];
            let width = match bytes[0] { 0..=0x7f => 1, 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => return Err(invalid("invalid BRep source ID")) };
            let scalar = std::str::from_utf8(bytes.get(..width).ok_or_else(|| invalid("truncated BRep source ID"))?).map_err(|_| invalid("invalid BRep source ID"))?.chars().next().ok_or_else(|| ValueError::invariant("empty BRep scalar"))?;
            let characters = self.characters + 1;
            let non_whitespace = self.non_whitespace || !scalar.is_whitespace();
            if characters > MAX_SOURCE_ID_CHARACTERS || (self.checked + width == header.source_id_bytes && !non_whitespace) { return Err(invalid("invalid BRep source ID")); }
            self.checked += width; self.characters = characters; self.non_whitespace = non_whitespace; self.ready = self.checked == header.source_id_bytes;
            Ok(progress(d))
        })?;
        Ok(self.ready)
    }

    /// 📏️ The checked unit, frame, and extents of the accepted source.
    pub fn header(&self) -> Option<SourceCarrierHeader> { self.header.filter(|_| self.ready) }
    /// 📐️ The exact Pack range in the unchanged whole-file blob.
    pub fn pack_range(&self) -> Option<std::ops::Range<usize>> { let h = self.header.filter(|_| self.ready)?; Some(h.pack_offset()..h.pack_offset().checked_add(h.pack_bytes)?) }
    /// 🏷️ The validated producer claim, not authenticated origin.
    pub fn source_id(&self) -> Option<&str> { let h = self.header.filter(|_| self.ready)?; std::str::from_utf8(&self.prefix[SOURCE_CARRIER_HEADER_BYTES..h.pack_offset()]).ok() }

    /// ⏪️ Rewinds and returns the original reader for the blob pipeline.
    pub fn take_reader(&mut self, output: &mut Option<NaturalPagedRead<N>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() { return Ok(false); }
        if !self.ready || output.is_some() { return Err(ValueError::invariant("natural BRep reader handoff is not ready").into()); }
        let reader = self.reader.as_mut().ok_or_else(|| ValueError::invariant("natural BRep reader returned"))?;
        if reader.position() != 0 && !reader.rewind(cx)? { return Ok(false); }
        with_picker_original_effect(cx, |effect| {
            let d = demand::<(Option<NaturalPagedRead<N>>, Option<NaturalPagedRead<N>>)>() ;
            if !effect.funds(d, 1)? { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(ValueError::invariant("natural BRep return is unfunded")); }
            *output = self.reader.take(); Ok(progress(d))
        })?;
        Ok(output.is_some())
    }

    /// 🎁️ Returns the owned source for paid retirement, including after cancellation or refusal.
    pub fn return_source(&mut self, output: &mut Option<ControlledRetirement<PagedBytes<N>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        self.reader.as_mut().ok_or_else(|| ValueError::invariant("natural BRep reader returned"))?.return_source(output, cx)
    }
}
