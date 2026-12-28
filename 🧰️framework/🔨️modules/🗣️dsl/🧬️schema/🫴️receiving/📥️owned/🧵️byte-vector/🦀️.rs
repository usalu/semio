//! 🧵️ Bounded original Bytes64 to contiguous Vec receiving.
use super::*;

/// 🧾️ The copy bytes a page costs beside its octets.
const PAGE_HEADER_BYTES: usize = std::mem::size_of::<usize>() + std::mem::size_of::<Vec<u8>>();

/// 📄️ The octets of the next page under a budget of `body` copy bytes: the header is paid out of the same budget, so the
/// quote never exceeds what was offered.
fn page_octets(contiguous: usize, rest: usize, body: usize) -> usize { contiguous.min(rest).min(body.saturating_sub(PAGE_HEADER_BYTES).max(1)) }

pub struct ByteVectorReceiving {
    source: OwnedSlot<FieldValue>,
    output: OwnedSlot<Vec<u8>>,
    length: usize,
    offset: usize,
    phase: u8,
    closing: bool,
    failed: bool,
}
impl Default for ByteVectorReceiving {
    fn default() -> Self {
        Self { source: Default::default(), output: Default::default(), length: 0, offset: 0, phase: 0, closing: false, failed: false }
    }
}
impl OwnedFieldReceiving<Vec<u8>> for ByteVectorReceiving {
    fn demands(&self, source: &Option<FieldValue>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.failed { return Err(invariant()); }
        match self.phase {
            0 => if matches!(source, Some(FieldValue::Bytes64(_))) { Ok(metadata::<()>()) } else { Err(invalid()) },
            1 => Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Vec<u8>>(), capacity_bytes: self.length, depth: 1, ..Default::default() }),
            2 if self.offset < self.length => {
                let Some(FieldValue::Bytes64(bytes)) = self.source.value.as_ref() else { return Err(invariant()); };
                let span = bytes.contiguous_at(self.offset).ok_or_else(invariant)?;
                let copy_bytes = PAGE_HEADER_BYTES + page_octets(span.len(), self.length - self.offset, body);
                Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
            },
            3 if !self.source.terminal_is_empty() => self.source.close_demands(body),
            4 => Ok(Default::default()),
            _ => Ok(metadata::<()>()),
        }
    }
    fn select_advance(&self, source: &Option<FieldValue>, body: usize, work: u64) -> Result<OwnedAdvanceSelection, ValueError> {
        self.demands(source, body)?;
        let work = if self.phase == 2 && self.offset < self.length {
            work.min(u64::try_from(body.saturating_add(1)).unwrap_or(u64::MAX)).max(1)
        } else if self.phase == 3 && !self.source.terminal_is_empty() { self.source.close_work_demand(body)? } else { 1 };
        Ok(OwnedAdvanceSelection::Local { work })
    }
    fn advance_local(&mut self, source: &mut Option<FieldValue>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OwnedPoll {
        let result = self.advance(source, body, effect);
        poison(&mut self.failed, &result);
        result
    }
    fn is_ready(&self) -> bool { !self.failed && !self.closing && self.phase == 4 && self.output.value.is_some() }
    fn take_into(&mut self, output: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        if !self.is_ready() { return done(effect, Err(invariant())); }
        move_into(&mut self.output.value, output, effect)
    }
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if !self.closing { return Ok(metadata::<()>()); }
        if !self.output.terminal_is_empty() { return self.output.close_demands(body); }
        self.source.close_demands(body)
    }
    fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.terminal_is_empty() { return Ok(0); }
        if !self.closing { return Ok(1); }
        if !self.output.terminal_is_empty() { return self.output.close_work_demand(body); }
        self.source.close_work_demand(body)
    }
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OwnedClose {
        if self.terminal_is_empty() { return idle(effect); }
        let demand = match self.close_demands(effect.grant().maximum_copy_bytes) { Ok(d) => d, Err(e) => return done(effect, Err(e.into())) };
        if !admits(effect, demand) { return idle(effect); }
        if !self.closing { return local_close(effect, demand, || { self.closing = true; Ok(()) }); }
        if !self.output.terminal_is_empty() { return self.output.close_step(effect); }
        self.source.close_step(effect)
    }
    fn terminal_is_empty(&self) -> bool { self.source.terminal_is_empty() && self.output.terminal_is_empty() }
}
impl ByteVectorReceiving {
    fn advance(&mut self, source: &mut Option<FieldValue>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OwnedPoll {
        let demand = match self.demands(source, body) { Ok(d) => d, Err(e) => return done(effect, Err(e.into())) };
        if !admits(effect, demand) { return idle(effect); }
        match self.phase {
            0 => local(effect, demand, || {
                let Some(FieldValue::Bytes64(bytes)) = source.as_ref() else { return Err(invalid()); };
                self.length = bytes.len();
                *self.source.value = source.take();
                self.phase = 1;
                Ok(())
            }),
            1 => {
                let result = perform(effect).and_then(|()| {
                    let output = allocate_empty_vec::<u8>(self.length, effect.actual())?;
                    let capacity = output.capacity();
                    *self.output.value = Some(output);
                    self.phase = 2;
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
                }).map_err(Into::into);
                done(effect, result)
            }
            2 if self.offset < self.length => {
                let Some(FieldValue::Bytes64(bytes)) = self.source.value.as_ref() else { return done(effect, Err(invariant().into())); };
                let Some(span) = bytes.contiguous_at(self.offset) else { return done(effect, Err(invariant().into())); };
                let Some(output) = self.output.value.as_mut() else { return done(effect, Err(invariant().into())); };
                let available = match effect.remaining_work_units() { Ok(n) => usize::try_from(n).unwrap_or(usize::MAX), Err(e) => return done(effect, Err(e.into())) };
                let overhead = PAGE_HEADER_BYTES;
                let count = page_octets(span.len(), self.length - self.offset, body).min(effect.grant().maximum_copy_bytes.saturating_sub(overhead)).min(available.saturating_sub(1));
                if count == 0 { return idle(effect); }
                if output.len() != self.offset || output.capacity().saturating_sub(output.len()) < count { return done(effect, Err(invariant().into())); }
                let result = effect.performed(count as u64 + 1).and_then(|paid| {
                    if !paid { return Err(work_limit()); }
                    output.extend_from_slice(&span[..count]);
                    self.offset += count;
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: overhead + count, ..Default::default() })
                }).map_err(Into::into);
                done(effect, result)
            }
            2 => local(effect, demand, || { self.phase = 3; Ok(()) }),
            3 if !self.source.terminal_is_empty() => { let poll = self.source.close_step(effect); settle(effect, receiving(poll)) }
            3 => local(effect, demand, || { self.phase = 4; Ok(()) }),
            4 => idle(effect),
            _ => done(effect, Err(invariant().into())),
        }
    }
}

#[cfg(test)]
mod page_law {
    use super::*;

    #[test]
    fn a_page_is_never_quoted_above_the_offered_copy_budget() {
        for size in [102_400usize, 307_200, 1_468_006, 20_971_520] {
            for body in [PAGE_HEADER_BYTES + 1, 512, 4096, 65_536, 1 << 20] {
                let mut offset = 0;
                while offset < size {
                    let octets = page_octets(4096 - offset % 4096, size - offset, body);
                    assert!(octets > 0 && PAGE_HEADER_BYTES + octets <= body, "{size} bytes at {offset} under {body}");
                    offset += octets;
                }
                assert_eq!(offset, size);
            }
        }
    }
}
