use semio_framework_job::{OriginalTurnFailure, RetainedCloneProgress, StepContext};
use semio_framework_job_park::OriginalOwnedCallerReturn;
use semio_framework_value::retirement::controlled::RetainedOwnerGate;
use std::sync::atomic::{AtomicBool, Ordering};

/// 📬 Keeps the parked worker return until its exact caller receives and closes it.
pub struct CanvasParkedReturnCell<R> {
    slot: RetainedOwnerGate<Option<OriginalOwnedCallerReturn<R>>>,
    cancelled: AtomicBool,
    published: AtomicBool,
}
/// 🚦 Reports one nonblocking move of the original worker return.
pub enum CanvasParkedReturnStep { Busy, Empty, Full, Moved }
impl<R> CanvasParkedReturnCell<R> {
    /// 📏 Quotes the source and destination of both slot moves reserved before the worker starts.
    pub fn copy_bytes() -> Option<usize> { std::mem::size_of::<Option<OriginalOwnedCallerReturn<R>>>().checked_mul(4) }
    /// 🎫 Reserves the exact fixed return-slot moves under the original caller.
    pub fn reserve(cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let Some(bytes) = Self::copy_bytes() else { return Err(semio_framework_value::ValueError::invariant("parked return cell layout overflow").into()) };
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < bytes { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(2);
        Ok(Some(Self { slot: RetainedOwnerGate::new(None), cancelled: AtomicBool::new(false), published: AtomicBool::new(false) }))
    }
    /// 🛑 Requests cancellation while keeping the worker return receivable.
    pub fn cancel(&self) { self.cancelled.store(true, Ordering::Release); }
    /// 🔎 Reports the cancellation request to the worker or receiver.
    pub fn is_cancelled(&self) -> bool { self.cancelled.load(Ordering::Acquire) }
    /// 📥 Publishes even after cancellation; refusal leaves the whole return with the worker.
    pub fn try_publish(&self, source: &mut Option<OriginalOwnedCallerReturn<R>>) -> CanvasParkedReturnStep {
        let Ok(mut slot) = self.slot.try_lock() else { return CanvasParkedReturnStep::Busy };
        if self.published.load(Ordering::Acquire) || slot.is_some() { return CanvasParkedReturnStep::Full }
        if source.is_none() { return CanvasParkedReturnStep::Empty }
        *slot = source.take(); self.published.store(true, Ordering::Release); CanvasParkedReturnStep::Moved
    }
    /// 📤 Transfers the original return to the receiver for funded validation and loan closure.
    pub fn try_take(&self, destination: &mut Option<OriginalOwnedCallerReturn<R>>) -> CanvasParkedReturnStep {
        let Ok(mut slot) = self.slot.try_lock() else { return CanvasParkedReturnStep::Busy };
        if destination.is_some() { return CanvasParkedReturnStep::Full }
        if slot.is_none() { return CanvasParkedReturnStep::Empty }
        *destination = slot.take(); CanvasParkedReturnStep::Moved
    }
    /// ✅ Requires a published return to have been taken, including after cancellation.
    pub fn terminal_is_empty(&mut self) -> bool { self.published.load(Ordering::Acquire) && self.slot.get_mut().is_none() }
}
impl<R> Drop for CanvasParkedReturnCell<R> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "parked return cell dropped before receiving worker return"); }
}
