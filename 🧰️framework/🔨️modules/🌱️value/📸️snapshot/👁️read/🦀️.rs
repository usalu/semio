//! 👁️ Original generation leases, immutable reads and bounded return/retirement custody.
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, SnapshotRetirementFactory, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use std::{marker::PhantomData, mem::{size_of, size_of_val}, sync::Arc};
pub use semio_framework_value_snapshot_read_registry::*;
pub struct SnapshotReadLeaseRegistryOwner(Option<SnapshotReadRegistryAliasRetirement>);

impl SnapshotReadLeaseRegistryOwner {
    /// 🧳️ Receives the exact admitted registry handle without constructing another registry.
    pub fn from_original(registry:SnapshotReadRegistryHandle)->Self{Self(Some(SnapshotReadRegistryAliasRetirement::new(registry)))}
    /// 🧳️ Borrows the alias only while it still holds a registry, because a funded-closed alias has no registry left to read.
    fn live(&self)->Option<&SnapshotReadRegistryAliasRetirement>{self.0.as_ref().filter(|owner|!owner.closed())}
    /// 🪪️ Checks the exact live issuer without dereferencing a retiring registry alias.
    pub fn owns_read<T: ?Sized>(&self, read: &SnapshotRead<T>) -> bool {
        self.0.as_ref().is_some_and(|owner| read.lease.as_ref().is_some_and(|lease| owner.ptr_eq(&lease.registry)))
    }
    pub fn returned_count(&self) -> usize { self.live().map_or(0, |owner| owner.returned_count()) }
    pub fn returned_under_pressure(&self)->bool{self.live().is_some_and(|owner|owner.returned_under_pressure())}
    pub fn has_headroom(&self)->bool{self.live().is_none_or(|owner|owner.has_headroom())}
    pub fn has_returned(&self)->bool{self.live().is_some_and(|owner|SnapshotReadLeaseRegistry::has_returned(owner))}

    pub fn new() -> Self { Self(Some(SnapshotReadRegistryAliasRetirement::new(SnapshotReadRegistryHandle::new()))) }
    pub fn terminal_is_empty(&self) -> bool { self.live().is_none_or(|owner| SnapshotReadLeaseRegistry::terminal_is_empty(owner)) }
    pub fn closed(&self) -> bool { self.0.is_none() }
    pub fn occupied_count(&self) -> usize { self.live().map_or(0, |owner| owner.occupied_count()) }
    pub fn empty_backing_demands(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> { self.live().map_or(Ok(Default::default()), |owner| owner.empty_backing_demands()) }
    pub fn close_empty_backing_step(&self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{self.live().map_or(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0},|owner|owner.close_empty_backing_step(effect))}
    /// 📚️ Quotes the next step of registry retirement, including the final move out of its owner slot.
    pub fn custody_demands(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> { snapshot_registry_alias_demands(&self.0) }
    /// 🪜️ Releases the registry's own custody one frame or page at a time once it is the sole terminal owner.
    pub fn close_custody_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if self.0.as_ref().is_some_and(|owner| !owner.closed() && (owner.strong_count() != 1 || !SnapshotReadLeaseRegistry::terminal_is_empty(owner))) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }); }
        snapshot_registry_alias_close_step(&mut self.0, effect)
    }
}

impl std::ops::Deref for SnapshotReadLeaseRegistryOwner {
    type Target = SnapshotReadRegistryHandle;
    fn deref(&self) -> &Self::Target { self.0.as_ref().expect("snapshot registry is unavailable after exact owned close").alias_handle() }
}

/// 🔐️ Returns only the exact original read while its registry slot protects the payload alias.
pub fn try_return_original_snapshot_read<T: ?Sized>(owner: &mut Option<Arc<T>>, lease: &mut Option<SnapshotReadLease>) -> Result<SnapshotReadReturn, ()> {
    let fields = lease.as_ref().ok_or(())?;
    let original_owner = owner.as_ref().ok_or(())?;
    let state = fields.registry.state.try_lock().map_err(|_| ())?;
    let index = fields.index as usize;
    if index >= SNAPSHOT_READ_LEASE_CAPACITY || !state.slots.resident() || state.occupied[index / 64] & (1 << (index % 64)) == 0 { return Err(()); }
    let slot = unsafe { state.slots[index].assume_init_ref() };
    if slot.generation != fields.generation || Arc::as_ptr(&slot.owner) as *const () != Arc::as_ptr(original_owner) as *const () { return Err(()); }
    fields.registry.lease_generations[index].compare_exchange(fields.generation, fields.generation | (1u64 << 63), std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire).map_err(|_| ())?;
    fields.registry.returned.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    drop(owner.take());
    drop(state);
    let (registry, index, generation) = lease.take().expect("validated original read lease").disarm();
    Ok(SnapshotReadReturn { registry, index, generation })
}

