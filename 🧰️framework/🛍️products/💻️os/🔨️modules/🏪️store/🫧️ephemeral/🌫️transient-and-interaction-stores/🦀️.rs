//! 🌫️ Transient and interaction stores: the transient store with its retirement and the interaction store with its default and operations. See [`super`].

use super::*;

/// 🫧️ The TRANSIENT lane's store: ephemeral LOCAL-ONLY UI state.
///
/// 🎯️ Presence minus the roster. Nothing here is ever shared, persisted, packed, checkpointed or
/// undone — it is exactly the state that used to hide in plugin `thread_local!`s and untyped shell
/// fields, given a typed home so it can be reached only through `Emit`/`Lanes` like every other
/// lane. If a value must survive a reload it belongs in `config`; if a peer must see it, in
/// `presence`; if it is document content, in the artifact (or its draft).
pub struct TransientStore<P, Mutation> {
    pub(super) current: Option<Arc<P>>,
    pub(super) reads: Option<SnapshotReadRegistryHandle>,
    pub(super) close_started: bool,
    active_returned_read: Option<Box<dyn ErasedSnapshotRetirement>>,
    pub(super) generation: u64,
    pub(super) published_keys: [Option<(u64, u64)>; 16],
    pub(super) _mutation: PhantomData<fn() -> Mutation>,
}

impl<P,Mutation> TransientStore<P,Mutation>{
    /// 📏️ Quotes only this original typed root and Store header; registry birth has its own native cursor.
    pub fn original_birth_demands()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:2*size_of::<Self>()+size_of::<P>(),capacity_bytes:semio_framework_value::shared_retirement_allocation_bytes::<P>(),depth:2,..Default::default()}}

    /// 🌱️ Moves the actual source and admitted registry into the native transient lane without a default or clone.
    pub fn admit_original(current:&mut Option<P>,reads:&mut Option<SnapshotReadRegistryHandle>,grant:RetainedCloneGrant)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{let d=Self::original_birth_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(None)}if current.is_none()||reads.is_none(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"native transient birth requires its original typed source and read registry"))}let value=Self{current:Some(Arc::new(current.take().unwrap())),reads:reads.take(),close_started:false,active_returned_read:None,generation:0,published_keys:[None;16],_mutation:PhantomData};Ok(Some((value,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()})))}
}

// 🚫️async: E1 impl of external `Default` — signature fixed outside this repo.
impl<P: Default, Mutation: super::Mutation<P>> Default for TransientStore<P, Mutation> {
    fn default() -> Self {
        Self::new(P::default())
    }
}

impl<P, Mutation: super::Mutation<P>> TransientStore<P, Mutation> {
    /// 🚫️async: E1 pure constructor, consumed by `Default::default()` — see R9.
    pub fn new(current: P) -> Self {
        Self { current: Some(Arc::new(current)), reads: Some(SnapshotReadRegistryHandle::new()), close_started: false, active_returned_read: None, generation: 0, published_keys: [None; 16], _mutation: PhantomData }
    }

    /// 🪞️ Borrows the committed root while it remains present, without retaining it.
    pub fn current_ref(&self) -> Option<&P> {
        self.current.as_deref()
    }

    pub async fn current(&self) -> &P {
        self.current.as_ref().expect("live transient root remains").as_ref()
    }

    /// 🧵️ Captures the event-maintained transient root without cloning its payload.
    pub fn current_root(&self) -> Arc<P> {
        self.current.as_ref().expect("live transient root remains").clone()
    }

    /// 🧵️ Captures one tracked transient root capability for retained work.
    pub fn current_read(&self) -> Result<SnapshotRead<P>, String>
    where
        P: Send + Sync + 'static,
    {
        self.current_read_original().map_err(|error|error.to_string())
    }

