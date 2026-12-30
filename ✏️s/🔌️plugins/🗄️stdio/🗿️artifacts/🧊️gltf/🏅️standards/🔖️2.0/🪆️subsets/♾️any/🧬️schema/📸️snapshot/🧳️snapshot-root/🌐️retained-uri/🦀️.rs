//! 🌐️ Paid original buffer lens for a retained glTF snapshot.

use super::GltfSnapshot;
use semio_framework_pack_json::{retained_alias, retained_alias_demand, retained_alias_work_demand};
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand,
    ValueError, ValueRefusalKind,
    retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedOwnedProjection},
};
use std::mem::size_of;

#[path = "../../../../🚪️io/🧵️json-source/🌐️data-uri/🦀️.rs"]
mod input_uri;
pub use input_uri::UriStep;

/// 🌐️ A paid alias of one original resolved buffer and its bounded data-URI cursor.
pub struct BufferUriLens {
    bytes: RetainedOwnedProjection<[u8]>,
    position: usize,
    length: usize,
    byte_length: usize,
    closed: bool,
}

fn refusal(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl BufferUriLens {
    /// 📥️ Admits one existing buffer without cloning it; format policy chooses when it is embedded.
    pub fn admit(
        source: RetainedCloneRef<'_, GltfSnapshot>,
        index: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<usize>() * 3 + size_of::<bool>()
            || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0
        {
            return Ok(None);
        }
        if !effect.performed(1)? { return Ok(None); }
        let bytes = source.try_project(index, |snapshot| -> Result<&[u8], ValueError> {
            snapshot.document.buffers.get(index).ok_or_else(|| refusal("glTF buffer metadata is absent"))?;
            let bytes = snapshot.buffers.get(index).ok_or_else(|| refusal("glTF resolved buffer is absent"))?;
            Ok(bytes.as_slice())
        })?;
        let byte_length = bytes.get().len();
        let length = input_uri::EmbeddedBufferUri::new(bytes.get())
            .ok_or_else(|| refusal("glTF buffer URI length overflow"))?.len();
        let alias = retained_alias_demand(bytes)?;
        let state = 3 * size_of::<usize>() + size_of::<bool>();
        let demand = RetirementDemand {
            copy_bytes: alias.copy_bytes.checked_add(state).ok_or_else(|| refusal("glTF URI lens demand overflow"))?,
            ..alias
        };
        let work = retained_alias_work_demand(bytes)?.checked_add(1).ok_or_else(|| refusal("glTF URI lens work overflow"))?;
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work {
            return Ok(None);
        }
        if !effect.performed(1)? { return Ok(None); }
        let Some((bytes, mut progress)) = retained_alias(bytes, effect)? else { return Ok(None) };
        progress.copied_bytes = progress.copied_bytes.checked_add(state).expect("preflighted URI lens state");
        Ok(Some((Self { bytes, position: 0, length, byte_length, closed: false }, progress)))
    }

    #[cfg(test)]
    fn source_ptr(&self) -> Result<*const u8, ValueError> { Ok(self.bytes.borrow()?.get().as_ptr()) }
    pub fn source_len(&self) -> usize { self.byte_length }
    pub fn position(&self) -> usize { self.position }
    pub fn is_complete(&self) -> bool { !self.closed && self.position == self.length }
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.alias_is_empty() }

    /// ⏱️ Emits a bounded URI portion while retaining the original buffer alias.
    pub fn advance(&mut self, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<UriStep, ValueError> {
        let pending = || input_uri::UriStep { written: 0, progress: RetainedCloneProgress::default() };
        let grant = effect.grant();
        if self.closed || self.is_complete() || grant.maximum_items == 0 || grant.maximum_depth == 0
            || effect.remaining_work_units()? < 2
        {
            return Ok(pending());
        }
        let extra = size_of::<usize>();
        let limit = grant.maximum_copy_bytes.saturating_sub(2 * extra + 4).min(output.len());
        if limit == 0 || !effect.performed(1)? { return Ok(pending()); }
        let reference = self.bytes.borrow()?;
        let mut cursor = input_uri::EmbeddedBufferUri::resume(reference.get(), self.position)
            .ok_or_else(|| refusal("glTF URI lens position changed"))?;
        let mut step = cursor.advance(&mut output[..limit], effect)?;
        if step.written == 0 { return Ok(pending()); }
        self.position = cursor.position();
        step.progress.copied_bytes = step.progress.copied_bytes.checked_add(extra).expect("preflighted URI lens turn");
        Ok(step)
    }

    pub fn alias_is_empty(&self) -> bool { self.bytes.terminal_is_empty() }

    /// ♻️ Retires the original alias before releasing the lens state.
    pub fn close_alias(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.bytes.close_step(effect.grant().maximum_copy_bytes, effect)
    }

    /// 🏁️ Clears funded lens state after its alias has retired.
    pub fn finish_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.alias_is_empty() { return Err(refusal("glTF URI lens alias is not retired")); }
        if self.closed { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: 3 * size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? {
            return Ok(Default::default());
        }
        self.position = 0;
        self.length = 0;
        self.byte_length = 0;
        self.closed = true;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