/// 🧾 Exact returned-read ticket retained by a mounted owner until store maintenance reclaims it.
pub struct SnapshotReadReturn {
    pub(crate) registry: SnapshotReadRegistryHandle,
    pub(crate) index: u16,
    pub(crate) generation: u64,
}

impl SnapshotReadReturn {
    pub fn terminal_is_empty(&self) -> bool {
        !self.registry.contains(self.index, self.generation)
    }
}

pub struct SnapshotRead<T: ?Sized> {
    pub(crate) owner: Option<Arc<T>>,
    pub(crate) lease: Option<SnapshotReadLease>,
    capture: Option<(u64, [u8; 32])>,
}

impl<T: ?Sized> SnapshotRead<T> {
    pub fn release_original_alias(&mut self) -> bool { self.owner.take().is_some() }
    pub fn return_original_lease(&mut self) -> Option<SnapshotReadRegistryAliasRetirement> { let mut lease = self.lease.take()?; lease.return_now(); Some(SnapshotReadRegistryAliasRetirement::new(lease.disarm().0)) }

    pub fn belongs_to(&self, registry: &SnapshotReadRegistryHandle) -> bool { self.lease.as_ref().is_some_and(|lease| lease.registry.ptr_eq(registry)) }
    pub fn terminal_is_empty(&self) -> bool { self.owner.is_none() && self.lease.is_none() }
    pub fn lease_identity(&self) -> Option<(usize, u16, u64)> { self.lease.as_ref().map(|lease| (lease.registry.identity(), lease.index, lease.generation)) }

    /// 📏️ Quotes the captured read and the registry's original shared-root header.
    pub fn capture_copy_byte_demand() -> usize { size_of::<Self>() + size_of::<Arc<T>>() }

    pub fn new(owner: Arc<T>, lease: SnapshotReadLease) -> Self {
        Self { owner: Some(owner), lease: Some(lease), capture: None }
    }

    /// 🪪️ Captures the issuer's matching Store cursor at the point its exact owner is leased.
    pub fn new_captured(owner: Arc<T>, lease: SnapshotReadLease, generation: u64, revision: [u8; 32]) -> Self {
        Self { owner: Some(owner), lease: Some(lease), capture: Some((generation, revision)) }
    }

    /// 🪶️ Borrows the original alias only while it is still held by this read.
    pub fn try_get(&self) -> Option<&T> {
        self.owner.as_deref()
    }

    /// 🗿️ Borrows the captured immutable value without exposing its owner.
    pub fn get(&self) -> &T {
        self.owner.as_deref().expect("live snapshot read owner is present")
    }

    /// 🏛️ Revalidates this lease against the store-owned event authority without reading
    /// a session-local registry. A concurrent publication produces an odd or changed sequence and
    /// therefore fails closed.
    pub fn commit_authority_matches(&self, generation: u64, revision: [u8; 32]) -> bool {
        self.owner.is_some() && self.capture == Some((generation, revision)) && self.lease.as_ref().is_some_and(|lease| lease.registry.authority_matches(generation, revision))
    }

