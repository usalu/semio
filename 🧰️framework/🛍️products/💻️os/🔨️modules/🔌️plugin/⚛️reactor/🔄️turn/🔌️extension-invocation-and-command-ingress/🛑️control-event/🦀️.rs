//! 📥️ Paid custody and retirement of an original Shell control message.
use super::{instance_lifetime, reactor_close_fault, retired, ReactorTurnState};
use semio_framework::kernel::{Event, MessageEndpoint};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand};
use std::{mem::size_of, pin::Pin};
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

type Owner = ControlledRetirement<(String, Vec<u8>)>;
pub(super) struct ControlEventHome {
    owner: Option<Owner>,
    close_key: Option<instance_lifetime::NativeCloseKey>,
    handled: bool,
}
impl ControlEventHome {
    pub(super) const fn new() -> Self { Self { owner: None, close_key: None, handled: false } }
    fn empty(&self) -> bool { self.owner.is_none() && self.close_key.is_none() && !self.handled }
}
impl Drop for ControlEventHome {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.empty(), "control event reached Drop before paid retirement") }
}
impl ReactorTurnState {
    /// 📏️ Quotes the original event and inline custody transfer.
    pub fn control_event_capture_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Event>>() + size_of::<(String, Vec<u8>)>() + size_of::<Option<Owner>>() + size_of::<Option<instance_lifetime::NativeCloseKey>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }
    /// 📭️ Reports whether no original control message remains owned.
    pub fn control_event_empty(self: Pin<&Self>) -> bool { self.get_ref().control_event.try_borrow().is_ok_and(|home| home.empty()) }
    /// 🪪️ Matches the exact instance lifetime captured with the message.
    pub fn control_event_matches(self: Pin<&Self>, key: instance_lifetime::NativeCloseKey) -> Result<bool, OriginalTurnFailure> {
        Ok(self.get_ref().control_event.try_borrow().map_err(|_| reactor_close_fault("control event authority is busy"))?.close_key == Some(key))
    }
    /// 🎟️ Moves the original allocation headers only after the complete quote fits.
    pub fn capture_control_event(self: Pin<&Self>, events: &mut Option<Event>, key: Option<instance_lifetime::NativeCloseKey>, handled: bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(false) }
        let mut home = self.get_ref().control_event.try_borrow_mut().map_err(|_| reactor_close_fault("control event authority is busy"))?;
        if !home.empty() || !matches!(events.as_ref(), Some(Event::Message { source: MessageEndpoint::Shell { .. }, .. })) { return Ok(false) }
        let demand = Self::control_event_capture_demand();
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if cx.retained_grant().maximum_depth < demand.depth || !progress.fits(cx.retained_grant()) { return Ok(false) }
        cx.retained_progress().checked_add(progress)?;
        let Some(Event::Message { source: MessageEndpoint::Shell { instance }, payload }) = events.take() else { unreachable!("checked Shell event") };
        home.owner = Some(Owner::retain((instance.0, payload)));
        home.close_key = key;
        home.handled = handled;
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(true)
    }
    /// 👁️ Lends the untouched message only until its retirement starts.
    pub fn inspect_control_event<R>(self: Pin<&Self>, read: impl FnOnce(&str, &[u8]) -> R) -> Result<Option<R>, OriginalTurnFailure> {
        let home = self.get_ref().control_event.try_borrow().map_err(|_| reactor_close_fault("control event authority is busy"))?;
        if home.handled { return Ok(None) }
        let Some(owner) = home.owner.as_ref() else { return Ok(None) };
        let (instance, payload) = owner.original().ok_or_else(|| reactor_close_fault("control event retirement already started"))?;
        Ok(Some(read(instance, payload)))
    }
    /// ✅️ Records the completed operation before retiring the original message.
    pub fn mark_control_event_handled(self: Pin<&Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let mut home = self.get_ref().control_event.try_borrow_mut().map_err(|_| reactor_close_fault("control event authority is busy"))?;
        if home.owner.is_none() || home.handled { return Ok(true) }
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 { return Ok(false) }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
        if cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false) }
        cx.retained_progress().checked_add(progress)?;
        home.handled = true;
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(true)
    }
    /// ♻️ Advances the original message's controlled retirement.
    pub fn advance_control_event(self: Pin<&Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let mut home = self.get_ref().control_event.try_borrow_mut().map_err(|_| reactor_close_fault("control event authority is busy"))?;
        if home.empty() { return Ok(true) }
        if !home.handled { return Ok(false) }
        if let Some(owner) = home.owner.as_mut() {
            if !owner.terminal_is_empty() { cx.with_original_retirement(|cx| { retired(cx, owner)?; Ok(()) })?; return Ok(false) }
        }
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 { return Ok(false) }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Owner>>() + size_of::<Option<instance_lifetime::NativeCloseKey>>() + size_of::<bool>(), ..Default::default() };
        if cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false) }
        cx.retained_progress().checked_add(progress)?;
        home.owner = None; home.close_key = None; home.handled = false;
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(true)
    }
    /// 🧹️ Cancels an unhandled message and retires it under the original Source.
    pub fn close_control_event(self: Pin<&Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.mark_control_event_handled(cx)? { return Ok(false) }
        self.advance_control_event(cx)
    }
}