    /// 🎟️ The existing transient registry lends its exact source and allocation-free native refusal.
    pub fn current_read_original(&self)->Result<SnapshotRead<P>,ValueError> where P:Send+Sync+'static {
        let owner=Arc::clone(self.current.as_ref().expect("live transient root remains"));
        let lease=self.reads.as_ref().expect("live transient read registry remains").try_issue_original(owner.clone()).map_err(|(error,_original)|error.into_value_error())?;
        Ok(SnapshotRead::new(owner,lease))
    }

    /// 🧰️ Captures the same tracked capability across a heterogeneous owner registry.
    pub fn current_read_erased(&self) -> Result<ErasedSnapshotRead, String> where P:Send+Sync+'static {
        self.current_read_original().map(SnapshotRead::into_erased).map_err(|error|error.to_string())
    }

    /// 🧹️ Advances one returned read through its exact owned-value retirement authority.
    pub fn maintenance_returned_reads_step(&mut self, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<P>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll
    where
        P: Send + Sync + 'static,
    {
        match self.reads.as_ref() { Some(reads) => advance_returned_snapshot_read(reads, &mut self.active_returned_read, factory, effect), None => semio_framework_value::RetirementPollExit::settle(effect, Ok(RetainedCloneStep::Complete(Default::default()))) }
    }

    /// 🧹️ Advances one returned read through a root-only retirement authority, for stores that own no owned-value factory.
    pub fn maintenance_returned_reads_step_root(&mut self, factory: &std::sync::Arc<dyn SnapshotRetirementFactory<P>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll
    where
        P: Send + Sync + 'static,
    {
        match self.reads.as_ref() { Some(reads) => advance_returned_snapshot_read_root(reads, &mut self.active_returned_read, factory, effect), None => semio_framework_value::RetirementPollExit::settle(effect, Ok(RetainedCloneStep::Complete(Default::default()))) }
    }

    /// 📏️ Quotes the next returned read's birth or physical retirement under a root-only retirement authority.
    pub fn maintenance_returned_reads_demands_root(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>
    where
        P: Send + Sync + 'static,
    {
        if let Some(owner) = self.active_returned_read.as_ref() { return artifact_retirement_box_demands(owner, body); }
        match self.reads.as_ref() {
            Some(reads) if reads.has_returned() => reads.returned_admission_demands::<P>(|_| semio_framework_value::RetirementDemand { depth: 1, ..semio_framework_value::factory::ArcRootRetirement::<P>::admission_demand() }).map_err(SnapshotReadLeaseRefusal::into_value_error),
            _ => Ok(Default::default()),
        }
    }

    /// 🌡️ Enough returned reads wait that the pump runs ahead of its rotation.
    pub fn returned_reads_under_pressure(&self) -> bool {
        self.reads.as_ref().is_some_and(|reads| reads.returned_under_pressure())
    }

    /// 🚰️ A turn may still take its read; otherwise it waits for the returned-read pump.
    pub fn snapshot_read_headroom(&self) -> bool {
        self.reads.as_ref().is_none_or(|reads| reads.has_headroom())
    }

    /// 🧾️ A returned read, or its active retirement, still awaits the returned-read pump.
    pub fn returned_read_pending(&self) -> bool {
        self.active_returned_read.is_some() || self.reads.as_ref().is_some_and(|reads| reads.has_returned())
    }

    pub fn returned_reads_terminal_is_empty(&self) -> bool {
        self.active_returned_read.is_none() && self.reads.as_ref().is_none_or(|reads| SnapshotReadLeaseRegistry::terminal_is_empty(reads))
    }

    /// 🔒️ A live tracked read, not yet returned, is the only owner that keeps the read registry from terminal-empty custody.
    pub fn live_read_holds_registry(&self) -> bool {
        self.active_returned_read.is_none() && self.reads.as_ref().is_some_and(|reads| !reads.has_returned() && !SnapshotReadLeaseRegistry::terminal_is_empty(reads))
    }

    pub fn current_weak(&self) -> std::sync::Weak<P> {
        self.current.as_ref().map_or_else(std::sync::Weak::new, Arc::downgrade)
    }

    pub fn current_matches(&self, root: &std::sync::Weak<P>) -> bool {
        root.upgrade().is_some_and(|root| self.current.as_ref().is_some_and(|current| Arc::ptr_eq(&root, current)))
    }

    /// ✍️ Applies transient operations atomically, without history.
    pub async fn apply(&mut self, mutations: &[Mutation]) -> protocol::MutationApplyResult<()> where P:Clone,Mutation:protocol::ColdMutation<P> {
        let mut candidate = self.current.as_ref().expect("live transient root remains").as_ref().clone();
        for mutation in mutations {
            candidate = apply_operation::<P, Mutation>(&candidate, mutation, 0).0?;
        }
        if !mutations.is_empty() {
            self.current = Some(Arc::new(candidate));
            self.generation = self.generation.wrapping_add(1);
        }
        Ok(())
    }

    pub fn begin_publish_one(
        &self,
        operation: semio_framework_job::OperationId,
        expected_generation: u64,
        mutation: Mutation,
        factory: Option<&dyn ArtifactEphemeralOneItemPreparationFactory<P, Mutation>>,
        root_retirement_factory: Option<Arc<dyn SnapshotRetirementFactory<P>>>,
    ) -> Result<ArtifactEphemeralOneItemPublication<P, Mutation>, ArtifactEphemeralOneItemAdmissionRejected<Mutation>> where P:Send+Sync+'static {
        let reject = |reason: String, mutation: Mutation| ArtifactEphemeralOneItemAdmissionRejected { reason, mutation };
        if self.close_started || self.generation != expected_generation {
            return Err(reject("transient publication generation is stale".into(), mutation));
        }
        let Some(factory) = factory else {
            return Err(reject("transient publication requires an explicit app-owned retained preparation factory".into(), mutation));
        };
        let Some(root_retirement_factory) = root_retirement_factory else {
            return Err(reject("transient publication requires an explicit local-root retirement factory".into(), mutation));
        };
        let footprint = match factory.preflight(&mutation) {
            Ok(footprint) if footprint.is_admissible() => footprint,
            Ok(_) => return Err(reject("transient publication footprint exceeds its fixed item or byte capacity".into(), mutation)),
            Err(reason) => return Err(reject(reason, mutation)),
        };
        let base=match self.current_read(){Ok(read)=>read,Err(reason)=>return Err(reject(reason,mutation))};
        let request = ArtifactEphemeralOneItemPreparationRequest { operation, generation: semio_framework_job::Generation(expected_generation), base: ArtifactEphemeralBaseRead(ArtifactEphemeralBaseOwner::TransientRead(base)), mutation };
        let preparation = match factory.begin(request) {
            Ok(preparation) => preparation,
            Err(request) => return Err(reject("transient preparation factory rejected its exact owner bundle".into(), request.mutation)),
        };
        Ok(ArtifactEphemeralOneItemPublication {
            operation,
            expected_generation,
            footprint,
            preparation: std::mem::ManuallyDrop::new(Some(preparation)),
            displaced_root_retirement: std::mem::ManuallyDrop::new(None),
            root_retirement_factory: std::mem::ManuallyDrop::new(Some(root_retirement_factory)),
            returned_read_registry: std::mem::ManuallyDrop::new(None),
            returned_read_retirement: std::mem::ManuallyDrop::new(None),
            owned_retirement_factory: std::mem::ManuallyDrop::new(None),
            receipt: std::mem::ManuallyDrop::new(None),
            retained_checkpoint: ArtifactStoreOneItemCheckpoint::default(),
            factory_retirement: [None, None],
            attempts: 0,
            published: false,
            cancel_requested: false,
            close_started: false,
            fault: std::mem::ManuallyDrop::new(None),
            phase: ArtifactStoreOneItemPublicationPhase::Preparing,
        })
    }

    /// 📬️ Begins one transient publication from a tracked base read. Displaced roots use
    /// unique-or-release retirement so a still-live tool read cannot create a close cycle.
    pub fn begin_publish_one_leased(
        &self,
        operation: semio_framework_job::OperationId,
        expected_generation: u64,
        mutation: Mutation,
        factory: &dyn ArtifactEphemeralOneItemPreparationFactory<P, Mutation>,
        owned_retirement_factory: Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,
    ) -> Result<ArtifactEphemeralOneItemPublication<P, Mutation>, ArtifactEphemeralOneItemAdmissionRejected<Mutation>>
    where
        P: Send + Sync + 'static,
    {
        let reject = |reason: String, mutation: Mutation| ArtifactEphemeralOneItemAdmissionRejected { reason, mutation };
        if self.close_started || self.generation != expected_generation {
            return Err(reject("transient publication generation is stale".into(), mutation));
        }
        let footprint = match factory.preflight(&mutation) {
            Ok(footprint) if footprint.is_admissible() => footprint,
            Ok(_) => return Err(reject("transient publication footprint exceeds its fixed item or byte capacity".into(), mutation)),
            Err(reason) => return Err(reject(reason, mutation)),
        };
        let base = match self.current_read() {
            Ok(read) => ArtifactEphemeralBaseRead(ArtifactEphemeralBaseOwner::TransientRead(read)),
            Err(reason) => return Err(reject(reason, mutation)),
        };
        let request = ArtifactEphemeralOneItemPreparationRequest { operation, generation: semio_framework_job::Generation(expected_generation), base, mutation };
        let preparation = match factory.begin(request) {
            Ok(preparation) => preparation,
            Err(request) => return Err(reject("transient preparation factory rejected its exact owner bundle".into(), request.mutation)),
        };
        Ok(ArtifactEphemeralOneItemPublication {
            operation,
            expected_generation,
            footprint,
            preparation: std::mem::ManuallyDrop::new(Some(preparation)),
            displaced_root_retirement: std::mem::ManuallyDrop::new(None),
            root_retirement_factory: std::mem::ManuallyDrop::new(None),
            returned_read_registry: std::mem::ManuallyDrop::new(Some(SnapshotReadRegistryAliasRetirement::new(self.reads.as_ref().expect("live transient read registry remains").clone()))),
            returned_read_retirement: std::mem::ManuallyDrop::new(None),
            owned_retirement_factory: std::mem::ManuallyDrop::new(Some(owned_retirement_factory)),
            receipt: std::mem::ManuallyDrop::new(None),
            retained_checkpoint: ArtifactStoreOneItemCheckpoint::default(),
            factory_retirement: [None, None],
            attempts: 0,
            published: false,
            cancel_requested: false,
            close_started: false,
            fault: std::mem::ManuallyDrop::new(None),
            phase: ArtifactStoreOneItemPublicationPhase::Preparing,
        })
    }

    /// 🕊️ Withdraws a publication that another write overtook before its commit, or that a closing store no longer admits: it retires without a fault, and its owner publishes the value again on the current generation.
    pub fn withdraw_overtaken(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>) -> bool {
        let committed = matches!(publication.phase, ArtifactStoreOneItemPublicationPhase::AwaitingAck | ArtifactStoreOneItemPublicationPhase::Closing | ArtifactStoreOneItemPublicationPhase::Complete | ArtifactStoreOneItemPublicationPhase::Fault);
        if committed || (!self.close_started && self.generation == publication.expected_generation) { return false; }
        publication.begin_close();
        true
    }

    /// ⏭️ Whether this operation's mutation is obsolete: a later operation already published one of the same overtaking key, or the store is closing. Another key writes something else and stays owed.
    pub fn supersedes(&self, operation: semio_framework_job::OperationId, mutation: &Mutation) -> bool {
        let key = mutation.overtaking_key();
        self.close_started || self.published_keys.iter().flatten().any(|(published, latest)| *published == key && *latest > operation.0)
    }

    /// 🧾️ Records the key `operation` just published, so an older mutation of that key cannot overwrite it; a full table forgets the oldest publication.
    pub fn record_published(&mut self, operation: semio_framework_job::OperationId, mutation: &Mutation) {
        let key = mutation.overtaking_key();
        let index = self.published_keys.iter().position(|row| row.is_some_and(|(published, _)| published == key)).unwrap_or_else(|| (0..self.published_keys.len()).min_by_key(|&index| self.published_keys[index].map(|(_, latest)| latest)).unwrap_or(0));
        let latest = self.published_keys[index].filter(|(published, _)| *published == key).map_or(operation.0, |(_, latest)| latest.max(operation.0));
        self.published_keys[index] = Some((key, latest));
    }

    pub fn advance_publish_one(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>, grant: ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value::NativeDecodeControl<'_>) -> Result<ArtifactStoreOneItemAdvance, ValueError>
    where P: Send + Sync + 'static {
        self.advance_publish_one_inner(publication, grant, receiving, None)
    }

    /// 📌️ Commits a requested prepared-root read with the same publication, only into an empty operation-owned slot.
    pub fn advance_publish_one_with_read(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>, grant: ArtifactStoreOneItemGrant, receiving: &mut semio_framework_value::NativeDecodeControl<'_>, read: &mut Option<ErasedSnapshotRead>) -> Result<ArtifactStoreOneItemAdvance, ValueError>
    where P: Send + Sync + 'static {
        if read.is_some() && !publication.published { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "transient publication read slot is occupied")); }
        self.advance_publish_one_inner(publication, grant, receiving, Some(read))
    }

    fn advance_publish_one_inner(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>, grant: ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value::NativeDecodeControl<'_>, mut read: Option<&mut Option<ErasedSnapshotRead>>) -> Result<ArtifactStoreOneItemAdvance, ValueError>
    where P: Send + Sync + 'static
    {
        if publication.phase == ArtifactStoreOneItemPublicationPhase::Complete {
            return Ok(ArtifactStoreOneItemAdvance::Complete);
        }
        if publication.phase == ArtifactStoreOneItemPublicationPhase::Closing {
            return Ok(blocked_here());
        }
        if publication.phase == ArtifactStoreOneItemPublicationPhase::AwaitingAck {
            return Ok(ArtifactStoreOneItemAdvance::AwaitingAck(publication.receipt.expect("transient publication awaiting ACK retains its receipt")));
        }
        if publication.cancel_requested {
            publication.begin_close();
            return Ok(blocked_here());
        }
        if self.close_started || self.generation != publication.expected_generation {
            *publication.fault = Some(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"transient publication became stale before commit"));
            publication.phase = ArtifactStoreOneItemPublicationPhase::Fault;
            publication.begin_close();
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"transient publication became stale before commit"));
        }
        if !grant.permits_one() {
            return Ok(blocked_here());
        }
        match publication.phase {
            ArtifactStoreOneItemPublicationPhase::Preparing => match publication.advance_preparation(grant, receiving) {
                Err(refused)=>Ok(refused),
                Ok(ArtifactStoreOneItemPreparationStep::Progress(checkpoint, ownership)) => Ok(ArtifactStoreOneItemAdvance::PreparationProgress(checkpoint, ownership)),
                Ok(ArtifactStoreOneItemPreparationStep::Prepared(checkpoint, ownership)) => {
                    publication.phase = ArtifactStoreOneItemPublicationPhase::PreparingCursor;
                    Ok(ArtifactStoreOneItemAdvance::PreparationProgress(checkpoint, ownership))
                }
                Ok(ArtifactStoreOneItemPreparationStep::Blocked) => Ok(blocked_here()),
            },
            ArtifactStoreOneItemPublicationPhase::PreparingCursor => {
                if publication.preparation.as_ref().and_then(|owner| owner.prepared()).is_none() {
                    return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"transient prepared root is absent"));
                }
                publication.phase = ArtifactStoreOneItemPublicationPhase::PreflightingCommit;
                Ok(ArtifactStoreOneItemAdvance::Progress(publication.progress()))
            }
            ArtifactStoreOneItemPublicationPhase::PreflightingCommit => {
                if self.generation == u64::MAX || publication.footprint.work_items == 0 {
                    return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"transient publication fixed commit authority is exhausted"));
                }
                publication.phase = ArtifactStoreOneItemPublicationPhase::Publishing;
                Ok(ArtifactStoreOneItemAdvance::Progress(publication.progress()))
            }
            ArtifactStoreOneItemPublicationPhase::Publishing => {
                let mut demand=publication.commit_demand();
                if read.is_some() { demand.copy_bytes = demand.copy_bytes.checked_add(ArtifactEphemeralOneItemPrepared::<P>::read_reservation_demand().copy_bytes + size_of::<ErasedSnapshotRead>()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "transient publication read demand overflow"))?; }
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(blocked_here());}
                receiving.admit_turn_capacity(grant.maximum_capacity_bytes)?;
                receiving.charge(demand.capacity_bytes)?;
                let reserved = if read.is_some() {
                    let prepared = publication.preparation.as_ref().and_then(|owner| owner.prepared()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "transient prepared root is absent"))?;
                    let registry = self.reads.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "transient read registry is absent"))?;
                    Some(prepared.reserve_read_original(registry, grant.retained_grant())?.ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "transient read reservation lost its funded grant"))?.0)
                } else { None };
                let prepared = publication.preparation.as_mut().and_then(|owner| owner.take_prepared()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"transient publication lost its prepared root"))?;
                if reserved.as_ref().is_some_and(|read| !std::ptr::eq(read.get(), prepared.next_root.as_ref())) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "transient prepared root changed during read reservation")); }
                let generation_before = self.generation;
                let previous = self.current.replace(prepared.next_root).expect("live transient publication root remains");
                *publication.displaced_root_retirement = Some(if let Some(factory) = publication.owned_retirement_factory.as_ref() {
                    Box::new(crate::DisplacedOwnedRootRetirement::new(previous, factory.clone()))
                } else {
                    ArtifactStoreDisplacedSnapshotRetirement::boxed(previous, Arc::clone(publication.root_retirement_factory.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"transient publication lost its local-root retirement factory"))?))
                });
                self.generation += 1;
                let receipt = LaneItemReceipt { generation_before, generation_after: self.generation };
                publication.expected_generation = self.generation;
                *publication.receipt = Some(receipt);
                publication.published = true;
                if let Some(slot) = read.as_mut() { **slot = reserved.map(SnapshotRead::into_erased); }
                publication.phase = ArtifactStoreOneItemPublicationPhase::AwaitingAck;
                Ok(ArtifactStoreOneItemAdvance::Published(receipt,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()}))
            }
            ArtifactStoreOneItemPublicationPhase::Fault => Ok(ArtifactStoreOneItemAdvance::PreparationRefused),
            ArtifactStoreOneItemPublicationPhase::AwaitingAck | ArtifactStoreOneItemPublicationPhase::Closing | ArtifactStoreOneItemPublicationPhase::Complete => unreachable!("handled transient publication control phase"),
        }
    }

    pub fn cancel_publish_one(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>) -> bool {
        if matches!(publication.phase, ArtifactStoreOneItemPublicationPhase::Complete | ArtifactStoreOneItemPublicationPhase::Closing) {
            return false;
        }
        publication.cancel_requested = true;
        publication.begin_close();
        true
    }

    /// 🎯️ Applies one retained local-only item against an exact live generation.
    pub fn apply_one(&mut self, expected_generation: u64, mutation: Mutation) -> Result<LaneItemReceipt, (String, Mutation)> where P:Clone,Mutation:protocol::ColdMutation<P> {
        if self.close_started || self.generation != expected_generation {
            return Err(("transient publication generation is stale".into(), mutation));
        }
        let before = self.generation;
        let candidate = match apply_operation::<P, Mutation>(self.current.as_ref().expect("live transient root remains").as_ref(), &mutation, 0).0 {
            Ok(candidate) => candidate,
            Err(error) => return Err((error.to_string(), mutation)),
        };
        self.current = Some(Arc::new(candidate));
        self.generation = self.generation.wrapping_add(1);
        Ok(LaneItemReceipt { generation_before: before, generation_after: self.generation })
    }

    /// 🔄️ Discards everything — what a host does when a view closes.
    pub async fn reset(&mut self, current: P) {
        assert!(!self.close_started, "closed transient store cannot be reset");
        self.current = Some(Arc::new(current));
        self.generation = self.generation.wrapping_add(1);
    }

    /// 🔢️ Bumps on every change, so a renderer can skip untouched frames.
    pub async fn generation(&self) -> u64 {
        self.generation
    }

    /// 🪪️ Reads the event-maintained transient generation without suspension.
    pub fn generation_now(&self) -> u64 {
        self.generation
    }

    /// 📏️ Borrows the next returned read's actual construction or physical retirement demand.
    pub fn maintenance_returned_reads_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>
    where P: Send + Sync + 'static {
        if let Some(owner) = self.active_returned_read.as_ref() { return artifact_retirement_box_demands(owner, body); }
        if self.reads.is_none() { return Ok(Default::default()); }
        if self.reads.as_ref().expect("live transient read registry remains").has_returned() { return self.reads.as_ref().expect("live transient read registry remains").returned_admission_demands::<P>(|_| semio_framework_value::RetirementDemand { depth: 1, ..ReturnedSnapshotReadRetirement::<P>::admission_demand() }).map_err(SnapshotReadLeaseRefusal::into_value_error); }
        Ok(Default::default())
    }

    /// 🏁️ Moves every original root and tracked read into close custody without a replacement allocation.
    pub fn begin_close_retirement(&mut self, factory: Arc<dyn ArtifactOwnedValueRetirementFactory<P>>) -> TransientStoreRetirement<P>
    where P: Send + Sync + 'static {
        self.close_started = true;
        TransientStoreRetirement { root: std::mem::ManuallyDrop::new(self.current.take()), reads: std::mem::ManuallyDrop::new(self.reads.take().map(SnapshotReadRegistryAliasRetirement::new)), active_returned: std::mem::ManuallyDrop::new(self.active_returned_read.take()), active_root: std::mem::ManuallyDrop::new(None), factory: Some(factory), factory_close: None }
    }

    /// 🫙️ The live shell owns no root, tracked registry or returned read after consuming close.
    pub fn close_terminal_is_empty(&self) -> bool { self.current.is_none() && self.reads.is_none() && self.active_returned_read.is_none() }

    /// ♻️ Detaches this store's exact root/read registry and installs a fresh terminal root.
    pub fn begin_retirement(&mut self, terminal: P, factory: Arc<dyn ArtifactOwnedValueRetirementFactory<P>>) -> TransientStoreRetirement<P>
    where
        P: Send + Sync + 'static,
    {
        let next_generation = self.generation.wrapping_add(1);
        let displaced = std::mem::replace(self, Self::new(terminal));
        self.generation = next_generation;
        TransientStoreRetirement::new(displaced, factory)
    }

    /// 🧾️ Closed stores retain no substitute root, read registry or returned cursor.
    pub fn detached_terminal_is_empty(&self) -> bool { self.close_started && self.current.is_none() && self.reads.is_none() && self.active_returned_read.is_none() }

}

