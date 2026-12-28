//! 🪚️ Compacts a direct GLB BIN range in its original allocation after JSON custody has ended.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};
use std::{mem::size_of, ops::Range};

const COPY_PAGE: usize = 4096;

/// 💾️ Moves the selected BIN bytes toward the head of the original file, with no second byte owner.
pub(super) struct BinWindow {
    binding: OriginalSourceBinding,
    pointer: usize,
    extent: usize,
    start: usize,
    length: usize,
    copied: usize,
    ready: bool,
}

impl BinWindow {
    /// 📏️ Binds the decoded BIN interval and discards padding beyond the declared buffer extent.
    pub(super) fn begin(
        bytes: &[u8],
        range: Range<usize>,
        declared: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<Self>, OriginalTurnFailure> {
        cx.original_source_parent()?;
        let source_length = range.end.checked_sub(range.start)
            .filter(|_| range.end <= bytes.len())
            .ok_or_else(|| ValueError::invariant("glTF BIN interval exceeds its original file"))?;
        let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Self>>(), ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !demand.fits(cx.retained_grant())
            || cx.retained_grant().maximum_depth == 0
        {
            return Ok(None);
        }
        cx.consume_fuel(1);
        cx.consume_retained(demand)?;
        Ok(Some(Self {
            binding: OriginalSourceBinding::borrow(cx),
            pointer: bytes.as_ptr() as usize,
            extent: bytes.len(),
            start: range.start,
            length: source_length.min(declared),
            copied: 0,
            ready: false,
        }))
    }

    pub(super) fn ready(&self) -> bool { self.ready }

    /// ⏱️ Moves at most one paid page, or settles the new logical extent in a separate turn.
    pub(super) fn advance(&mut self, bytes: &mut Vec<u8>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let extent = if self.ready { self.length } else { self.extent };
        if !self.binding.matches(cx) || self.pointer != bytes.as_ptr() as usize || bytes.len() != extent {
            return Err(ValueError::invariant("glTF BIN original owner changed").into());
        }
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(false);
        }
        if self.ready {
            return Ok(true);
        }
        let grant = cx.retained_grant();
        if grant.maximum_depth == 0 {
            return Ok(false);
        }
        if self.start == 0 || self.copied == self.length {
            let demand = RetainedCloneProgress {
                copied_items: 1,
                copied_bytes: size_of::<usize>() + size_of::<bool>(),
                ..Default::default()
            };
            if !demand.fits(grant) {
                return Ok(false);
            }
            cx.consume_fuel(1);
            cx.consume_retained(demand)?;
            bytes.truncate(self.length);
            self.ready = true;
            return Ok(true);
        }
        let count = (self.length - self.copied)
            .min(COPY_PAGE)
            .min(grant.maximum_items)
            .min(grant.maximum_copy_bytes.saturating_sub(size_of::<usize>()))
            .min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
        if count == 0 {
            return Ok(false);
        }
        cx.consume_fuel(count as u64);
        cx.consume_retained(RetainedCloneProgress {
            copied_items: count,
            copied_bytes: count + size_of::<usize>(),
            ..Default::default()
        })?;
        let start = self.start + self.copied;
        bytes.copy_within(start..start + count, self.copied);
        self.copied += count;
        Ok(false)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