    /// 🧬️ Stages this original captured lease as source authority without replacing its registry.
    pub fn source_admission(self) -> Result<semio_framework_value::retained_clone::RetainedCloneSourceAdmission<T, Self>, (ValueError, Self)>
    where
        T: Sized + semio_framework_value::retirement::RetireOwned + Sync,
    {
        if self.owner.is_none() { return Err((ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "snapshot read source requires its captured root"), self)); }
        Ok(semio_framework_value::retained_clone::RetainedCloneSource::admission_borrowed(self))
    }

    /// 🌱️ Starts a bounded admission from the same validated snapshot lease.
    pub fn source_admission_birth(self) -> Result<semio_framework_value::retained_clone::RetainedCloneSourceAdmissionBirth<T, Self>, (ValueError, Self)>
    where
        T: Sized + semio_framework_value::retirement::RetireOwned + Sync,
    {
        if self.owner.is_none() { return Err((ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "snapshot read source requires its captured root"), self)); }
        Ok(semio_framework_value::retained_clone::RetainedCloneSourceAdmissionBirth::new(self))
    }

    /// 🧹 Returns this lease to its exact registry while the registry retains the snapshot
    /// root for its own one-owner maintenance cursor.
    pub fn return_to_registry(mut self) -> bool {
        return_snapshot_read(&mut self.owner, &mut self.lease, || {})
    }

    /// 🧳️ Rejected return preserves the original read rather than consuming its registry custody.
    pub fn try_return_to_registry_witness(mut self)->Result<SnapshotReadReturn,Self>{
        match try_return_original_snapshot_read(&mut self.owner, &mut self.lease) { Ok(witness) => Ok(witness), Err(()) => Err(self) }
    }
    /// 📋️ Returns this lease and hands the caller an exact generation witness for store retirement.
    pub fn return_to_registry_witness(mut self) -> Option<SnapshotReadReturn> {
        let lease = self.lease.as_ref()?;
        let witness = SnapshotReadReturn { registry: lease.registry.clone(), index: lease.index, generation: lease.generation };
        if !return_snapshot_read(&mut self.owner, &mut self.lease, || {}) {
            return None;
        }
        Some(witness)
    }
}

impl<T: semio_framework_value::retirement::RetireOwned + Sync + 'static> semio_framework_value::retained_clone::OriginalSourceProjection<T> for SnapshotRead<T> {
    fn projection_work_demand(&self) -> Result<u64, ValueError> { Ok(1) }
    fn project_source<'reply, 'source>(&'source self, effect: &mut RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalProjectionReply<'reply, 'source, T>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply, std::ptr::NonNull<T>, ValueError>, ValueError> {
        if !effect.performed(1)? { return Ok(reply.complete(Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "snapshot read projection exceeded its original work")))); }
        Ok(reply.complete(Ok(self.get())))
    }
    fn recover_source_projection<'reply, 'source>(&'source self, _: &mut RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalProjectionReply<'reply, 'source, T>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply, std::ptr::NonNull<T>, ValueError>, ValueError> { Ok(reply.pending()) }
}

impl<T: Send + Sync + 'static> SnapshotRead<T> {
    /// 🪞️ Moves the original captured root and lease into erased custody without cloning or allocating.
    pub fn into_erased(mut self) -> ErasedSnapshotRead {
        ErasedSnapshotRead { owner: self.owner.take().map(|owner| owner as Arc<dyn std::any::Any + Send + Sync>), lease: self.lease.take(), capture: self.capture }
    }
}

impl<T: ?Sized> Drop for SnapshotRead<T> {
    fn drop(&mut self) {
        let _ = return_snapshot_read(&mut self.owner, &mut self.lease, || {});
    }
}

impl<T: ?Sized> std::ops::Deref for SnapshotRead<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

/// 🧰 Type-erased snapshot capability used only until a composition view selects its
/// repository-owned concrete artifact type.
pub struct ErasedSnapshotRead {
    pub(crate) owner: Option<Arc<dyn std::any::Any + Send + Sync>>,
    pub(crate) lease: Option<SnapshotReadLease>,
    capture: Option<(u64, [u8; 32])>,
}

impl ErasedSnapshotRead {
    pub fn belongs_to(&self, registry: &SnapshotReadRegistryHandle) -> bool { self.lease.as_ref().is_some_and(|lease| lease.registry.ptr_eq(registry)) }
    pub fn terminal_is_empty(&self) -> bool { self.owner.is_none() && self.lease.is_none() }
    pub fn lease_identity(&self) -> Option<(usize, u16, u64)> { self.lease.as_ref().map(|lease| (lease.registry.identity(), lease.index, lease.generation)) }

    /// 🐙️ Revalidates the original erased lease against its issuer's current event authority.
    pub fn commit_authority_matches(&self,generation:u64,revision:[u8;32])->bool{
        self.owner.is_some()&&self.capture==Some((generation,revision))&&self.lease.as_ref().is_some_and(|lease|lease.registry.authority_matches(generation,revision))
    }
    /// ⚛️ Generation leases use the registry's fixed inline atomics and allocate no per-read backing.
    pub const LEASE_ALLOCATION_BYTES: usize = 0;

