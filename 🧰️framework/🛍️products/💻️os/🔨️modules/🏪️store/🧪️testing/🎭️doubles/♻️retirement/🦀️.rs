//! ♻️ Retirement doubles of the demo snapshot and mutation owners.
//!
//! 🧭️ Moved from the former store unit test module; the items are `pub` because the test crates of the Store use them through the public API only.

use semio_os_store_testing_prelude::*;
use semio_os_store_testing_fixtures::*;
use crate::*;
use semio_framework_value::RetirementDemand;
use semio_os_store_testing_fixtures::demo::{AddN, AssignN, DeleteN, DemoMutation, SetN};
use semio_os_store_testing_fixtures::lossy::{LossyMutation, SetN as LossySetN};
use semio_os_store_testing_fixtures::severity::{SetErrorN, SetFatalN, SetN as SeveritySetN, SetWarningN, SeverityMutation};
use semio_os_store_testing_fixtures::timestamped::{SetN as TimestampedSetN, TimestampedMutation};
use semio_os_store_testing_fixtures::validated::{AssignN as ValidatedAssignN, SetN as ValidatedSetN, ValidatedMutation};
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_os_store_snapshot_clone::RetainedCloneEdit;
use semio_os_store_snapshot_clone::RetainedCloneEditCursor;
use semio_os_store_snapshot_clone::RetainedCloneEditStep;
use semio_os_store_snapshot_clone::RetainedClonePreparationFactory;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef};
use semio_framework_pack_json_retained_schema::testing::{OWNED_SCHEMA_TEST_FIELDS, owned_schema_test_cursor, drive_owned_schema, schema_test_close_grant};
use semio_framework_value::testing::physical_test_close_grant;
use crate::store::ArtifactStore;
use semio_framework_value::retirement::arc_custody::original::{SharedOriginalRelease, SharedOriginalStorage};


#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct DemoSnapshotRetirementFactory;

impl SnapshotRetirementFactory<DemoSnapshot> for DemoSnapshotRetirementFactory {
    fn retirement_birth_bytes(&self, snapshot: &SharedOriginalStorage<DemoSnapshot>) -> usize {
        semio_framework_value::factory::SharedValueRetirementFactory::<DemoSnapshot>::default().retirement_birth_bytes(snapshot)
    }
    fn retire_demands(&self, snapshot: &SharedOriginalStorage<DemoSnapshot>) -> Result<semio_framework_value::RetirementDemand, ValueError> { semio_framework_value::SharedValueRetirementFactory::<DemoSnapshot>::default().retire_demands(snapshot) }
    fn retire_work_demand(&self, snapshot: &SharedOriginalStorage<DemoSnapshot>) -> Result<u64, ValueError> { semio_framework_value::SharedValueRetirementFactory::<DemoSnapshot>::default().retire_work_demand(snapshot) }
    fn retire<'reply>(&self, snapshot: &mut Option<SharedOriginalStorage<DemoSnapshot>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { semio_framework_value::SharedValueRetirementFactory::<DemoSnapshot>::default().retire(snapshot, effect, reply) }
    fn recover_retire<'reply>(&self, _: &mut Option<SharedOriginalStorage<DemoSnapshot>>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}

pub struct ExactDemoSnapshotRetirement {
    pub owner: std::mem::ManuallyDrop<Option<SharedOriginalStorage<DemoSnapshot>>>,
    pub value: std::mem::ManuallyDrop<Option<DemoSnapshot>>,
    pub child: std::mem::ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    pub completed: std::mem::ManuallyDrop<Option<Arc<std::sync::atomic::AtomicUsize>>>,
    pub completion_recorded: bool,
}

impl ExactDemoSnapshotRetirement {
    pub fn demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        use semio_framework_value::RetirementDemand;
        if self.owner.is_some() { return Ok(RetirementDemand { release_bytes: SharedOriginalStorage::<DemoSnapshot>::allocation_bytes(),depth: 1,..Default::default() }); }
        if let Some(value) = self.value.as_ref() { return Ok(RetirementDemand { capacity_bytes: DemoInitialSnapshotRetirementFactory.retirement_birth_bytes(value),depth: 2,..Default::default() }); }
        if let Some(child) = self.child.as_ref() { let mut demand=artifact_retirement_box_demands(child,body)?;demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"counted original child depth overflow"))?;return Ok(demand); }
        if !self.completion_recorded { return Ok(RetirementDemand { depth: 1,..Default::default() }); }
        Ok(self.completed.as_ref().map_or(Default::default(),|counter|RetirementDemand { release_bytes: if Arc::strong_count(counter)==1 { semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<std::sync::atomic::AtomicUsize>() } else { 0 },depth: 1,..Default::default() }))
    }
}

