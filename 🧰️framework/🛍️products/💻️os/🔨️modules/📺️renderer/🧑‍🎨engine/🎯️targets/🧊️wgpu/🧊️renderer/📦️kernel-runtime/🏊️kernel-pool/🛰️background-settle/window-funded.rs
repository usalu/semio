//! 🎟️ A staged scope owns its paid strong handle until its registered weak alias is returned.
use super::{WindowBacking, WindowIdentity, WindowRegistry, WindowWitness};
use semio_framework_job::OriginalSourceTurnIdentity;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::allocation_return::{
    publish_uninitialized_arc_from, release_uninitialized_arc_from, shared_allocation_bytes,
    shared_arc_publication_demand, shared_arc_publication_work_demand, shared_uninitialized_demand, try_uninitialized_arc_into,
    uninitialized_arc_release_demand,
};
use std::mem::{ManuallyDrop, MaybeUninit, size_of};
use std::sync::{Arc, MutexGuard, TryLockError, Weak, atomic::{AtomicBool, Ordering}};
use ui_contract::{UI_TEXT_MAX_BYTES, UiText};

const FUNDED_SCOPES: usize = 32;

pub(super) struct FundedWindow {
    live: AtomicBool,
    plugin: UiText,
    instance: u32,
    app: UiText,
    id: UiText,
}

impl FundedWindow {
    pub(super) fn identity(&self) -> WindowIdentity<'_> {
        WindowIdentity { live:&self.live, plugin:self.plugin.as_str(), app:self.app.as_str(), id:self.id.as_str(), instance:self.instance }
    }
}

pub(super) struct FundedScopeRegistry {
    slots: [Option<Weak<FundedWindow>>; FUNDED_SCOPES],
    epoch: u64,
}

impl Default for FundedScopeRegistry {
    fn default() -> Self { Self { slots:std::array::from_fn(|_| None), epoch:0 } }
}

impl FundedScopeRegistry {
    pub(super) fn revoke_matching(&mut self, matches: impl Fn(WindowIdentity<'_>) -> bool) {
        self.epoch = self.epoch.checked_add(1).expect("native window scope epochs are never reused");
        for slot in self.slots.iter().flatten() {
            if let Some(window) = slot.upgrade() {
                if matches(window.identity()) {
                    window.live.store(false, Ordering::Release);
                }
            }
        }
    }
}

impl Drop for FundedScopeRegistry {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.slots.iter().all(Option::is_none), "funded native windows require original retirement before their registry closes");
    }
}

/// 🧷️ Keeps a staged mount's exact registry and original Source through allocation, registration and release.
pub struct FundedWindowScope {
    registry: u64,
    epoch: u64,
    source: OriginalSourceTurnIdentity,
    input: Option<FundedWindow>,
    empty: ManuallyDrop<Option<Arc<MaybeUninit<FundedWindow>>>>,
    initialized: ManuallyDrop<Option<Arc<FundedWindow>>>,
    witness: ManuallyDrop<Option<WindowWitness>>,
    slot: Option<usize>,
    closing: bool,
}

fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(RetainedCloneProgress::default()) }

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth:1, ..Default::default() } }

fn moved(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items:1, copied_bytes:demand.copy_bytes, released_bytes:demand.release_bytes, ..Default::default() }
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand:RetirementDemand, work:u64) -> Result<bool,ValueError> {
    if !effect.funds(demand,work)? { return Ok(false); }
    if !effect.performed(work)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native window scope exceeded original work"));
    }
    Ok(true)
}

