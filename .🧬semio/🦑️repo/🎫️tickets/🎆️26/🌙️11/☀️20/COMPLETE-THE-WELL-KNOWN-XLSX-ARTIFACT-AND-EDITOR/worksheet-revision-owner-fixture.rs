#![allow(dead_code)]
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
pub mod retained_command {
    pub mod __job {
        pub use crate::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
    }
}
use std::{mem::size_of, sync::Arc};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OriginalSourceBinding(u8);
impl OriginalSourceBinding { fn matches(self, cx: &StepContext<'_>) -> bool { self.0 == cx.binding } }
#[derive(Clone, Copy)]
pub struct ValueError;
impl ValueError { fn invariant(_: &str) -> Self { Self } }
impl std::fmt::Debug for ValueError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("ValueError") } }
pub type OriginalTurnFailure = ValueError;
struct XlsxSnapshot;
struct SnapshotRead<'a>(&'a XlsxSnapshot);
impl SnapshotRead<'_> { fn get(&self) -> &XlsxSnapshot { self.0 } }
#[derive(Clone, Copy)]
struct WorksheetReadView<'a> {
    read: &'a SnapshotRead<'a>, lease: Option<(usize, u16, u64)>, generation: u64,
    revision: [u8; 32], owner: usize, binding: OriginalSourceBinding, private_preparation: bool,
}
impl<'a> WorksheetReadView<'a> {
    fn retained_scratch_read(self) -> Result<&'a SnapshotRead<'a>, ValueError> {
        (self.lease.is_some() && self.owner == std::ptr::from_ref(self.read.get()) as usize).then_some(self.read).ok_or(ValueError)
    }
}
#[derive(Clone, Copy, Default)]
struct RetirementDemand { copy_bytes: usize, depth: usize }
#[derive(Clone, Copy, Default)]
struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize }
enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
struct RetainedWorkOutcome { result: Result<RetainedCloneStep, ValueError>, work: u128 }
struct Effect(bool);
impl Effect { fn performed(&mut self, work: u64) -> Result<bool, ValueError> { Ok(work == 1 && self.0) } }
struct Parent;
impl Parent { fn validate_borrowed_context(self, _: &StepContext<'_>) -> Result<(), ValueError> { Ok(()) } }
pub struct StepContext<'a> {
    binding: u8, retiring: bool, cancelled: bool, yielding: bool, budget: usize, fuel: u64,
    effect: bool, copied: usize, work: u128, lifetime: std::marker::PhantomData<&'a ()>,
}
impl StepContext<'_> {
    fn original_source_parent(&self) -> Result<Parent, ValueError> { Ok(Parent) }
    fn original_retirement_active(&self) -> bool { self.retiring }
    fn is_cancelled(&self) -> bool { self.cancelled }
    fn should_yield(&self) -> bool { self.yielding }
    fn retirement_should_yield(&self) -> bool { self.yielding }
    fn fuel_remaining(&self) -> u64 { self.fuel }
    fn retained_work_can_enter(&self, demand: RetirementDemand) -> bool { self.budget >= demand.copy_bytes }
    fn admit_work_step(&mut self, demand: RetirementDemand) -> Result<bool, ValueError> { Ok(self.fuel != 0 && self.retained_work_can_enter(demand)) }
    fn retained_grant(&self) {}
    fn with_original_source_effect<R>(&self, _: (), f: impl FnOnce((), &mut Effect) -> R) -> Result<Option<(R, u128)>, ValueError> {
        Ok(Some((f((), &mut Effect(self.effect)), u128::from(self.effect))))
    }
}
pub fn receive_original_retained_work(cx: &mut StepContext<'_>, outcome: RetainedWorkOutcome) -> Result<(), ValueError> {
    cx.work += outcome.work;
    match outcome.result? {
        RetainedCloneStep::Progress(p) | RetainedCloneStep::Complete(p) => cx.copied += p.copied_bytes,
    }
    Ok(())
}
#[path = "🗑️generated/rev-owner/source.rs"]
mod source;
use source::ReservedWorksheetRevisionSource as Source;

