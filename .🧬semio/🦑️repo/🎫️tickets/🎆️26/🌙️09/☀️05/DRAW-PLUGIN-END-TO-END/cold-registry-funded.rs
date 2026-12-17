//! 🔐️ Funded Source-bound identity for one resident archive admission.
use crate::requests::ActivationLease;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;
use std::rc::Rc;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

pub(crate) struct RegistrySeal {
    gate: Option<Arc<AtomicBool>>,
    binding: Option<OriginalSourceBinding>,
    operation: u64,
    pending: Option<InstalledSeal>,
}
pub(crate) struct InstalledSeal {
    gate: Option<Arc<AtomicBool>>,
    binding: Option<OriginalSourceBinding>,
    operation: u64,
}
pub(crate) struct ScopedTransfer<'a> { issuer: &'a RegistrySeal, resident: &'a ActivationLease }
impl RegistrySeal {
    pub(crate) const fn empty() -> Self {
        Self { gate: None, binding: None, operation: 0, pending: None }
    }
    fn check(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("registry seal requires its issuing Source").into());
        }
        Ok(())
    }
    pub(crate) fn issue(&mut self, operation: u64, resident: &ActivationLease, cx: &mut StepContext<'_>) -> Result<Option<InstalledSeal>, OriginalTurnFailure> {
        self.check(cx)?;
        if let Some(pending) = self.pending.as_ref() {
            if operation != self.operation || !resident.matches(resident) || !pending.binding.is_some_and(|binding| binding.matches(cx)) {
                return Err(ValueError::invariant("registry seal admission changed").into());
            }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<InstalledSeal>>(), ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(None); }
            cx.consume_retained(progress)?; cx.consume_fuel(1);
            return Ok(self.pending.take());
        }
        if self.gate.is_some() || self.binding.is_some() || operation == 0 || !resident.matches(resident) {
            return Err(ValueError::invariant("registry seal requires one live resident admission").into());
        }
        let binding = OriginalSourceBinding::borrow(cx);
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
            let bytes = size_of::<Self>() + size_of::<InstalledSeal>();
            let capacity = semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<AtomicBool>();
            let g = effect.grant();
            if effect.actual().is_some() || g.maximum_items == 0 || g.maximum_depth == 0 || g.maximum_copy_bytes < bytes || g.maximum_capacity_bytes < capacity || !effect.performed(1)? { return Ok(None); }
            *effect.actual() = Some(0);
            let gate = Arc::try_new(AtomicBool::new(true)).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "registry seal allocation failed"))?;
            *effect.actual() = Some(capacity);
            self.pending = Some(InstalledSeal { gate: Some(Arc::clone(&gate)), binding: Some(binding), operation });
            self.gate = Some(gate); self.binding = Some(binding); self.operation = operation;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: capacity, ..Default::default() }))
        })? else { return Ok(None); };
        cx.consume_work(work);
        if let Some(progress) = result? { cx.consume_retained(progress)?; Ok(self.pending.take()) } else { Ok(None) }
    }
    pub(crate) fn with_transfer<T, R>(&self, stored: &Rc<T>, candidate: &Rc<T>, resident: &ActivationLease, expected: &ActivationLease, cx: &mut StepContext<'_>, apply: impl for<'a> FnOnce(ScopedTransfer<'a>, &mut StepContext<'_>) -> R) -> Option<R> {
        if self.check(cx).is_err() || !Rc::ptr_eq(stored, candidate) || !expected.matches(resident) || !self.gate.as_ref().is_some_and(|gate| gate.load(Ordering::Acquire)) { return None; }
        Some(apply(ScopedTransfer { issuer: self, resident: expected }, cx))
    }
    pub(crate) fn revoke(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if self.gate.is_none() { return Ok(true); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1); self.gate.as_ref().unwrap().store(false, Ordering::Release); Ok(true)
    }
    pub(crate) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if self.pending.is_some() { return Err(ValueError::invariant("return pending registry seal before issuer").into()); }
        if self.gate.as_ref().is_some_and(|gate| Arc::strong_count(gate) != 1) { return Ok(false); }
        if !self.revoke(cx)? { return Ok(false); }
        if self.gate.is_none() { return Ok(true); }
        let grant = cx.retained_grant();
        let extra = size_of::<Option<OriginalSourceBinding>>() + size_of::<u64>();
        if grant.maximum_copy_bytes < extra { return Ok(false); }
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
        let Some((result, work)) = cx.with_original_effect(child, |_, effect| release(&mut self.gate, effect))? else { return Ok(false); };
        cx.consume_work(work);
        if let Some(mut progress) = result? {
            progress.copied_bytes += extra;
            cx.consume_retained(progress)?; self.binding = None; self.operation = 0; Ok(true)
        } else { Ok(false) }
    }
}
impl InstalledSeal {
    /// 🧷️ Checks the admission turn before transferring this identity.
    pub(crate) fn admission_matches(&self, operation: u64, resident: &ActivationLease, cx: &StepContext<'_>) -> bool {
        self.binding.is_some_and(|binding| binding.matches(cx)) && self.operation == operation && resident.matches(resident) && self.gate.as_ref().is_some_and(|gate| gate.load(Ordering::Acquire))
    }
    pub(crate) fn accepts(&self, transfer: &ScopedTransfer<'_>, resident: &ActivationLease, operation: u64, cx: &StepContext<'_>) -> bool {
        self.binding.is_some_and(|binding| binding.matches(cx)) && operation == self.operation && operation == transfer.issuer.operation
            && transfer.resident.matches(resident)
            && self.gate.as_ref().zip(transfer.issuer.gate.as_ref()).is_some_and(|(a,b)| Arc::ptr_eq(a,b) && a.load(Ordering::Acquire))
    }
    pub(crate) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.gate.is_none() && self.binding.is_none() { return Ok(true); }
        if !self.binding.is_some_and(|binding| binding.matches(cx)) { return Err(ValueError::invariant("installed seal requires its issuing Source").into()); }
        if self.gate.as_ref().is_some_and(|gate| Arc::strong_count(gate) < 2) { return Err(ValueError::invariant("registry seal issuer must outlive installed seal").into()); }
        let grant = cx.retained_grant();
        let extra = size_of::<Option<OriginalSourceBinding>>() + size_of::<u64>();
        if grant.maximum_copy_bytes < extra { return Ok(false); }
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
        let Some((result, work)) = cx.with_original_effect(child, |_, effect| release(&mut self.gate, effect))? else { return Ok(false); };
        cx.consume_work(work);
        if let Some(mut progress) = result? { progress.copied_bytes += extra; cx.consume_retained(progress)?; self.binding = None; self.operation = 0; Ok(true) } else { Ok(false) }
    }
}
fn release(gate: &mut Option<Arc<AtomicBool>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
    let Some(source) = gate.as_ref() else { return Ok(Some(Default::default())); };
    let bytes = size_of_val(gate);
    let freed = if Arc::strong_count(source) == 1 { semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<AtomicBool>() } else { 0 };
    let grant = effect.grant();
    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_release_bytes < freed || !effect.performed(1)? { return Ok(None); }
    gate.take();
    Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: freed, ..Default::default() }))
}
impl Drop for RegistrySeal { fn drop(&mut self) { assert!(std::thread::panicking() || self.gate.is_none() && self.pending.is_none(), "registry seal requires funded retirement"); } }
impl Drop for InstalledSeal { fn drop(&mut self) { assert!(std::thread::panicking() || self.gate.is_none(), "installed seal requires funded retirement"); } }