impl ErasedSnapshotRetirement for ExactDemoSnapshotRetirement {
    fn close_into<'reply>(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retirement::__control::OriginalEffectReply<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retirement::__control::OriginalEffectReplyComplete<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        match self.close_step(body, effect) {
            semio_framework_value::RetainedWorkPoll::Complete(turn) => Ok(reply.complete(turn.result)),
            semio_framework_value::RetainedWorkPoll::Pending { .. } => Err(ValueError::invariant("exact demo snapshot retirement never stays pending")),
        }
    }
    fn recover_close_into<'reply>(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retirement::__control::OriginalEffectReply<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retirement::__control::OriginalEffectReplyComplete<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        self.close_into(body, effect, reply)
    }
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.demands(body) }
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
        let empty=RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items==0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand=self.demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth<demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"counted original close requires supplied depth").into()); }
        if grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        if let Some(owner)=self.owner.as_ref() {
            if owner.aliases()!=1||!owner.physically_unique() { return Ok(RetainedCloneStep::Progress(empty)); }
            let SharedOriginalRelease::Original(mut original)=self.owner.take().unwrap().retire() else { return Err(ValueError::invariant("counted original snapshot lost its unique owner").into()); };
            *self.value=Some(original.take_value().ok_or_else(||ValueError::invariant("counted original snapshot lost its unique payload"))?);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1,released_bytes: demand.release_bytes,..empty }));
        }
        let child_grant=RetainedCloneGrant { maximum_items: 1,maximum_depth: grant.maximum_depth-1,..grant };
        if self.value.is_some() {
            return match semio_framework_value::factory_retire_owned::<DemoSnapshot>(&DemoInitialSnapshotRetirementFactory,&mut self.value,&mut effect.nested(child_grant)) {
                semio_framework_value::RetainedWorkPoll::Pending { .. }=>Ok(RetainedCloneStep::Progress(empty)),
                semio_framework_value::RetainedWorkPoll::Complete(turn)=>{let(owner,progress)=turn.result.map_err(semio_framework_value::RetirementPollExit::from)?;*self.child=Some(owner);Ok(RetainedCloneStep::Progress(progress))},
            };
        }
        if self.child.is_some() { return semio_framework_value::RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.child,child_grant.maximum_copy_bytes,&mut effect.nested(child_grant))).map(|step|RetainedCloneStep::Progress(step.progress())); }
        if !self.completion_recorded { self.completed.as_ref().unwrap().fetch_add(1,std::sync::atomic::Ordering::SeqCst);self.completion_recorded=true;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1,..empty })); }
        let counter=self.completed.as_ref().unwrap();
        if Arc::weak_count(counter)!=0 { return Ok(RetainedCloneStep::Progress(empty)); }
        if Arc::strong_count(counter)!=1 { self.completed.take();return Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1,..empty })); }
        match Arc::try_unwrap(self.completed.take().unwrap()) {
            Ok(counter)=>{drop(counter);Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1,released_bytes: demand.release_bytes,..empty }))},
            Err(original)=>{*self.completed=Some(original);Ok(RetainedCloneStep::Progress(empty))}
        }
    })(); semio_framework_value::RetirementPollExit::settle(effect, result) }
    fn terminal_is_empty(&self) -> bool { self.owner.is_none()&&self.value.is_none()&&self.child.is_none()&&self.completed.is_none()&&self.completion_recorded }
    fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?.copy_bytes)}
    fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.demands(body)?.capacity_bytes)}
    fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?.release_bytes)}
    fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?.depth)}
}