    /// 📥️ Quotes the original private read, fixed registry slot and exact return metadata.
    pub fn prepared_return_demands() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { depth: 2, ..Default::default() }
    }

    /// 🎟️ Issues a fixed registry slot without allocating or copying snapshot payload.
    pub fn prepared_read_demands() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { depth: 2, ..Default::default() } }

    pub fn new<T: Send + Sync + 'static>(owner: Arc<T>, lease: SnapshotReadLease) -> Self {
        Self { owner: Some(owner), lease: Some(lease), capture: None }
    }

    /// 🪪️ Captures a trusted Store-issued root together with its exact cursor.
    pub fn new_captured<T: Send + Sync + 'static>(owner: Arc<T>, lease: SnapshotReadLease, generation: u64, revision: [u8; 32]) -> Self {
        Self { owner: Some(owner), lease: Some(lease), capture: Some((generation, revision)) }
    }

    /// 💎️ Acquires another genuine lease over this exact captured root and original issuer without allocating.
    pub fn try_duplicate(&self) -> Result<Self, ValueError> {
        let owner = self.owner.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original erased read has no captured root"))?;
        let lease = self.lease.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original erased read has no captured lease"))?;
        let mut state = lease.registry.state.try_lock().map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "original read issuer is busy"))?;
        let index = lease.index as usize;
        if state.occupied[index / 64] & (1 << (index % 64)) == 0 || lease.registry.lease_generations[index].load(std::sync::atomic::Ordering::Acquire) != lease.generation { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original read generation is unavailable")); }
        let slot = unsafe { state.slots[index].assume_init_ref() };
        if slot.generation != lease.generation || !Arc::ptr_eq(&slot.owner, owner) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original read issuer root changed")); }
        if state.free_len == 0 || !state.slots.resident() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "original read issuer has no vacant slot")); }
        let generation = state.next_generation.checked_add(1).filter(|generation| *generation < 1u64 << 63).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "original read issuer generation exhausted"))?;
        let next = state.free[state.free_read] as usize;
        state.free_read = (state.free_read + 1) % SNAPSHOT_READ_LEASE_CAPACITY;
        state.free_len -= 1;
        state.next_generation = generation;
        state.slots[next].write(SnapshotReadLeaseSlot { generation, owner: Arc::clone(owner) });
        lease.registry.lease_generations[next].store(generation, std::sync::atomic::Ordering::Release);
        state.occupied[next / 64] |= 1 << (next % 64);
        Ok(Self { owner: Some(Arc::clone(owner)), lease: Some(SnapshotReadLease { registry: lease.registry.clone(), index: next as u16, generation }), capture: self.capture })
    }
    pub fn typed<T: Send + Sync + 'static>(&self) -> Option<SnapshotReadRef<'_, T>> {
        self.owner.as_deref()?.downcast_ref::<T>().map(|owner| SnapshotReadRef { owner })
    }

    /// ⌨️ Moves this original erased root and lease into typed custody; mismatch returns the exact original read.
    pub fn try_into_typed<T: Send + Sync + 'static>(mut self) -> Result<SnapshotRead<T>, Self> {
        if self.lease.is_none() { return Err(self); }
        let Some(owner) = self.owner.take() else { return Err(self); };
        match owner.downcast::<T>() {
            Ok(owner) => Ok(SnapshotRead { owner: Some(owner), lease: self.lease.take(), capture: self.capture }),
            Err(owner) => { self.owner = Some(owner); Err(self) }
        }
    }
    /// 🎯️ Borrows one exact concrete owner without exposing or cloning its retained `Arc`.
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.owner.as_deref()?.downcast_ref::<T>()
    }

    pub fn admit_retirement<T: Send + Sync + 'static>(&mut self, registry: &SnapshotReadRegistryHandle, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<T>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress)>, OriginalRetirementFailure> {
        let refuse = |error: ValueError| RetainedWorkOutcome { result: Err(error.into()), work: 0 };
        let Some(lease) = self.lease.as_ref().filter(|lease| lease.registry.ptr_eq(registry)) else { return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "read admission requires its original registry")); };
        if self.owner.as_deref().is_none_or(|owner| !owner.is::<T>()) { return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "read admission requires its original concrete owner")); }
        let Ok(mut state) = registry.state.try_lock() else { return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "read admission registry is busy")); };
        let index = lease.index as usize;
        let mask = 1 << (index % 64);
        if state.occupied[index / 64] & mask == 0 || registry.lease_generations[index].load(std::sync::atomic::Ordering::Acquire) != lease.generation { return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "read admission generation is stale")); }
        let slot = unsafe { state.slots[index].assume_init_ref() };
        if slot.generation != lease.generation || self.owner.as_ref().is_none_or(|owner| !Arc::ptr_eq(&slot.owner, owner)) { return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "read admission must preserve its exact original slot")); }
        let Some(taken) = self.owner.take() else { return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "read admission requires its original concrete owner")); };
        let typed = match taken.downcast::<T>() { Ok(typed) => typed, Err(taken) => { self.owner = Some(taken); return refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "read admission requires its original concrete owner")); } };
        let mut original = Some(typed);
        let mut alias = Some(Arc::clone(factory));
        let mut output = None;
        let turn = settle_inline_poll(ArcRootRetirement::admit_original(&mut original, &mut alias, &mut output, effect), "read admission left its producer reply pending");
        drop(alias);
        if let Some(original) = original.take() { self.owner = Some(original); }
        let progress = match turn.result {
            Ok(step) => step.progress(),
            Err(error) => return RetainedWorkOutcome { result: Err(error.into()), work: turn.work },
        };
        let Some(admitted) = output else { return RetainedWorkOutcome { result: Ok(None), work: turn.work }; };
        let slot = unsafe { state.slots[index].assume_init_read() };
        state.occupied[index / 64] &= !mask;
        let write = (state.free_read + state.free_len) % SNAPSHOT_READ_LEASE_CAPACITY;
        state.free[write] = index as u16;
        state.free_len += 1;
        registry.lease_generations[index].store(0, std::sync::atomic::Ordering::Release);
        drop(slot);
        self.lease.take();
        RetainedWorkOutcome { result: Ok(Some((admitted, progress))), work: turn.work }
    }

    pub fn into_typed<T: Send + Sync + 'static>(mut self, registry: &SnapshotReadRegistryHandle) -> Result<Arc<T>, Self> {
        if self.lease.as_ref().is_none_or(|lease| !lease.registry.ptr_eq(registry)) || self.owner.as_deref().is_none_or(|owner| !owner.is::<T>()) {
            return Err(self);
        }
        let lease = self.lease.take().expect("validated snapshot read lease is present");
        let owner = self.owner.take().expect("validated snapshot read owner is present").downcast::<T>().expect("validated snapshot read type");
        let guard = match registry.try_take(lease.index, lease.generation) {
            Ok(guard) => guard,
            Err(_) => {
                self.owner = Some(owner);
                self.lease = Some(lease);
                return Err(self);
            }
        };
        drop(guard);
        Ok(owner)
    }
}

