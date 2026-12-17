//! 🎯️ Actor-local retirement of an already-dispatched retained request.
use super::{RequestRegistry, Slot, REQUEST_SLOTS};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🔍️ Scans the fixed registry without retaining references to its cells.
pub struct DrainedRequestCancellation { index: usize, active: Option<u64>, issuer: Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity>, partial: Option<ControlledRetirement<Vec<u8>>> }

impl DrainedRequestCancellation {
    /// 🌱️ Starts an actor-local scan. The actor must drain its outbound queue before detaching.
    pub fn new() -> Self { Self { index: 0, active: None, issuer: None, partial: None } }

    /// ✅️ The cursor holds no detached response owner.
    pub fn terminal_is_empty(&self) -> bool { self.active.is_none() && self.partial.is_none() }

    /// ♻️ Makes at most one paid scan or retirement step using the marked request's Source.
    pub fn step(&mut self, registry: &RequestRegistry, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let issuer = effect.work_source_turn().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "request cancellation requires its original Source"))?.issuer();
        if self.issuer.is_some_and(|bound| bound != issuer) { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "request cancellation changed Source")); }
        let grant = effect.grant();
        if self.partial.as_ref().is_some_and(|owner| owner.terminal_is_empty()) {
            let bytes = std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.partial = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
        }
        if let Some(owner) = self.partial.as_mut() {
            return match RetirementPollExit::resume(owner.step(grant.maximum_copy_bytes, effect)) {
                Ok(step) => Ok(RetainedCloneStep::Progress(step.progress())),
                Err(RetirementPollExit::Pending(_)) => Ok(RetainedCloneStep::Progress(Default::default())),
                Err(RetirementPollExit::Failed(error)) => Err(error.into_value_error()),
            };
        }
        let bytes = std::mem::size_of::<super::SlotEntry>() + std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let Ok(mut inner) = registry.inner.try_borrow_mut() else { return Ok(RetainedCloneStep::Progress(Default::default())) };
        if !inner.outbound.is_empty() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if let Some(id) = self.active {
            let marked = inner.get(id).is_some_and(|entry| entry.instance == registry.instance && matches!(&entry.value, Slot::Shared { sender, .. } if sender.cancellation_requested() == Some(Some(issuer))));
            if !marked { self.active = None; self.issuer = None; return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })); }
            let Some(entry) = inner.get_mut(id) else { unreachable!() };
            let Slot::Shared { partial, .. } = &mut entry.value else { unreachable!() };
            if partial.capacity() != 0 {
                self.partial = Some(ControlledRetirement::retain(std::mem::take(partial)));
            } else {
                drop(inner.take(id));
                self.active = None;
                self.issuer = None;
            }
        } else {
            let index = self.index;
            self.index = (self.index + 1) % REQUEST_SLOTS;
            if let Some(entry) = inner.get_at(index) {
                if entry.instance == registry.instance && matches!(&entry.value, Slot::Shared { sender, .. } if sender.cancellation_requested() == Some(Some(issuer))) { self.active = Some(entry.id); self.issuer = Some(issuer); }
            }
        }
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }
}

impl Drop for DrainedRequestCancellation {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "request cancellation requires funded retirement"); }
}