impl Drop for ExactDemoSnapshotRetirement {
    fn drop(&mut self) { assert!(std::thread::panicking()||self.terminal_is_empty(),"counted original snapshot retains every payload and counter until funded terminal"); }
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct ExactDemoSnapshotRetirementFactory(#[factory_child] pub Arc<std::sync::atomic::AtomicUsize>);

impl SnapshotRetirementFactory<DemoSnapshot> for ExactDemoSnapshotRetirementFactory {
    fn retirement_birth_bytes(&self, _: &SharedOriginalStorage<DemoSnapshot>) -> usize { std::mem::size_of::<ExactDemoSnapshotRetirement>() }
    fn retire_demands(&self, _: &SharedOriginalStorage<DemoSnapshot>) -> Result<semio_framework_value::RetirementDemand, ValueError> { Ok(semio_framework_value::RetirementDemand { capacity_bytes: std::mem::size_of::<ExactDemoSnapshotRetirement>(), depth: 1, ..Default::default() }) }
    fn retire_work_demand(&self, _: &SharedOriginalStorage<DemoSnapshot>) -> Result<u64, ValueError> { Ok(1) }
    fn retire<'reply>(&self, snapshot: &mut Option<SharedOriginalStorage<DemoSnapshot>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
        semio_framework_value::factory_retire_framed(snapshot, effect, reply, |original| ExactDemoSnapshotRetirement { owner: std::mem::ManuallyDrop::new(Some(original)),value: std::mem::ManuallyDrop::new(None),child: std::mem::ManuallyDrop::new(None),completed: std::mem::ManuallyDrop::new(Some(Arc::clone(&self.0))),completion_recorded: false })
    }
    fn recover_retire<'reply>(&self, _: &mut Option<SharedOriginalStorage<DemoSnapshot>>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct DemoInitialSnapshotRetirementFactory;

impl ArtifactOwnedValueRetirementFactory<DemoSnapshot> for DemoInitialSnapshotRetirementFactory {fn retire_owned_work_demand(&self,_:&DemoSnapshot)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
    fn retirement_birth_bytes(&self, value: &DemoSnapshot) -> usize {
        semio_framework_value::factory::OwnedValueRetirementFactory::<DemoSnapshot>::default().retirement_birth_bytes(value)
    }
    fn retire_owned_demands(&self, value: &DemoSnapshot) -> Result<semio_framework_value::RetirementDemand, ValueError> { semio_framework_value::factory::OwnedValueRetirementFactory::<DemoSnapshot>::default().retire_owned_demands(value) }
    fn retire_owned<'reply>(&self, value: &mut Option<DemoSnapshot>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { semio_framework_value::factory::OwnedValueRetirementFactory::<DemoSnapshot>::default().retire_owned(value, effect, reply) }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<DemoSnapshot>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct DemoMutationRetirementFactory;

impl<Mutation: semio_framework_value::retirement::RetireOwned> ArtifactOwnedValueRetirementFactory<Mutation> for DemoMutationRetirementFactory {fn retire_owned_work_demand(&self,_:&Mutation)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
    fn retirement_birth_bytes(&self, value: &Mutation) -> usize {
        semio_framework_value::factory::OwnedValueRetirementFactory::<Mutation>::default().retirement_birth_bytes(value)
    }
    fn retire_owned_demands(&self, value: &Mutation) -> Result<semio_framework_value::RetirementDemand, ValueError> { semio_framework_value::factory::OwnedValueRetirementFactory::<Mutation>::default().retire_owned_demands(value) }
    fn retire_owned<'reply>(&self, value: &mut Option<Mutation>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { semio_framework_value::factory::OwnedValueRetirementFactory::<Mutation>::default().retire_owned(value, effect, reply) }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<Mutation>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}

/// 🧹️ Retires a detached demo envelope a test compared against, through the store's own envelope retirement.
pub fn retire_demo_envelope<Mutation: semio_framework_value::retirement::RetireOwned + Send + Sync + 'static>(envelope: ArtifactEnvelope<DemoSnapshot, Mutation>) {
    let grant=physical_test_close_grant();
    let(owner,progress)=retire_document_envelope(envelope,Arc::new(DemoInitialSnapshotRetirementFactory),Arc::new(DemoMutationRetirementFactory),grant).unwrap_or_else(|(error,_,_,_)|panic!("declared envelope birth refused: {error}"));
    assert!(progress.fits(grant));drive_retirement_terminal(owner);
}

/// 🎟️ The demo fixture admits an original alias frame under the physical close grant, after proving the store quote fits it.
pub fn admit_demo_alias_retirement(store:&ArtifactStore<DemoSnapshot,DemoMutation>,alias:Arc<DemoSnapshot>)->Box<dyn ErasedSnapshotRetirement>{
    let mut original=Some(alias);let grant=physical_test_close_grant();let quote=store.snapshot_read_retirement_demand();assert!(quote.copy_bytes<=grant.maximum_copy_bytes&&quote.capacity_bytes<=grant.maximum_capacity_bytes,"alias retirement quote {quote:?} exceeds the physical close grant {grant:?}");
    let (owner,progress)=pump_turn(grant,|effect|store.retire_snapshot_alias(&mut original,effect)).expect("demo alias quote admitted").expect("exact original demo alias issuer").expect("original alias is present");assert!(progress.fits(grant));assert!(original.is_none());owner
}

pub fn drive_retirement_terminal(retirement: Box<dyn ErasedSnapshotRetirement>) {
    let grant = physical_test_close_grant();
    let mut original = Some(retirement);
    for _ in 0..10_000 {
        let Some(owner) = original.as_ref() else { return; };
        let demand = artifact_retirement_box_demands(owner, grant.maximum_copy_bytes).expect("current original boxed owner frontier");
        let turn = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes.max(grant.maximum_copy_bytes), maximum_capacity_bytes: demand.capacity_bytes.max(grant.maximum_capacity_bytes), maximum_release_bytes: demand.release_bytes.max(grant.maximum_release_bytes), maximum_depth: demand.depth.max(grant.maximum_depth), ..grant };
        let Some(semio_framework_value::RetainedWorkPoll::Complete(closed)) = pump_turn(turn, |effect| artifact_retirement_box_close_step(&mut original,effect.grant().maximum_copy_bytes,effect)) else { continue; };
        let step = closed.result.expect("original owner and Box close in distinct granted turns");
        assert!(step.progress().fits(turn));
    }
    panic!("retained original owner must reach terminal empty across interruptions");
}



pub struct DemoPublishedRootWitness {
    pub held: std::sync::atomic::AtomicBool,
    pub value: std::cell::UnsafeCell<Option<std::sync::Weak<DemoSnapshot>>>,
}

/// 🔐️ The fixed inline guard is the sole accessor to this fixture's snapshot Weak.
unsafe impl Sync for DemoPublishedRootWitness {}

impl DemoPublishedRootWitness {
    pub fn new() -> Self { Self { held: std::sync::atomic::AtomicBool::new(false), value: std::cell::UnsafeCell::new(None) } }
    pub fn lock(&self) -> Result<DemoPublishedRootGuard<'_>, std::convert::Infallible> {
        while self.held.compare_exchange(false, true, std::sync::atomic::Ordering::Acquire, std::sync::atomic::Ordering::Relaxed).is_err() { std::hint::spin_loop(); }
        Ok(DemoPublishedRootGuard(self))
    }
    pub fn publish(&self, root: &Arc<DemoSnapshot>) {
        let weak = Arc::downgrade(root);
        assert_eq!(std::sync::Weak::weak_count(&weak), 1, "fresh Demo publication has exactly its typed observer Weak");
        *self.lock().expect("root witness lock") = Some(weak);
    }
}

pub struct DemoPublishedRootGuard<'a>(pub &'a DemoPublishedRootWitness);