impl Drop for ErasedSnapshotRead {
    fn drop(&mut self) {
        let _ = return_snapshot_read(&mut self.owner, &mut self.lease, || {});
    }
}

pub struct SnapshotReadRef<'a, T: ?Sized> {
    owner: &'a T,
}

impl<T: ?Sized> std::ops::Deref for SnapshotReadRef<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.owner
    }
}





pub fn artifact_retirement_owned_birth_demands<T: semio_framework_value::retirement::RetireOwned>(pending: &Option<T>) -> Result<semio_framework_value::RetirementDemand, ValueError> {
    let Some(original) = pending.as_ref() else { return Ok(Default::default()) };
    let mut demand = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(original)?;
    demand.depth += 1;
    Ok(demand)
}

pub fn artifact_retirement_admit_owned<T: semio_framework_value::retirement::RetireOwned>(pending: &mut Option<T>, active: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
    let grant = effect.grant();
    let mut work = 0;
    let result = (|| {
        let empty = RetainedCloneProgress::default();
        if active.is_some() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "typed admission requires an empty original child slot")); }
        if pending.is_none() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 || effect.maximum_work_units() == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand = artifact_retirement_owned_birth_demands(pending)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "typed child birth exceeds admitted parent depth")); }
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(empty)); }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        let turn = semio_framework_value::retirement::admit_owned_retirement(pending, &mut effect.nested(child));
        work += turn.work;
        match turn.result? {
            Some((owner, progress)) => {
                *active = Some(owner);
                semio_framework_value::retained_clone::admit_retained_clone_progress(child, progress, "typed child birth")?;
                if progress.copied_bytes != demand.copy_bytes || progress.retained_capacity_bytes != demand.capacity_bytes { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "typed child birth receipt differs from its exact current frame quote")); }
                Ok(RetainedCloneStep::Progress(progress))
            }
            None => Ok(RetainedCloneStep::Progress(empty)),
        }
    })();
    RetainedWorkOutcome { result, work }
}