impl WindowRegistry {
    fn try_funded(&self) -> Result<Option<MutexGuard<'_,FundedScopeRegistry>>,ValueError> {
        match self.funded.try_lock() {
            Ok(registry) => Ok(Some(registry)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Poisoned(_)) => Err(ValueError::invariant("native window scope registry poisoned")),
        }
    }

    /// 📏️ Quotes the fixed source header and its inline window address.
    pub fn funded_window_start_demand() -> RetirementDemand { fixed(size_of::<Option<FundedWindowScope>>()) }

    /// 🎫️ Parks a staged window address on the real frame Source before any backing is allocated.
    pub fn begin_funded_window(
        &self, plugin:&str, instance:u32, app:&str, window:&str,
        output:&mut Option<FundedWindowScope>, effect:&mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep,ValueError> {
        let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("native window scope requires its original source"))?;
        if output.is_some() || !Self::accepts_identity(plugin,instance,app,window)
            || [plugin,app,window].iter().any(|value| value.len() > UI_TEXT_MAX_BYTES)
        {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"native window scope has an invalid address or occupied output"));
        }
        let Some(registry) = self.try_funded()? else { return Ok(pending()); };
        let epoch = registry.epoch;
        drop(registry);
        let demand = Self::funded_window_start_demand();
        if !pay(effect,demand,1)? { return Ok(pending()); }
        let text = |value:&str| UiText::try_from_str(value).expect("admitted inline window address");
        *output=Some(FundedWindowScope {
            registry:self.identity,epoch,source,
            input:Some(FundedWindow { live:AtomicBool::new(true),plugin:text(plugin),instance,app:text(app),id:text(window) }),
            empty:ManuallyDrop::new(None),initialized:ManuallyDrop::new(None),witness:ManuallyDrop::new(None),
            slot:None,closing:false,
        });
        Ok(RetainedCloneStep::Complete(moved(demand)))
    }
}

impl FundedWindowScope {
    fn validate(&self, registry:&WindowRegistry, effect:&RetainedAllocationEffect<'_>) -> Result<(),ValueError> {
        if self.registry != registry.identity || Some(self.source) != effect.work_source_turn() {
            return Err(ValueError::invariant("native window scope was lent by a different registry or source"));
        }
        Ok(())
    }

    fn register_demand() -> RetirementDemand {
        fixed(size_of::<Option<Weak<FundedWindow>>>()+size_of::<Option<WindowWitness>>()+size_of::<Option<Arc<FundedWindow>>>())
    }

    fn unregister_demand() -> RetirementDemand {
        fixed(size_of::<Option<Weak<FundedWindow>>>()+size_of::<Option<usize>>())
    }

    fn release_demand() -> RetirementDemand {
        RetirementDemand { release_bytes:shared_allocation_bytes::<FundedWindow>(), ..fixed(size_of::<Option<WindowWitness>>()) }
    }

    /// 📏️ Prices exactly the next allocation, publication, registration or retirement step.
    pub fn demand(&self) -> Result<RetirementDemand,ValueError> {
        if self.closing {
            if self.slot.is_some() { return Ok(Self::unregister_demand()); }
            if self.witness.is_some() || self.initialized.is_some() { return Ok(Self::release_demand()); }
            if self.empty.is_some() { return Ok(uninitialized_arc_release_demand(&self.empty)); }
            return Ok(if self.input.is_some() { fixed(size_of::<Option<FundedWindow>>()) } else { Default::default() });
        }
        if self.witness.is_some() { return Ok(Default::default()); }
        if self.initialized.is_some() { return Ok(Self::register_demand()); }
        if self.empty.is_some() { return shared_arc_publication_demand::<FundedWindow>(); }
        shared_uninitialized_demand::<FundedWindow>()
    }