impl std::ops::Deref for DemoPublishedRootGuard<'_> {
    type Target = Option<std::sync::Weak<DemoSnapshot>>;
    fn deref(&self) -> &Self::Target { unsafe { &*self.0.value.get() } }
}

impl std::ops::DerefMut for DemoPublishedRootGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target { unsafe { &mut *self.0.value.get() } }
}

impl Drop for DemoPublishedRootGuard<'_> {
    fn drop(&mut self) { self.0.held.store(false, std::sync::atomic::Ordering::Release); }
}

pub struct DemoPublishedRootClose {
    pub weak: Option<std::sync::Weak<DemoSnapshot>>,
    pub root: Option<Arc<DemoSnapshot>>,
}

pub fn demo_snapshot_frame_bytes() -> usize {
    std::alloc::Layout::new::<[usize; 2]>().extend(std::alloc::Layout::new::<DemoSnapshot>()).unwrap().0.pad_to_align().size()
}

impl semio_framework_value::FactoryPayloadRetirement for DemoPublishedRootWitness {
    type CloseState = DemoPublishedRootClose;
    fn close_state_birth_bytes(&self) -> usize { 0 }
    fn close_state_constructor_depth(&self)->usize { 0 }
    fn close_state_constructor_copy_bytes(&self)->usize { 0 }
    fn close_state_preparation_demands(&self,_:&Self::CloseState,_:usize)->Result<semio_framework_value::RetirementDemand,ValueError> { Ok(Default::default()) }
    fn prepare_close_state_step(&self,_:&mut Self::CloseState,_:usize,_:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkPoll { semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 }) }
    fn close_state_preparation_is_complete(_:&Self::CloseState)->bool { true }
    fn prepare_close_state(&self)->Self::CloseState { DemoPublishedRootClose { weak:None,root:None } }
    fn transfer_payload(value:Self,state:&mut Self::CloseState) { state.weak=value.value.into_inner(); }
    fn close_state_demands(state:&Self::CloseState,_:usize)->Result<semio_framework_value::RetirementDemand,ValueError> {
        let release_bytes=if let Some(root)=state.root.as_ref() { if Arc::strong_count(root)==1 { demo_snapshot_frame_bytes() } else { 0 } } else if state.weak.as_ref().is_some_and(|weak|weak.strong_count()==0) { demo_snapshot_frame_bytes() } else { 0 };
        Ok(semio_framework_value::RetirementDemand { release_bytes,depth:usize::from(state.weak.is_some()||state.root.is_some()),..Default::default() })
    }
    fn close_state_step(state:&mut Self::CloseState,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll {
        let result=Self::close_state_result(state,effect.grant()).map_err(semio_framework_value::RetirementPollExit::from);
        semio_framework_value::RetirementPollExit::settle(effect,result)
    }
    unsafe fn close_state_terminal_native_release_safe()->bool { true }
    fn close_state_work_demand(state:&Self::CloseState,_:usize)->Result<u64,ValueError> { Ok(u64::from(!Self::close_state_terminal_is_empty(state))) }
    fn close_state_terminal_is_empty(state:&Self::CloseState)->bool { state.weak.is_none()&&state.root.is_none() }
}