pub fn artifact_retirement_shared_lease_birth_demands<T: semio_framework_value::retirement::RetireOwned + Sync>(pending: &Option<Arc<T>>) -> Result<semio_framework_value::RetirementDemand, ValueError> {
    if pending.is_none() { return Ok(Default::default()); }
    if !T::controlled_retirement_supported() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "shared lease has no controlled owner authority")); }
    let mut demand = retained_read_retirement::arc_lease_admission_demand::<T>(); demand.depth += 1; Ok(demand)
}

pub fn artifact_retirement_admit_shared_lease<T: semio_framework_value::retirement::RetireOwned + Sync>(pending: &mut Option<Arc<T>>, active: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
    let grant = effect.grant();
    let mut work = 0;
    let result = (|| {
        let empty = RetainedCloneProgress::default();
        if active.is_some() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "lease admission requires an empty original child slot")); }
        if pending.is_none() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 || effect.maximum_work_units() == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand = artifact_retirement_shared_lease_birth_demands(pending)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "lease birth exceeds admitted parent depth")); }
        if grant.maximum_capacity_bytes < demand.capacity_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        let turn = retained_read_retirement::admit_arc_lease(pending, &mut effect.nested(child));
        work += turn.work;
        match turn.result.map_err(failure_value_error)? {
            Some((owner, progress)) => { *active = Some(owner); Ok(RetainedCloneStep::Progress(progress)) }
            None => Ok(RetainedCloneStep::Progress(empty)),
        }
    })();
    RetainedWorkOutcome { result, work }
}

type ReturnedAdmission = RetainedWorkOutcome<Option<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress)>, OriginalRetirementFailure>;

fn admit_returned_root<P: Send + Sync + 'static>(registry: &SnapshotReadLeaseRegistry, active: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>, admission: impl FnOnce(&mut Option<Arc<P>>, &mut RetainedAllocationEffect<'_>) -> ReturnedAdmission) -> semio_framework_value::OriginalRetirementOutcome {
    let grant = effect.grant();
    let turn = registry.try_admit_one_returned::<P, _>(effect, admission);
    let result = match turn.result {
        Ok((owner, receipt)) => { *active = owner; if !receipt.fits(grant) { Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "returned read admission exceeded its original grant").into()) } else { Ok(RetainedCloneStep::Progress(receipt)) } },
        Err(SnapshotReadReturnedRefusal::Lease(SnapshotReadLeaseRefusal::Busy)) => Ok(RetainedCloneStep::Progress(Default::default())),
        Err(reason) => Err(reason.into_failure()),
    };
    RetainedWorkOutcome { result, work: turn.work }
}

pub fn advance_returned_snapshot_read<P: Send + Sync + 'static>(
    registry: &SnapshotReadLeaseRegistry,
    active: &mut Option<Box<dyn ErasedSnapshotRetirement>>,
    factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> OriginalRetirementPoll {
    let done = |result: Result<RetainedCloneStep, OriginalRetirementFailure>| RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: 0 });
    if effect.grant().maximum_items == 0 { return done(Ok(RetainedCloneStep::Progress(Default::default()))); }
    if active.is_some() { return artifact_retirement_box_close_step(active, effect.grant().maximum_copy_bytes, effect); }
    if !registry.has_returned() { return done(Ok(RetainedCloneStep::Complete(Default::default()))); }
    RetainedWorkPoll::Complete(admit_returned_root::<P>(registry, active, effect, |root, effect| {
        let mut alias = Some(Arc::clone(factory));
        let mut output = None;
        let turn = settle_inline_poll(ArcRootRetirement::admit_original(root, &mut alias, &mut output, effect), "returned read admission left its producer reply pending");
        drop(alias);
        RetainedWorkOutcome { result: turn.result.map(|step| output.take().map(|owner| (owner, step.progress()))).map_err(Into::into), work: turn.work }
    }))
}

