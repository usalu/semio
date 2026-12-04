//! 📖️ Original-funded root snapshot read and Store authority.
use semio_framework_job::StepContext;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_framework_value::retained_clone::RetainedCloneSource;
use semio_plugin_decl_app::ArtifactApp;
use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};
use std::mem::{ManuallyDrop, size_of};

type RootSource<T> = RetainedCloneSource<T, SnapshotRead<T>>;

/// 🧺️ A retained Store read and its staging/source custody belong to one Original caller.
pub struct OwnedRootRead<T: RetireOwned + Sync> {
    binding: Option<semio_framework_job::OriginalSourceBinding>,
    read: ManuallyDrop<Option<SnapshotRead<T>>>,
    staging: ManuallyDrop<Option<SnapshotReadSourceStaging<T>>>,
    source: ManuallyDrop<Option<RootSource<T>>>,
    read_close: ManuallyDrop<Option<ControlledRetirement<SnapshotRead<T>>>>,
    staging_close: ManuallyDrop<Option<ControlledRetirement<SnapshotReadSourceStaging<T>>>>,
    source_close: ManuallyDrop<Option<ControlledRetirement<RootSource<T>>>>,
    failed: bool,
    closing: bool,
}

fn retire_slot<T: RetireOwned>(slot: &mut Option<T>, close: &mut Option<ControlledRetirement<T>>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if let Some(owner) = close.as_mut() {
        if owner.terminal_is_empty() {
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<ControlledRetirement<T>>>(), depth: 1, ..Default::default() };
            semio_framework_job::close_original_retained_step(cx, demand, |_| {
                *close = None;
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            })?;
        } else {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
        }
        return Ok(false)
    }
    if slot.is_some() {
        let demand = RetirementDemand { copy_bytes: 2 * (size_of::<Option<T>>() + size_of::<Option<ControlledRetirement<T>>>()), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            *close = Some(ControlledRetirement::retain(slot.take().expect("root read retirement slot checked")));
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        return Ok(false)
    }
    Ok(true)
}

impl<T: RetireOwned + Sync> OwnedRootRead<T> {
    pub fn empty() -> Self {
        Self { binding: None, read: ManuallyDrop::new(None), staging: ManuallyDrop::new(None), source: ManuallyDrop::new(None), read_close: ManuallyDrop::new(None), staging_close: ManuallyDrop::new(None), source_close: ManuallyDrop::new(None), failed: false, closing: false }
    }
    /// ✅️ Reports a sealed read only after its Original-funded staging has settled.
    pub fn is_ready(&self) -> bool { self.source.is_some() && self.staging.as_ref().is_some_and(SnapshotReadSourceStaging::terminal_is_empty) && self.read.is_none() && !self.failed && !self.closing }
    /// 🏁️ Reports that the read, staged work and Original binding are fully retired.
    pub fn terminal_is_empty(&self) -> bool { self.binding.is_none() && self.read.is_none() && self.staging.is_none() && self.source.is_none() && self.read_close.is_none() && self.staging_close.is_none() && self.source_close.is_none() && !self.failed && !self.closing }
    /// ♻️ Returns each resident state through the initiating Original caller, including cancellation.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(true) }
        if !self.binding.is_some_and(|binding| binding.matches(cx)) { return Err(ValueError::invariant("root read changed its original caller").into()) }
        if cx.retirement_should_yield() { return Ok(false) }
        if !self.closing {
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.closing = true;
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            })?;
            return Ok(false)
        }
        if !retire_slot(&mut self.staging, &mut self.staging_close, cx)? { return Ok(false) }
        if !retire_slot(&mut self.source, &mut self.source_close, cx)? { return Ok(false) }
        if !retire_slot(&mut self.read, &mut self.read_close, cx)? { return Ok(false) }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<semio_framework_job::OriginalSourceBinding>>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.binding = None; self.failed = false; self.closing = false;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.terminal_is_empty())
    }
}
impl<T: RetireOwned + Sync> Drop for OwnedRootRead<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "root read requires paid close") }
}


impl<T: RetireOwned + Sync> OwnedRootRead<T> {
    /// 📖️ Borrows the ready read only for its Original caller.
    pub fn read_for_original(&self, cx: &StepContext<'_>) -> Result<&SnapshotRead<T>, ValueError> {
        if !self.is_ready() || !self.binding.is_some_and(|binding| binding.matches(cx)) { return Err(ValueError::invariant("sealed root read is not ready for its original caller")); }
        self.source.as_ref().and_then(RetainedCloneSource::original_authority).ok_or_else(|| ValueError::invariant("sealed root read lost its original authority"))
    }
}