impl DemoPublishedRootWitness {
    fn close_state_result(state:&mut DemoPublishedRootClose,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError> {
        use semio_framework_value::FactoryPayloadRetirement as _;
        let empty=RetainedCloneProgress::default();
        if Self::close_state_terminal_is_empty(state) { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items==0 { return Ok(RetainedCloneStep::Progress(empty)); }
        if grant.maximum_depth==0 { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"original witness requires supplied depth")); }
        let demand=Self::close_state_demands(state,grant.maximum_copy_bytes)?;
        if grant.maximum_release_bytes<demand.release_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        if let Some(weak)=state.weak.as_ref() {
            if let Some(root)=weak.upgrade() { state.root=Some(root);drop(state.weak.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items:1,..empty })); }
            drop(state.weak.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items:1,released_bytes:demo_snapshot_frame_bytes(),..empty }));
        }
        if let Some(root)=state.root.as_ref() {
            if Arc::weak_count(root)!=0 { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"original root remains witnessed by another Weak")); }
            let original=state.root.take().expect("funded original root remains present");
            let released_bytes=if let Some(DemoSnapshot { n })=Arc::into_inner(original) { drop(n);demo_snapshot_frame_bytes() } else { 0 };
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items:1,released_bytes,..empty }));
        }
        Ok(RetainedCloneStep::Complete(empty))
    }
}