pub fn advance_returned_snapshot_read_root<P: Send + Sync + 'static>(
    registry: &SnapshotReadLeaseRegistry,
    active: &mut Option<Box<dyn ErasedSnapshotRetirement>>,
    factory: &Arc<dyn SnapshotRetirementFactory<P>>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> OriginalRetirementPoll {
    let done = |result: Result<RetainedCloneStep, OriginalRetirementFailure>| RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: 0 });
    if effect.grant().maximum_items == 0 { return done(Ok(RetainedCloneStep::Progress(Default::default()))); }
    if active.is_some() { return artifact_retirement_box_close_step(active, effect.grant().maximum_copy_bytes, effect); }
    if !registry.has_returned() { return done(Ok(RetainedCloneStep::Complete(Default::default()))); }
    RetainedWorkPoll::Complete(admit_returned_root::<P>(registry, active, effect, |root, effect| {
        let mut alias = Some(Arc::clone(factory));
        let mut output = None;
        let turn = settle_inline_poll(ArcRootRetirement::admit_snapshot(root, &mut alias, &mut output, effect), "returned read admission left its producer reply pending");
        drop(alias);
        RetainedWorkOutcome { result: turn.result.map(|step| output.take().map(|owner| (owner, step.progress()))).map_err(Into::into), work: turn.work }
    }))
}

#[path = "../../../../🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/♻️retirement/🦀️.rs"]
pub mod retained_read_retirement;
pub use semio_framework_value::factory::shared::root::{box_demands as artifact_retirement_box_demands, box_depth as artifact_retirement_box_depth, box_close_step as artifact_retirement_box_close_step};
pub use retained_read_retirement::{admit_arc_lease, arc_lease_admission_demand, arc_lease_birth_bytes};
use semio_framework_value::factory::ArcRootRetirement;
#[path = "../../../../🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/🧾️return/🦀️.rs"]
pub mod retained_read_return_retirement;
#[path = "../../../../🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/🪞️projection/🦀️.rs"]
pub mod snapshot_read_projection;
pub use snapshot_read_projection::SnapshotReadProjection;

/// 📌️ The one read a long-lived consumer retains for a store frontier (generation, content revision): every reader of that frontier reuses it instead of issuing a lease of its own, so the issuer's slot count tracks frontiers, never readers or turns.
pub struct FrontierRead<T: ?Sized> {
    generation: u64,
    revision: [u8; 32],
    read: SnapshotRead<T>,
}

impl<T: ?Sized> FrontierRead<T> {
    pub fn new(generation: u64, revision: [u8; 32], read: SnapshotRead<T>) -> Self { Self { generation, revision, read } }

    /// 🎯️ True while the retained read still belongs to this exact frontier.
    pub fn holds(&self, generation: u64, revision: [u8; 32]) -> bool { self.generation == generation && self.revision == revision }

    /// 🧳️ Hands the retained read to its reader; the reader gives it back through [`Self::new`] or lets it return.
    pub fn into_read(self) -> SnapshotRead<T> { self.read }
}

#[cfg(test)]
extern crate self as semio_framework_value_snapshot_read;
#[cfg(any(test, feature = "testkit"))]
#[path = "🧪️testing/👥️presence-retirement/🦀️.rs"]
pub mod presence_test_retirement;

#[cfg(test)]
#[path="🧪️tests/👥️presence/🦀️.rs"]
mod presence_read_tests;

#[cfg(test)]
#[path="../../../../🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/♻️snapshot-read-retirement/🦀️.rs"]
mod returned_retirement_tests;

#[cfg(test)]
#[path = "🧪️tests/🎟️typed-retirement/🦀️.rs"]
mod typed_retirement_tests;

#[cfg(test)]
#[path="🧪️tests/🔒️registry-lock/🦀️.rs"]
mod registry_lock_tests;

#[path="🪜️staging/🦀️.rs"]
pub mod source_staging;
pub use source_staging::{boxed_source_admission_release_demand,release_boxed_source_admission_into,BoxedOriginalSourceStaging,ResidentOriginalSource,ResidentOriginalSourcePair,OriginalSourcePair,OriginalSourceStaging,SnapshotReadSourceStaging};

#[path="🔗️source/🦀️.rs"]
pub mod captured_snapshot_source;
pub use captured_snapshot_source::CapturedSnapshotSource;

#[path="👥️duplicate/🦀️.rs"]
mod original_duplicate;
#[path="📋️field-clone/🦀️.rs"]
pub mod field_clone;
pub use field_clone::SnapshotReadFieldClone;