fn with_source(test: impl FnOnce(&Arc<XlsxSnapshot>, WorksheetReadView<'_>, &mut StepContext<'_>)) {
    let owner = Arc::new(XlsxSnapshot);
    let read = SnapshotRead(&owner);
    let view = WorksheetReadView { read: &read, lease: Some((17, 29, 61)), generation: 3,
        revision: [4; 32], owner: Arc::as_ptr(&owner) as usize, binding: OriginalSourceBinding(10), private_preparation: true };
    let mut cx = StepContext { binding: 10, retiring: false, cancelled: false, yielding: false, budget: usize::MAX,
        fuel: 1, effect: true, copied: 0, work: 0, lifetime: std::marker::PhantomData };
    test(&owner, view, &mut cx);
}

#[test]
fn owns_only_an_alias_and_returns_it_in_retirement() {
    with_source(|owner, read, cx| {
        let mut slot = None;
        assert!(Source::receive(read, owner, &mut slot, cx).unwrap());
        assert_eq!(Arc::strong_count(owner), 2);
        assert!(slot.as_ref().unwrap().matches_active(read, cx));
        assert!(std::ptr::eq(slot.as_ref().unwrap().snapshot(), owner.as_ref()));
        cx.cancelled = true;
        assert!(!Source::release(read, &mut slot, cx).unwrap());
        cx.retiring = true;
        cx.cancelled = true;
        assert!(!slot.as_ref().unwrap().matches_active(read, cx));
        assert!(Source::release(read, &mut slot, cx).unwrap());
        assert!(slot.is_none());
        assert_eq!(Arc::strong_count(owner), 1);
        assert_eq!(cx.work, 2);
        assert_eq!(cx.copied, 2 * Source::demand().copy_bytes);
    });
}

#[test]
fn waits_without_cloning_on_short_grant_yield_cancellation_and_denied_effect() {
    with_source(|owner, read, cx| {
        let mut slot = None;
        for control in 0..5 {
            cx.budget = if control == 0 { Source::demand().copy_bytes - 1 } else { usize::MAX };
            cx.yielding = control == 1;
            cx.cancelled = control == 2;
            cx.fuel = u64::from(control != 3);
            cx.effect = control != 4;
            assert!(!Source::receive(read, owner, &mut slot, cx).unwrap());
            assert!(slot.is_none());
            assert_eq!(Arc::strong_count(owner), 1);
            assert_eq!(cx.work, 0);
        }
    });
}

#[test]
fn rejects_other_job_owner_lease_or_epoch_and_preserves_custody() {
    with_source(|owner, read, cx| {
        let wrong_owner = Arc::new(XlsxSnapshot);
        let mut slot = None;
        assert!(Source::receive(read, &wrong_owner, &mut slot, cx).is_err());
        assert!(Source::receive(WorksheetReadView { private_preparation: false, ..read }, owner, &mut slot, cx).is_err());
        assert!(Source::receive(read, owner, &mut slot, cx).unwrap());
        assert!(Source::receive(read, owner, &mut slot, cx).is_err());
        for foreign in [
            WorksheetReadView { lease: Some((17, 29, 62)), ..read },
            WorksheetReadView { generation: read.generation + 1, ..read },
            WorksheetReadView { revision: [5; 32], ..read },
        ] {
            assert!(!slot.as_ref().unwrap().matches_active(foreign, cx));
            cx.retiring = true;
            assert!(Source::release(foreign, &mut slot, cx).is_err());
            assert_eq!(Arc::strong_count(owner), 2);
            cx.retiring = false;
        }
        cx.retiring = true;
        cx.binding += 1;
        assert!(Source::release(read, &mut slot, cx).is_err());
        cx.binding -= 1;
        cx.effect = false;
        assert!(!Source::release(read, &mut slot, cx).unwrap());
        assert_eq!(Arc::strong_count(owner), 2);
        cx.effect = true;
        assert!(Source::release(read, &mut slot, cx).unwrap());
    });
}

#[test]
fn successful_revision_can_return_alias_during_active_preparation() {
    with_source(|owner, read, cx| {
        let mut slot = None;
        assert!(Source::receive(read, owner, &mut slot, cx).unwrap());
        assert!(Source::release(read, &mut slot, cx).unwrap());
        assert_eq!(Arc::strong_count(owner), 1);
        assert!(slot.is_none());
    });
}