/// ♻️ Detached transient root plus every returned/live tracked read.
pub struct TransientStoreRetirement<P> {
    pub(super) root: std::mem::ManuallyDrop<Option<Arc<P>>>,
    pub(super) reads: std::mem::ManuallyDrop<Option<SnapshotReadRegistryAliasRetirement>>,
    pub(super) active_returned: std::mem::ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    active_root: std::mem::ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    pub(super) factory: Option<Arc<dyn ArtifactOwnedValueRetirementFactory<P>>>,
    pub(super) factory_close: Option<semio_framework_value::FactoryAuthority>,
}

impl<P> TransientStoreRetirement<P> {
    pub(super) fn new<Mutation>(store: TransientStore<P, Mutation>, factory: Arc<dyn ArtifactOwnedValueRetirementFactory<P>>) -> Self {
        let store = std::mem::ManuallyDrop::new(store);
        Self { root: std::mem::ManuallyDrop::new(unsafe { std::ptr::read(&store.current) }), reads: std::mem::ManuallyDrop::new(unsafe { std::ptr::read(&store.reads) }.map(SnapshotReadRegistryAliasRetirement::new)), active_returned: std::mem::ManuallyDrop::new(unsafe { std::ptr::read(&store.active_returned_read) }), active_root: std::mem::ManuallyDrop::new(None), factory: Some(factory), factory_close: None }
    }
    pub fn terminal_is_empty(&self) -> bool { self.root.is_none() && self.reads.is_none() && self.active_returned.is_none() && self.active_root.is_none() && self.factory.is_none() && self.factory_close.is_none() }
    /// 🔒️ The retirement can only continue once the live tracked read that holds the registry is returned.
    pub fn awaits_live_read(&self) -> bool { self.root.is_none() && self.active_returned.is_none() && self.active_root.is_none() && self.reads.as_ref().is_some_and(|reads| !reads.has_returned() && !reads.registry_terminal_is_empty()) }
}

