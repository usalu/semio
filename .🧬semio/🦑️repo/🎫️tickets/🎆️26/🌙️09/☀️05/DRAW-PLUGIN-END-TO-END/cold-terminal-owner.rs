//! 🧊️ Original-source custody of a cold-pair terminal result.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};

/// 📦️ Keeps the exact terminal result until the original caller receives it.
pub struct ColdPairTerminal {
    binding: Option<OriginalSourceBinding>,
    result: Option<Result<(), Vec<u8>>>,
}

impl ColdPairTerminal {
    pub const fn empty() -> Self { Self { binding: None, result: None } }
    pub fn is_empty(&self) -> bool { self.binding.is_none() && self.result.is_none() }

    /// 📥️ Transfers a caller-owned result only when the inline move is funded.
    pub fn admit(&mut self, input: &mut Option<Result<(), Vec<u8>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if !self.is_empty() || input.is_none() { return Err(ValueError::invariant("cold terminal admission requires one unowned result").into()); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<Result<(), Vec<u8>>>>() + std::mem::size_of::<Option<OriginalSourceBinding>>(), ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        self.binding = Some(OriginalSourceBinding::borrow(cx));
        self.result = input.take();
        Ok(true)
    }

    /// 📤️ Returns the same result only to its issuing original Source.
    pub fn take(&mut self, output: &mut Option<Result<(), Vec<u8>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if output.is_some() || self.result.is_none() || self.binding.is_none_or(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("cold terminal return requires its exact original Source and empty recipient").into());
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<Result<(), Vec<u8>>>>() + std::mem::size_of::<Option<OriginalSourceBinding>>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        *output = self.result.take();
        self.binding = None;
        Ok(true)
    }
}
impl Drop for ColdPairTerminal {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.is_empty(), "cold terminal result requires original return"); }
}