/// 🎟️ Issues and seals an exact Store read with its Original caller.
pub fn admit_owned_root_read<A: ArtifactApp>(root: &store::ArtifactStore<A::Snapshot, A::Mutation>, parent_id: &str, owner: &mut OwnedRootRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> where A::Snapshot: RetireOwned + Sync {
        cx.original_source_parent()?;
        if owner.closing || owner.failed { return Err(ValueError::invariant("root read requires retirement").into()) }
        if owner.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("root read changed its original caller").into()) }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false) }
        if parent_id.is_empty() || parent_id.len() > 256 || A::DOCUMENT_SCHEMA.len() > 256 { return Err(ValueError::invariant("root read parent identity is invalid").into()) }
        if owner.binding.is_none() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<semio_framework_job::OriginalSourceBinding>>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false) }
            let binding = semio_framework_job::OriginalSourceBinding::borrow(cx);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); owner.binding = Some(binding); return Ok(false)
        }
        let root_work = (4 * (parent_id.len() + A::DOCUMENT_SCHEMA.len()) + 64) as u64;
        if cx.fuel_remaining() < root_work { return Ok(false) }
        cx.consume_fuel(root_work);
        let generation = root.cursor.generation(&root.wire);
        let revision = root.cursor.content_revision(&root.wire);
        let valid = |read: &SnapshotRead<A::Snapshot>| !root.log.envelope_detached && root.log.envelope.id == parent_id && root.log.envelope.schema == A::DOCUMENT_SCHEMA
            && root.cursor.generation(&root.wire) == generation && root.cursor.content_revision(&root.wire) == revision
            && root.owners.snapshot_read_leases.owns_read(read) && read.commit_authority_matches(generation, revision)
            && read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()));
        if owner.is_ready() {
            let read = owner.source.as_ref().and_then(RetainedCloneSource::original_authority).ok_or_else(|| ValueError::invariant("sealed root read is absent"))?;
            if !valid(read) { return Err(ValueError::invariant("sealed root read is stale or foreign").into()) }
            return Ok(true)
        }
        let flag = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
        if owner.read.is_none() && owner.staging.is_none() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<SnapshotRead<A::Snapshot>>>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() < 2 || cx.retained_grant().maximum_items < 3 || !cx.retained_work_can_enter(demand) { return Ok(false) }
            cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = true;
            if root.log.envelope_detached || root.log.envelope.id != parent_id || root.log.envelope.schema != A::DOCUMENT_SCHEMA { return Err(ValueError::invariant("root read parent does not match the Store").into()) }
            let read = root.snapshot_read_original()?;
            *owner.read = Some(read);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<SnapshotRead<A::Snapshot>>>(), ..Default::default() })?;
            if !valid(owner.read.as_ref().expect("issued read retained")) { return Err(ValueError::invariant("issued root read changed its Store authority").into()) }
            cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = false; return Ok(false)
        }
        if owner.staging.is_none() {
            let bytes = size_of::<Option<SnapshotRead<A::Snapshot>>>() + size_of::<Option<SnapshotReadSourceStaging<A::Snapshot>>>();
            let demand = RetirementDemand { copy_bytes: bytes + 2 * size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() < 3 || cx.retained_grant().maximum_items < 3 || !cx.retained_work_can_enter(demand) { return Ok(false) }
            if !valid(owner.read.as_ref().expect("unsealed root read retained")) { return Err(ValueError::invariant("unsealed root read is stale or foreign").into()) }
            cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = true;
            *owner.staging = Some(SnapshotReadSourceStaging::default());
            let read = owner.read.take().expect("unsealed root read retained");
            if let Err((error, read)) = owner.staging.as_mut().expect("staging installed").begin(read) {
                *owner.read = Some(read);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
                return Err(error.into())
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
            cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = false; return Ok(false)
        }
        let staging = owner.staging.as_ref().expect("root staging retained");
        let read = staging.original_authority().ok_or_else(|| ValueError::invariant("staged root read lost its original authority"))?;
        if !valid(read) { return Err(ValueError::invariant("staged root read is stale or foreign").into()) }
        let mut demand = staging.next_demand()?;
        let work = staging.next_advance_work_demand()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(2 * size_of::<bool>()).ok_or_else(|| ValueError::invariant("root read staging quote overflow"))?;
        if cx.fuel_remaining() < work.saturating_add(2) || cx.retained_grant().maximum_items < 3 || !cx.retained_work_can_enter(demand) { return Ok(false) }
        cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = true;
        let mut grant = cx.retained_grant();
        grant.maximum_items -= 1; grant.maximum_copy_bytes -= size_of::<bool>();
        if let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| owner.staging.as_mut().expect("staging retained").step(&mut owner.source, effect))? {
            semio_framework_job::receive_original_retained_work(cx, turn)?;
        }
        cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = false;
        Ok(owner.is_ready())
}