impl<P: Send + Sync + 'static> TransientStoreRetirement<P> {
    pub fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        use semio_framework_value::RetirementDemand;
        let nested = |mut demand: RetirementDemand| -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "transient retirement depth overflow"))?; Ok(demand) };
        if let Some(active) = self.active_returned.as_ref() { return nested(artifact_retirement_box_demands(active, body)?); }
        if let Some(reads) = self.reads.as_ref().filter(|reads| reads.has_returned()) { return nested(reads.returned_admission_demands::<P>(|_| RetirementDemand { depth: 1, ..ReturnedSnapshotReadRetirement::<P>::admission_demand() }).map_err(SnapshotReadLeaseRefusal::into_value_error)?); }
        if let Some(active) = self.active_root.as_ref() { return nested(artifact_retirement_box_demands(active, body)?); }
        if self.root.is_some() { return Ok(RetirementDemand { depth: 2, ..ReturnedSnapshotReadRetirement::<P>::admission_demand() }); }
        if self.reads.is_some() { return snapshot_registry_alias_demands(&self.reads); }
        if self.factory.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>(), depth: 1, ..Default::default() }); }
        self.factory_close.as_ref().map_or(Ok(Default::default()), |factory| nested(factory.demands(body)?))
    }
    pub fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = self.close_inner(effect); semio_framework_value::RetirementPollExit::settle(effect, result) }
    fn close_inner(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep, RetainedCloneProgress};
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "transient retirement exceeds admitted depth").into()); }
        if demand.copy_bytes > grant.maximum_copy_bytes || demand.capacity_bytes > grant.maximum_capacity_bytes || demand.release_bytes > grant.maximum_release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        if let Some(reads) = self.reads.as_ref() { if self.active_returned.is_some() || reads.has_returned() { let factory = self.factory.as_ref().ok_or_else(|| ValueError::invariant("retained transient factory is absent"))?; return semio_framework_value::RetirementPollExit::resume(advance_returned_snapshot_read(reads, &mut self.active_returned, factory, &mut effect.nested(child))).map(|step| RetainedCloneStep::Progress(step.progress())); } }
        if self.active_root.is_some() { return semio_framework_value::RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.active_root, grant.maximum_copy_bytes, &mut effect.nested(child))).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if self.root.is_some() {
            let mut factory = self.factory.clone();
            let poll = ReturnedSnapshotReadRetirement::admit_original(&mut self.root, &mut factory, &mut self.active_root, &mut effect.nested(child));
            return semio_framework_value::RetirementPollExit::resume(poll).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(reads) = self.reads.as_ref() { if !reads.registry_terminal_is_empty() { return Ok(RetainedCloneStep::Progress(Default::default())); } return semio_framework_value::RetirementPollExit::resume(snapshot_registry_alias_close_step(&mut self.reads, effect)).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if let Some(factory) = self.factory.take() { let factory: Arc<dyn semio_framework_value::FactoryRetirement> = factory; self.factory_close = Some(semio_framework_value::FactoryAuthority::new(factory)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
        let factory = self.factory_close.as_mut().ok_or_else(||semio_framework_value::ValueError::invariant("retained transient factory ticket is absent"))?; let step = semio_framework_value::RetirementPollExit::resume(factory.step(child.maximum_copy_bytes,&mut effect.nested(child)))?; let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, factory.terminal_is_empty(), "transient factory")?; if factory.terminal_is_empty() { self.factory_close = None; } Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(step.progress()) } else { RetainedCloneStep::Progress(step.progress()) })
    }
}