    /// 👣️ Advances only the exact original address toward a live registered mount.
    pub fn advance(&mut self, registry:&WindowRegistry, effect:&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep,ValueError> {
        self.validate(registry,effect)?;
        if self.closing { return Err(ValueError::invariant("closing native window scope cannot publish")); }
        if self.witness.is_some() {
            if self.witness().is_none() {
                return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"native window scope was revoked"));
            }
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        if let Some(initialized)=self.initialized.as_ref() {
            let Some(mut scopes)=registry.try_funded()? else { return Ok(pending()); };
            if scopes.epoch != self.epoch {
                return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"native window scope was invalidated before registration"));
            }
            let demand=Self::register_demand();
            if !pay(effect,demand,FUNDED_SCOPES as u64+1)? { return Ok(pending()); }
            let index=scopes.slots.iter().position(Option::is_none)
                .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit,"native window scope registry is full"))?;
            scopes.slots[index]=Some(Arc::downgrade(initialized));
            self.slot=Some(index);
            *self.witness=Some(WindowWitness { window:WindowBacking::Funded(self.initialized.take().unwrap()), document:None });
            return Ok(RetainedCloneStep::Complete(moved(demand)));
        }
        let step=if self.empty.is_some() {
            publish_uninitialized_arc_from(&mut self.empty,&mut self.input,&mut self.initialized,effect).result?
        } else {
            try_uninitialized_arc_into(&mut self.empty,effect).result?
        };
        Ok(RetainedCloneStep::Progress(step.progress()))
    }

    /// 👁️ Lends the original scope retained by this owner while the mount remains live.
    pub fn witness(&self) -> Option<&WindowWitness> {
        self.witness.as_ref().filter(|witness| !self.closing && self.slot.is_some() && witness.is_live())
    }

    /// 🪪 Lends the issued backing during retirement, including after revocation.
    pub fn retirement_witness(&self) -> Option<&WindowWitness> {
        self.witness.as_ref()
    }

    /// ⛽️ Quotes the next indivisible application or retirement operation.
    pub fn work_demand(&self) -> u64 {
        if self.closing { return u64::from(!self.terminal_is_empty()); }
        if self.witness.is_some() { return 0; }
        if self.initialized.is_some() { return FUNDED_SCOPES as u64+1; }
        if self.empty.is_some() { return shared_arc_publication_work_demand(); }
        1
    }

    /// 📏️ Quotes the fixed intent to revoke and start retirement.
    pub fn close_start_demand() -> RetirementDemand { fixed(size_of::<bool>()) }

    /// 🛑️ Seals the scope against use before its bounded retirement steps.
    pub fn begin_close(&mut self, registry:&WindowRegistry, effect:&mut RetainedAllocationEffect<'_>) -> Result<bool,ValueError> {
        self.validate(registry,effect)?;
        if self.closing { return Ok(true); }
        if !pay(effect,Self::close_start_demand(),1)? { return Ok(false); }
        self.closing=true;
        if let Some(witness)=self.witness.as_ref() {
            witness.window.identity().live.store(false,Ordering::Release);
        }
        Ok(true)
    }

    /// ♻️ Returns the registration and waits for every witness before paying the final backing release.
    pub fn close(&mut self, registry:&WindowRegistry, effect:&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep,ValueError> {
        self.validate(registry,effect)?;
        if !self.closing { return Err(ValueError::invariant("native window scope has not begun retirement")); }
        if let Some(index)=self.slot {
            let Some(mut scopes)=registry.try_funded()? else { return Ok(pending()); };
            let Some(WindowWitness { window:WindowBacking::Funded(backing), .. })=self.witness.as_ref() else { return Err(ValueError::invariant("funded window registration lost its backing")); };
            if scopes.slots[index].as_ref().is_none_or(|entry| entry.as_ptr() != Arc::as_ptr(backing)) {
                return Err(ValueError::invariant("native window registry no longer holds the original registration"));
            }
            let demand=Self::unregister_demand();
            if !pay(effect,demand,1)? { return Ok(pending()); }
            scopes.slots[index]=None;
            self.slot=None;
            return Ok(RetainedCloneStep::Progress(moved(demand)));
        }
        let backing = match self.witness.as_mut() {
            Some(WindowWitness { window:WindowBacking::Funded(backing), .. }) => Some(backing),
            Some(_) => return Err(ValueError::invariant("native window backing kind changed")),
            None => self.initialized.as_mut(),
        };
        if let Some(backing)=backing {
            let demand=Self::release_demand();
            if !pay(effect,demand,1)? { return Ok(pending()); }
            if Arc::get_mut(backing).is_none() { return Ok(RetainedCloneStep::Progress(moved(fixed(demand.copy_bytes)))); }
            drop(self.witness.take());
            drop(self.initialized.take());
            return Ok(RetainedCloneStep::Complete(moved(demand)));
        }
        if self.empty.is_some() {
            let step=release_uninitialized_arc_from(&mut self.empty,effect).result?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.input.is_some() {
            let demand=fixed(size_of::<Option<FundedWindow>>());
            if !pay(effect,demand,1)? { return Ok(pending()); }
            self.input=None;
            return Ok(RetainedCloneStep::Complete(moved(demand)));
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }

    /// 🛑️ Reports whether this scope already refused additional borrowing.
    pub fn is_closing(&self) -> bool { self.closing }

    /// ✅️ Tests that the owner no longer retains payload, shared backing, or registry slot.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.input.is_none() && self.empty.is_none() && self.initialized.is_none() && self.witness.is_none() && self.slot.is_none()
    }
}

impl Drop for FundedWindowScope {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "funded native window scope requires its original retirement");
    }
}
