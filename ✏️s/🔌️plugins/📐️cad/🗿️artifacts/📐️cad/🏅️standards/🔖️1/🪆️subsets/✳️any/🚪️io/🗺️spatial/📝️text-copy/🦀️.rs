//! 📝️ Bounded owned copies of original spatial identity text.
use semio_framework_job::{close_original_effect_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedUtf8Buffer, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{NativeAllocationIdentity, retained_clone_grant_admits}};

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

/// 🧳️ Retains one funded output while reborrrowing the unchanged original UTF-8 input.
pub struct SpatialTextCopy {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    source: (usize, usize),
    buffer: RetainedUtf8Buffer,
    offset: usize,
    transferred: bool,
    closing: bool,
}

impl SpatialTextCopy {
    /// 🪫️ Reports whether close has returned the UTF-8 owner.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.buffer.terminal_is_empty() }
    /// 🌱️ Binds the exact original bytes without allocating or storing a self-reference.
    pub fn new(source: &str, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial text copy requires its original decoder"))?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, source: (source.as_ptr() as usize, source.len()), buffer: RetainedUtf8Buffer::new(source.len()), offset: 0, transferred: false, closing: false })
    }

    /// ⏯️ Reserves once, copies a bounded UTF-8 prefix, or transfers the complete String.
    pub fn advance(&mut self, source: &str, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) || self.source != (source.as_ptr() as usize, source.len()) || self.closing || self.transferred || output.is_some() { return Err(invalid("spatial text copy changed its original source or destination").into()); }
        if cx.should_yield() { return Ok(false); }
        let demand = if self.buffer.original().is_none() { self.buffer.reserve_demand() } else if self.offset < source.len() { self.buffer.append_demand(source, self.offset)? } else { let mut demand = self.buffer.take_demand()?; demand.copy_bytes += 1; demand };
        if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes.min(demand.copy_bytes.saturating_add(4096)), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: cx.retained_grant().maximum_depth };
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
            if self.buffer.original().is_none() { return self.buffer.reserve(grant); }
            if self.offset < source.len() { let step = self.buffer.append(source, self.offset, grant)?; self.offset = step.end_byte; return Ok(step.progress); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - 1, ..grant };
            if let Some((value, mut progress)) = self.buffer.take(child)? { *output = Some(value); self.transferred = true; progress.copied_bytes += 1; return Ok(progress); }
            Ok(RetainedCloneProgress::default())
        })? else { return Ok(false); };
        let progress = result.as_ref().copied().unwrap_or_else(|error: &ValueError| error.retained_progress());
        cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX)); cx.consume_retained(progress)?; result?;
        Ok(self.transferred)
    }

    /// 📏️ Quotes the next actual UTF-8 retirement action.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Ok(RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }); }
        if self.buffer.terminal_is_empty() { return Ok(Default::default()); }
        self.buffer.close_demand(body)
    }

    /// ♻️ Closes the partial output under the same original source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) { return Err(invalid("spatial text close changed its original source or decoder").into()); }
        if !self.closing {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.buffer.begin_close(); self.closing = true; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        if self.buffer.terminal_is_empty() { return Ok(true); }
        let demand: RetirementDemand = self.buffer.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        close_original_effect_step(cx, demand, |effect| self.buffer.close_step(effect))?;
        Ok(self.buffer.terminal_is_empty())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