impl<P> Drop for TransientStoreRetirement<P> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "transient store retirement reached Drop before terminal-empty ownership"); if self.terminal_is_empty() { unsafe { std::mem::ManuallyDrop::drop(&mut self.root); std::mem::ManuallyDrop::drop(&mut self.reads); std::mem::ManuallyDrop::drop(&mut self.active_returned); std::mem::ManuallyDrop::drop(&mut self.active_root); } } }
}

//#region 🔖️InteractionStore
/// 🕹️ Ephemeral LOCAL-ONLY lane for the framework interaction mechanism's hover half — the
/// `PresenceStore`/`TransientStore` sibling for `InteractionState.hover`.
///
/// 🎯️ Only hover lives here. Selection + `active_mode`/`active_granularity` are
/// **persisted-local** (`InteractionState`'s other three fields) and already flow through the
/// ordinary `ConfigStore` (`ArtifactStore<Config, ConfigMutation>`) via `ArtifactCommand::
/// ApplyInLane { lane: HistoryLane::Interaction, .. }` — no new store type needed for that half,
/// it is the ENTIRE point of the `HistoryLane` mechanism above. Hover must never take that path
/// (never persisted, never in `Edit`/`Change` history), so it gets this dedicated ephemeral
/// sibling instead, shaped exactly like `TransientStore` (single local value, no peer roster —
/// peers' hover arrives over the wire as `PresencePeer.interaction`, not through this store).
///
/// `S`/`Mutation` are supplied by the caller (mirrors `PresenceStore<A::Presence,
/// A::PresenceMutation>` in `VcsArtifactApp`): this crate has no dependency edge to the
/// `semio-framework` crate that owns `InteractionState`/`DomainHover` (that crate depends on
/// THIS one, for its `spr`/`dsl`/`pack` types — the reverse edge would cycle), so `S` stays
/// generic here and gets instantiated with the app's concrete hover-shaped type one layer up,
/// where that dependency edge actually exists.
#[derive(Clone, Debug)]
pub struct InteractionStore<S, Mutation> {
    hover: S,
    pub(super) generation: u64,
    pub(super) _mutation: PhantomData<fn() -> Mutation>,
}