pub fn close(owner: &mut dyn ErasedSnapshotRetirement) -> usize {
    let mut turns = 0;
    while !owner.terminal_is_empty() {
        let (demands, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| RetirementDemand {
            copy_bytes: owner.next_copy_byte_demand().unwrap(),
            capacity_bytes: owner.next_capacity_byte_demand(owner.next_copy_byte_demand().unwrap()).unwrap(),
            release_bytes: owner.next_release_byte_demand().unwrap(), depth: owner.next_depth_demand().unwrap(),
        });
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demands.copy_bytes, maximum_capacity_bytes: demands.capacity_bytes, maximum_release_bytes: demands.release_bytes, maximum_depth: demands.depth };
        for axis in 0..5 {
            let mut below = grant;
            match axis {
                0 => below.maximum_items = 0,
                1 if demands.copy_bytes > 0 => below.maximum_copy_bytes -= 1,
                2 if demands.capacity_bytes > 0 => below.maximum_capacity_bytes -= 1,
                3 if demands.release_bytes > 0 => below.maximum_release_bytes -= 1,
                4 if demands.depth > 0 => below.maximum_depth -= 1,
                _ => continue,
            }
            let step = close_driven(&mut *owner, below);
            assert_eq!(step.progress(), RetainedCloneProgress::default());
        }
        let step = close_driven(&mut *owner, grant);
        assert!(step.progress().fits(grant));
        turns += 1;
        assert!(turns < 100000, "replay retirement stalled under its own quote {demands:?}; step {step:?}");
    }
    turns
}

/// 🪙️ Runs one closure inside one owner-less host-pump effect turn; `None` means the work quote was not admitted.
pub fn pump_turn<R>(grant: RetainedCloneGrant, run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> Option<R> {
    semio_framework_job::OriginalRetirementPump::new().turn(1 << 16, u64::MAX, || Some(0), grant).expect("pump issues a retirement turn").with_effect(run).expect("pump settles its retirement turn").map(|(output, _)| output)
}

/// 🧵️ Drives one close turn of a test owner under a real original invocation that re-enters pending custody as recovery; the driver proves the turn's heap equals its receipt, and a close that makes no progress for 256 consecutive turns fails fast with its grant and quote.
pub fn close_driven(owner: &mut (impl ErasedSnapshotRetirement + ?Sized), grant: RetainedCloneGrant) -> RetainedCloneStep {
    semio_framework_value_clone_source_testing::drive::warm();
    let step = semio_framework_value_clone_source_testing::drive::drive(grant, 1 << 16, |effect| owner.close_step(grant.maximum_copy_bytes, effect)).result.expect("driven close turn settles");
    CLOSE_STALLS.with(|stalls| {
        if matches!(step, RetainedCloneStep::Progress(progress) if progress == Default::default()) {
            stalls.set(stalls.get() + 1);
            assert!(stalls.get() < CLOSE_STALL_LIMIT, "driven close made no progress for {CLOSE_STALL_LIMIT} turns under {grant:?} against quote {:?}", owner.next_demand(grant.maximum_copy_bytes));
        } else { stalls.set(0); }
    });
    step
}
const CLOSE_STALL_LIMIT: usize = 256;
std::thread_local! { static CLOSE_STALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// 🧪️ Drives one effect-shaped close turn of a test owner through the host retirement pump, outside any Job turn.
pub fn close_granted(owner: &mut (impl ErasedSnapshotRetirement + ?Sized), grant: RetainedCloneGrant) -> RetainedCloneStep {
    match pump_turn(grant, |effect| owner.close_step(grant.maximum_copy_bytes, effect)) { Some(semio_framework_value::RetainedWorkPoll::Complete(turn)) => turn.result.expect("granted close turn settles"), _ => RetainedCloneStep::Progress(Default::default()) }
}