// 🚫️async: E1 impl of external `Default` — signature fixed outside this repo.
impl<S: Clone + Default, Mutation: super::Mutation<S> + protocol::ColdMutation<S>> Default for InteractionStore<S, Mutation> {
    fn default() -> Self {
        Self::new(S::default())
    }
}

impl<S: Clone, Mutation: super::Mutation<S> + protocol::ColdMutation<S>> InteractionStore<S, Mutation> {
    /// 🏗️ Starts with this actor's own initial hover state (typically empty).
    /// 🚫️async: E1 pure constructor, consumed by `Default::default()` — see R9.
    pub fn new(hover: S) -> Self {
        Self { hover, generation: 0, _mutation: PhantomData }
    }

    /// 👁️ This actor's own hover — what the presence heartbeat mirrors onto `PresenceDomain.hovered`.
    pub async fn hover(&self) -> &S {
        &self.hover
    }

    /// ✍️ Applies hover updates atomically. The caller's `Mutation` impl is expected to route
    /// through the framework's `next_hover` pure fn before landing here.
    pub async fn apply(&mut self, mutations: &[Mutation]) -> protocol::MutationApplyResult<()> where Mutation:protocol::ColdMutation<S> {
        let mut candidate = self.hover.clone();
        for mutation in mutations {
            candidate = apply_operation::<S, Mutation>(&candidate, mutation, 0).0?;
        }
        if !mutations.is_empty() {
            self.hover = candidate;
            self.generation = self.generation.wrapping_add(1);
        }
        Ok(())
    }

    /// 🔄️ Discards hover — a host clears this when a view/window closes (nothing left to hover).
    pub async fn reset(&mut self, hover: S) {
        self.hover = hover;
        self.generation = self.generation.wrapping_add(1);
    }

    /// 🔢️ Bumps on every local hover change; drives the same broadcast-coalescing signal as
    /// `PresenceStore::generation`.
    pub async fn generation(&self) -> u64 {
        self.generation
    }
}
//#endregion 🔖️InteractionStore
/// 🩺️ Answers `Blocked` and names, once per process, the call site that did; compiled out of tests.
#[track_caller]
fn blocked_here() -> ArtifactStoreOneItemAdvance {
    ArtifactStoreOneItemAdvance::Blocked
}
