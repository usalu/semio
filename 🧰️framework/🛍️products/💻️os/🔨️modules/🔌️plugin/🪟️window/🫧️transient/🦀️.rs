//! 🫧️ Exact-window transient state with independent generation authority.

use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_ownership::bounded_ownership::{PluginLifecyclePrimary,PluginLifecycleStep};
use semio_plugin_window_config_registry::{WindowRegistry, fits};
use semio_framework_value::{FactoryAuthority, FactoryRetirement, RetirementDemand, ValueError, ValueRefusalKind, RetainedCloneGrant, RetainedCloneProgress};
#[cfg(test)] use semio_framework_value::{RetainedCloneStep};
use semio_plugin_transient_publication::transient_publication::transient_store_disposer;
use crate::{protocol, store};
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin, ViewModel};
use std::any::Any;
use semio_plugin_window_config_mutation::ErasedWindowMutationValue;
use semio_framework_value::{FactoryBoxedValue,FactoryBoxedPublication,retirement::controlled::ControlledRetirement};
use std::collections::BTreeMap;
use std::sync::Arc;
fn built<O>(cx:&mut semio_framework_job::StepContext<'_>,admission:&mut semio_framework_job::OriginalConstructionAdmission,output:&mut Option<O>,demand:semio_framework_job::OriginalConstructionDemand,construct:impl FnOnce()->Result<(O,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>)->Result<bool,semio_framework_job::OriginalTurnFailure>{semio_framework_job::admit_original_construction_settled(cx,admission,output,demand,1,|_,reported|{let result=construct();if let Ok((_,progress))=&result{if progress.retained_capacity_bytes!=0&&reported.is_none(){*reported=Some(progress.retained_capacity_bytes)}}semio_framework_value::RetainedWorkOutcome{result,work:1}})}

fn next_key<K: Ord + Clone, V>(map: &BTreeMap<K, V>, cursor: Option<&K>) -> Option<K> {
    cursor.and_then(|cursor| map.range((std::ops::Bound::Excluded(cursor), std::ops::Bound::Unbounded)).next().map(|(key, _)| key.clone())).or_else(|| map.keys().next().cloned())
}

fn nested(mut demand: RetirementDemand) -> Result<RetirementDemand, ValueError> {
    demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "window transient retirement depth overflow"))?;
    Ok(demand)
}

fn demand_refusal(demand: RetirementDemand, grant: RetainedCloneGrant) -> Result<bool, Fault> {
    if grant.maximum_depth < demand.depth {
        return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.depth"), "window transient retirement exceeds its admitted depth"));
    }
    Ok(grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes)
}

fn demand_fault(error: ValueError) -> Fault {
    error.into_fault()
}

/// 🪟️ Declares the transient schema and bounded owners of one concrete window kind.
pub trait WindowTransientOwner: Send + Sync + 'static {
    const WINDOW_KIND_ID: &'static str;
    type State: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + Send + Sync + pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    type Mutation: Clone + semio_framework_value::ToValue + semio_framework_value::FromValue + protocol::Mutation<Self::State> + protocol::ColdMutation<Self::State> + PartialEq + Send + Sync + protocol::OpText + protocol::OpBinary + semio_framework_value::retirement::RetireOwned + 'static;

    fn build_mutation_retirement_factory()->Arc<dyn store::ArtifactOwnedValueRetirementFactory<Self::Mutation>>{Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Self::Mutation>::default())}
    fn build_owners() -> WindowTransientOwnerBundle<Self::State, Self::Mutation>;
    fn owners_birth_demands() -> RetirementDemand;
    /// 🔤️ The exact text selection a committed state publishes: the outer `None` marks a state without a representable page, the inner `None` a state that selects nothing.
    fn committed_text_selection(_state:&Self::State)->Option<Option<CommittedWindowTextSelection>>{Some(None)}
}

/// 🔤️ One committed text selection with the splice it came from.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CommittedWindowTextSelection{pub start:u64,pub end:u64,pub splice:u64}

/// 📏️ Quotes the three concrete factory allocations and their shared bundle before original construction.
pub fn transfer_owners_birth_demands<P:Send+Sync+'static,M:Send+'static>()->RetirementDemand{
    owners_factory_birth_demands::<P,M,store::ArtifactEphemeralTransferPreparationFactory<P,M>>()
}

/// 🧮️ Quotes one concrete preparation factory beside its concrete value-retirement factories.
pub fn owners_factory_birth_demands<P:'static,M:'static,F:semio_framework_value::FactoryPayloadRetirement>()->RetirementDemand{
    let capacity=semio_framework_value::factory_arc_birth_bytes::<semio_framework_value::OwnedValueRetirementFactory<P>>()
        +semio_framework_value::factory_arc_birth_bytes::<semio_framework_value::OwnedValueRetirementFactory<M>>()
        +semio_framework_value::factory_arc_birth_bytes::<F>();
    RetirementDemand{copy_bytes:2*size_of::<WindowTransientOwnerBundle<P,M>>()+size_of::<F>(),capacity_bytes:capacity,depth:2,..Default::default()}
}

#[path="🌱️registration/🦀️.rs"]
mod original_registration;
pub use original_registration::OriginalWindowTransientOwnerRegistration;

pub struct WindowTransientOwnerBundle<P, M> {
    pub preparation: Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<P, M>>,
    pub state_retirement: Arc<dyn store::ArtifactOwnedValueRetirementFactory<P>>,
    pub mutation_retirement: Arc<dyn store::ArtifactOwnedValueRetirementFactory<M>>,
}

impl<P, M> WindowTransientOwnerBundle<P, M> {
    pub fn new(
        preparation: Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<P, M>>,
        state_retirement: Arc<dyn store::ArtifactOwnedValueRetirementFactory<P>>,
        mutation_retirement: Arc<dyn store::ArtifactOwnedValueRetirementFactory<M>>,
    ) -> Self {
        Self { preparation, state_retirement, mutation_retirement }
    }
}

/// 📬️ One typed mutation addressed to one exact concrete window instance.
#[derive(semio_framework_value::RetireOwned)]
pub struct WindowTransientMutation {
    #[doc(hidden)]
    pub window_id: String,
    #[doc(hidden)]
    pub window_kind_id: &'static str,
    #[doc(hidden)]
    pub mutation: Box<dyn ErasedWindowMutationValue>,
}

impl std::fmt::Debug for WindowTransientMutation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("WindowTransientMutation").field("window_id", &self.window_id).field("window_kind_id", &self.window_kind_id).finish_non_exhaustive()
    }
}

/// 🙅️ A window transient emission the registry refused, with its mutation handed back: a refusal is the caller's
/// typed fault, never a mutation silently dropped.
#[derive(Debug)]
#[doc(hidden)]
pub struct RejectedWindowTransientEmission {
    pub mutation: WindowTransientMutation,
    pub fault: Fault,
}

impl WindowTransientMutation {
    pub fn of<O: WindowTransientOwner>(window_id: impl Into<String>, mutation: O::Mutation) -> Self {
        Self::from_issued(window_id,O::WINDOW_KIND_ID,mutation,O::build_mutation_retirement_factory())
    }

    #[doc(hidden)]
    pub fn from_issued<T:Clone+Send+Sync+'static>(window_id:impl Into<String>,window_kind_id:&'static str,mutation:T,factory:Arc<dyn store::ArtifactOwnedValueRetirementFactory<T>>)->Self{Self{window_id:window_id.into(),window_kind_id,mutation:Box::new(FactoryBoxedValue{original:Box::new(mutation),factory})}}

    pub fn window_id(&self) -> &str {
        &self.window_id
    }

    pub fn window_kind_id(&self) -> &str {
        self.window_kind_id
    }
}

impl semio_plugin_window_config_mutation::refresh::WindowRefreshSnapshot for WindowTransientSnapshot{fn swap_address(&mut self,other:&mut Self){std::mem::swap(&mut self.window_id,&mut other.window_id);}}
impl WindowTransientSnapshot{pub fn try_duplicate(&self)->Result<Self,ValueError>{Ok(Self{window_id:self.window_id.clone(),window_kind_id:self.window_kind_id,generation:self.generation,document_generation:self.document_generation,snapshot:self.snapshot.try_duplicate()?,mutation_issuer:self.mutation_issuer.clone()})}}
/// 📖️ Immutable snapshot of one exact window-owned transient partition.
#[derive(semio_framework_value::RetireOwned)]
pub struct WindowTransientSnapshot {
    #[doc(hidden)]
    pub window_id: String,
    #[doc(hidden)]
    pub window_kind_id: &'static str,
    #[doc(hidden)]
    pub generation: u64,
    #[doc(hidden)]
    pub document_generation: u64,
    #[doc(hidden)]
    pub snapshot: store::os_store::snapshot_read::ErasedSnapshotRead,
    #[doc(hidden)]
    pub mutation_issuer:CapturedWindowMutationIssuer,
}

impl WindowTransientSnapshot {
    pub fn document_generation(&self) -> u64 {
        self.document_generation
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn window_id(&self) -> &str {
        &self.window_id
    }

    pub fn window_kind_id(&self) -> &str {
        self.window_kind_id
    }

    pub fn get<O: WindowTransientOwner>(&self) -> Option<&O::State> {
        (self.window_kind_id == O::WINDOW_KIND_ID).then(|| self.snapshot.get::<O::State>()).flatten()
    }
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
#[doc(hidden)]
pub struct WindowTransientAuthority {
    pub window_id: String,
    pub window_kind_id: String,
    pub generation: u64,
    pub snapshot: WindowTransientSnapshot,
    pending_snapshot:Option<WindowTransientSnapshot>,
    retired_snapshots:semio_framework_value_retirement_queue::RetirementQueue,
}

/// 📌️ A borrowed operation-owned view of the exact accepted transient publication.
pub struct WindowTransientCommittedRead<'a> {
    pub operation: semio_framework_job::OperationId,
    pub window_id: &'a str,
    pub window_kind_id: &'static str,
    pub document_generation: u64,
    pub receipt: store::os_store::one_item::LaneItemReceipt,
    pub snapshot: &'a store::os_store::snapshot_read::ErasedSnapshotRead,
}

impl<'a> WindowTransientCommittedRead<'a> {
    pub fn operation(&self)->semio_framework_job::OperationId{self.operation}
    pub fn window_id(&self)->&'a str{self.window_id}
    pub fn window_kind_id(&self)->&'static str{self.window_kind_id}
    pub fn document_generation(&self)->u64{self.document_generation}
    pub fn receipt(&self)->&store::os_store::one_item::LaneItemReceipt{&self.receipt}
    pub fn get<O: WindowTransientOwner>(&self) -> Option<&O::State> {
        (self.window_kind_id == O::WINDOW_KIND_ID).then(|| self.snapshot.get::<O::State>()).flatten()
    }
}

#[doc(hidden)]
pub trait ErasedWindowTransientPublication: Send {
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn window_kind_id(&self) -> &str;
    fn document_generation(&self) -> u64;
    fn phase(&self) -> store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase;
    fn accepted_receipt(&self)->Option<store::os_store::one_item::LaneItemReceipt>;
    fn request_committed_read(&mut self) -> bool;
    fn committed_read(&self) -> Option<WindowTransientCommittedRead<'_>>;
    fn committed_text_selection(&self)->Option<Option<CommittedWindowTextSelection>>;
    fn fault(&self) -> Option<&str>;
    fn preparation_refusal(&self) -> Option<&ValueError>;
    fn acknowledge(&mut self) -> bool;
    fn begin_close(&mut self);
    fn abandon(&mut self, cause: ValueError);
    fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll;
    fn ingress_demands(&self,body:usize)->Result<RetirementDemand,ValueError>;
    fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>;
    fn close_ingress(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll;
    fn terminal_is_empty(&self) -> bool;
}

struct TypedWindowTransientPublication<O: WindowTransientOwner> {
    address_retirement:Option<ControlledRetirement<String>>,
    window_id: String,
    pub(crate) document_generation: u64,
    publication: store::ArtifactEphemeralOneItemPublication<O::State, O::Mutation>,
    ingress:ControlledRetirement<FactoryBoxedPublication<O::Mutation>>,
    read_requested: bool,
    committed_read: Option<store::os_store::snapshot_read::ErasedSnapshotRead>,
    read_retirement: Option<ControlledRetirement<store::os_store::snapshot_read::ErasedSnapshotRead>>,
}

impl<O: WindowTransientOwner> ErasedWindowTransientPublication for TypedWindowTransientPublication<O> {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn window_kind_id(&self) -> &str {
        O::WINDOW_KIND_ID
    }

    fn document_generation(&self) -> u64 {
        self.document_generation
    }

    fn phase(&self) -> store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase {
        self.publication.phase()
    }

    fn accepted_receipt(&self)->Option<store::os_store::one_item::LaneItemReceipt>{self.publication.accepted_receipt()}
    fn request_committed_read(&mut self) -> bool {
        if self.publication.published || self.publication.cancel_requested || self.publication.phase() == store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Closing { return false; }
        self.read_requested = true;
        true
    }
    fn committed_read(&self) -> Option<WindowTransientCommittedRead<'_>> {
        Some(WindowTransientCommittedRead { operation: self.publication.operation(), window_id: &self.window_id, window_kind_id: O::WINDOW_KIND_ID, document_generation: self.document_generation, receipt: self.publication.accepted_receipt()?, snapshot: self.committed_read.as_ref()? })
    }

    fn committed_text_selection(&self)->Option<Option<CommittedWindowTextSelection>>{let read=self.committed_read()?;O::committed_text_selection(read.get::<O>()?)}

    fn fault(&self) -> Option<&str> {
        self.publication.fault()
    }
    fn preparation_refusal(&self) -> Option<&ValueError> { self.publication.preparation_refusal() }

    fn acknowledge(&mut self) -> bool {
        self.publication.acknowledge()
    }

    fn begin_close(&mut self) {
        self.publication.begin_close();
    }

    fn abandon(&mut self, cause: ValueError) {
        self.publication.abandon(cause);
    }

    fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
        use semio_framework_value::RetirementPollExit as Exit;
        let result=(||->Result<semio_framework_value::RetainedCloneStep,Exit>{
            if (self.committed_read.is_some() || self.read_retirement.is_some()) && !fits(effect.grant(),self.retirement_demands(body)?) { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
            if let Some(owner)=self.read_retirement.as_mut(){if owner.terminal_is_empty(){self.read_retirement=None;return Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<ControlledRetirement<store::os_store::snapshot_read::ErasedSnapshotRead>>>(),..Default::default()}));}return Ok(semio_framework_value::RetainedCloneStep::Progress(Exit::resume(owner.step(body,effect))?.progress()));}
            if self.committed_read.is_some(){let demand=self.retirement_demands(body)?;if !fits(effect.grant(),demand){return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()));}let read=self.committed_read.take().expect("observed committed read");self.read_retirement=Some(ControlledRetirement::retain(read));return Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
            if !self.ingress.terminal_is_empty(){return Ok(semio_framework_value::RetainedCloneStep::Progress(Exit::resume(self.ingress.step(body,effect))?.progress()));}
            if self.publication.terminal_is_empty(){return crate::window_mutation::address_close(&mut self.window_id,&mut self.address_retirement,body,effect);}
            Exit::resume(self.publication.close_step(body,effect))
        })();
        Exit::settle(effect,result)
    }

    fn ingress_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{Ok(self.ingress.next_demand(body)?)}
    fn close_ingress(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.ingress.step(body,effect)}
    fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(owner)=self.read_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<store::os_store::snapshot_read::ErasedSnapshotRead>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)};}if self.committed_read.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<store::os_store::snapshot_read::ErasedSnapshotRead>(),depth:1,..Default::default()});}if !self.ingress.terminal_is_empty(){self.ingress_demands(body)}else if !self.publication.terminal_is_empty(){self.publication.retirement_demands(body)}else{crate::window_mutation::address_demands(&self.window_id,&self.address_retirement,body)}}
    fn terminal_is_empty(&self) -> bool {
        self.committed_read.is_none()&&self.read_retirement.is_none()&&self.publication.terminal_is_empty()&&self.ingress.terminal_is_empty()&&crate::window_mutation::address_terminal(&self.window_id,&self.address_retirement)
    }
}

#[doc(hidden)]
pub type WindowTransientStore<O> = store::TransientStore<<O as WindowTransientOwner>::State, <O as WindowTransientOwner>::Mutation>;

struct WindowTransientPartition<O: WindowTransientOwner> {
    store: WindowTransientStore<O>,
    disposer: Option<Box<dyn ArtifactOwnedDisposer<WindowTransientStore<O>>>>,
}

impl<O: WindowTransientOwner> WindowTransientPartition<O> {
    fn new(factory: Arc<dyn store::ArtifactOwnedValueRetirementFactory<O::State>>) -> Self {
        Self { store: store::TransientStore::new(O::State::default()), disposer: Some(transient_store_disposer::<O::State, O::Mutation>(factory)) }
    }
}

/// 🗂️ The erased per-kind transient owner the registry holds and the protocol laws drive directly.
#[doc(hidden)]
pub trait ErasedWindowTransientStoreOwner: Send {
    fn capture(&mut self, window_id: &str, document_generation: u64) -> Result<WindowTransientAuthority, Fault>;
    fn capture_original_header(&mut self,window_id:&str,document_generation:u64,cx:&mut semio_framework_job::StepContext<'_>,admission:&mut semio_framework_job::OriginalConstructionAdmission,output:&mut Option<WindowTransientAuthority>)->Result<bool,semio_framework_job::OriginalTurnFailure>;
    fn capture_generation(&self,window_id:&str)->Option<u64>;
    fn borrow_committed(&self, _window_id: &str) -> Option<(std::any::TypeId, u64, &dyn Any)> { None }
    #[doc(hidden)]
    fn write_latest(&mut self, window_id: &str, mutation: &dyn ErasedWindowMutationValue) -> Result<store::os_store::one_item::LaneItemReceipt, Fault>;

    fn refresh_demands(&self,authority:&WindowTransientAuthority,body:usize)->Result<RetirementDemand,ValueError>;
    fn refresh(&mut self,authority:&mut WindowTransientAuthority,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_plugin_window_config_mutation::WindowAuthorityRefreshStep,Fault>;
    fn begin(&mut self, operation: semio_framework_job::OperationId, expected_generation: u64, document_generation: u64, mutation: WindowTransientMutation) -> Result<Box<dyn ErasedWindowTransientPublication>, RejectedWindowTransientEmission>;
    fn advance(&mut self, publication: &mut dyn ErasedWindowTransientPublication, grant: store::os_store::one_item::ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance, PluginLifecyclePrimary>;
    fn withdraw_overtaken(&mut self, publication: &mut dyn ErasedWindowTransientPublication) -> bool;
    fn generation_now(&mut self, window_id: &str) -> u64;
    fn maintenance_demands(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn maintenance_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault>;
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault>;
    fn terminal_is_empty(&self) -> bool;
}

#[doc(hidden)]
pub struct TypedWindowTransientStoreOwner<O: WindowTransientOwner> {
    #[doc(hidden)]
    pub partitions: WindowRegistry<String, WindowTransientPartition<O>>,
    #[doc(hidden)]
    pub owners: Option<WindowTransientOwnerBundle<O::State, O::Mutation>>,
    #[doc(hidden)]
    pub factory_close: [Option<FactoryAuthority>; 3],
    #[doc(hidden)]
    pub partition_close_cursor: usize,
    #[doc(hidden)]
    pub partition_open: usize,
    #[doc(hidden)]
    pub partition_blocked: usize,
    #[doc(hidden)]
    pub partition_address: Option<ControlledRetirement<String>>,
}

impl<O: WindowTransientOwner> TypedWindowTransientStoreOwner<O> {
    #[doc(hidden)]
    pub fn partition(&mut self, window_id: &str) -> &mut WindowTransientPartition<O> {
        if !self.partitions.contains_key(window_id) {
            let factory = self.owners.as_ref().expect("live transient issuers remain").state_retirement.clone();
            self.partitions.insert(window_id.to_owned(), WindowTransientPartition::<O>::new(factory));
            self.partition_open += 1;
        }
        self.partitions.get_mut(window_id).expect("original transient partition remains")
    }
}

/// 🧪️ Protocol-law access to the private partition disposers of one typed owner.
#[cfg(any(test, feature = "protocol-laws"))]
impl<O: WindowTransientOwner> TypedWindowTransientStoreOwner<O> {
    pub fn laws_born(owners: WindowTransientOwnerBundle<O::State, O::Mutation>) -> Self {
        Self { partitions: WindowRegistry::new(), owners: Some(owners), factory_close: [None, None, None], partition_close_cursor: 0, partition_open: 0, partition_blocked: 0, partition_address: None }
    }

    pub fn laws_open_partition(&mut self, window_id: &str) {
        self.partition(window_id);
    }

    pub fn laws_install_partition_disposer(&mut self, window_id: &str, disposer: Box<dyn ArtifactOwnedDisposer<WindowTransientStore<O>>>) {
        self.partition(window_id).disposer = Some(disposer);
    }

    pub fn laws_partitions_with_disposer(&self) -> Vec<String> {
        self.partitions.iter().filter(|(_, partition)| partition.disposer.is_some()).map(|(key, _)| key.clone()).collect()
    }
}

impl<O: WindowTransientOwner> ErasedWindowTransientStoreOwner for TypedWindowTransientStoreOwner<O> {
    fn capture_generation(&self,window_id:&str)->Option<u64>{self.partitions.get(window_id).map(|partition|partition.store.generation_now())}
    fn borrow_committed(&self, window_id: &str) -> Option<(std::any::TypeId, u64, &dyn Any)> {
        let partition = self.partitions.get(window_id)?;
        Some((std::any::TypeId::of::<O>(), partition.store.generation_now(), partition.store.current_ref()?))
    }
    fn write_latest(&mut self, window_id: &str, mutation: &dyn ErasedWindowMutationValue) -> Result<store::os_store::one_item::LaneItemReceipt, Fault> { self.write_latest_typed(window_id, mutation) }
    fn capture_original_header(&mut self,window_id:&str,document_generation:u64,cx:&mut semio_framework_job::StepContext<'_>,admission:&mut semio_framework_job::OriginalConstructionAdmission,output:&mut Option<WindowTransientAuthority>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let fresh=!self.partitions.contains_key(window_id);
        let copy=2*size_of::<WindowTransientAuthority>()+size_of::<WindowTransientSnapshot>()+size_of::<Arc<dyn store::ArtifactOwnedValueRetirementFactory<O::Mutation>>>();let capacity=CapturedWindowMutationIssuer::birth_bytes::<O::Mutation>()+usize::from(fresh)*size_of::<WindowTransientPartition<O>>();
        let factory=self.owners.as_ref().ok_or_else(||ValueError::invariant("original Window transient issuer is absent"))?.mutation_retirement.clone();
        built(cx,admission,output,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},||{let partition=self.partition(window_id);let snapshot=partition.store.current_read_original()?.into_erased();let generation=partition.store.generation_now();let mutation_issuer=CapturedWindowMutationIssuer::capture(factory);Ok((WindowTransientAuthority{window_id:String::new(),window_kind_id:String::new(),generation,snapshot:WindowTransientSnapshot{window_id:String::new(),window_kind_id:O::WINDOW_KIND_ID,generation,document_generation,snapshot,mutation_issuer},pending_snapshot:None,retired_snapshots:Default::default()},RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()}))})
    }

    fn capture(&mut self, window_id: &str, document_generation: u64) -> Result<WindowTransientAuthority, Fault> {
        let mutation_issuer=CapturedWindowMutationIssuer::capture(self.owners.as_ref().expect("registered Window transient issuer remains").mutation_retirement.clone());
        let partition = self.partition(window_id);
        let snapshot = partition.store.current_read_erased().map_err(Fault::from)?;
        Ok(WindowTransientAuthority {
            window_id: window_id.to_string(),
            window_kind_id: O::WINDOW_KIND_ID.to_string(),
            generation: partition.store.generation_now(),
            pending_snapshot:None,retired_snapshots:Default::default(),
            snapshot: WindowTransientSnapshot { window_id: window_id.to_string(), window_kind_id: O::WINDOW_KIND_ID, generation: partition.store.generation_now(), document_generation, snapshot,mutation_issuer },
        })
    }

    fn refresh_demands(&self,authority:&WindowTransientAuthority,_body:usize)->Result<RetirementDemand,ValueError>{semio_plugin_window_config_mutation::refresh::refresh_demands(&authority.pending_snapshot,&authority.retired_snapshots)}
    fn refresh(&mut self,authority:&mut WindowTransientAuthority,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_plugin_window_config_mutation::WindowAuthorityRefreshStep,Fault>{
        let grant=effect.grant();
        let demand=self.refresh_demands(authority,grant.maximum_copy_bytes).map_err(demand_fault)?;
        if demand_refusal(demand,grant)?{return Ok(semio_plugin_window_config_mutation::WindowAuthorityRefreshStep::Pending(Default::default()));}
        if authority.pending_snapshot.is_none()&&authority.retired_snapshots.has_reserved_slot(){let partition=self.partition(&authority.window_id);let snapshot=partition.store.current_read_erased().map_err(Fault::from)?;authority.pending_snapshot=Some(WindowTransientSnapshot{window_id:String::new(),window_kind_id:O::WINDOW_KIND_ID,generation:partition.store.generation_now(),document_generation:authority.snapshot.document_generation,snapshot,mutation_issuer:authority.snapshot.mutation_issuer.clone()});return Ok(semio_plugin_window_config_mutation::WindowAuthorityRefreshStep::Pending(RetainedCloneProgress{copied_items:1,..Default::default()}));}
        let step=semio_plugin_window_config_mutation::refresh::refresh_transfer(&mut authority.snapshot,&mut authority.pending_snapshot,&mut authority.retired_snapshots,effect).result.map_err(demand_fault)?;
        if matches!(step,semio_plugin_window_config_mutation::WindowAuthorityRefreshStep::Ready(_)){authority.generation=authority.snapshot.generation;}Ok(step)
    }
    fn begin(&mut self, operation: semio_framework_job::OperationId, expected_generation: u64, document_generation: u64, mutation: WindowTransientMutation) -> Result<Box<dyn ErasedWindowTransientPublication>, RejectedWindowTransientEmission> {
        let WindowTransientMutation { window_id, window_kind_id, mutation } = mutation;
        if !mutation.as_any().is::<O::Mutation>(){return Err(RejectedWindowTransientEmission{mutation:WindowTransientMutation{window_id,window_kind_id,mutation},fault:Fault::new(FaultOrigin::Framework,FaultCode::new("window-transient.mutation-type"),"window transient mutation did not match its registered window owner")});}
        let typed=mutation.into_any().downcast::<FactoryBoxedValue<O::Mutation>>().expect("registered payload carrier preserves its typed owner");
        let (typed,ingress)=typed.take_for_publication();
        let preparation = self.owners.as_ref().expect("live transient issuers remain").preparation.clone();
        let retirement = self.owners.as_ref().expect("live transient issuers remain").state_retirement.clone();
        let partition = self.partition(&window_id);
        match partition.store.begin_publish_one_leased(operation, expected_generation, typed, preparation.as_ref(), retirement) {
            Ok(publication) => Ok(Box::new(TypedWindowTransientPublication::<O> { window_id, document_generation, publication,address_retirement:None,read_requested:false,committed_read:None,read_retirement:None,ingress:ControlledRetirement::new(ingress).map_err(|(error,_)|error).expect("typed ingress owns genuine facets") })),
            Err(rejected) => {
                let (reason, mutation) = rejected.into_owners();
                let fault = Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.admission"), reason);
                Err(RejectedWindowTransientEmission { mutation: WindowTransientMutation { window_id, window_kind_id, mutation: ingress.restore(mutation) }, fault })
            }
        }
    }

    fn advance(&mut self, publication: &mut dyn ErasedWindowTransientPublication, grant: store::os_store::one_item::ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance, PluginLifecyclePrimary> {
        let publication = publication
            .as_any_mut()
            .downcast_mut::<TypedWindowTransientPublication<O>>()
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.publication-type"), "window transient publication did not match its registered window owner"))?;
        let store=&mut self.partition(&publication.window_id).store;
        if publication.read_requested { store.advance_publish_one_with_read(&mut publication.publication, grant, receiving, &mut publication.committed_read) } else { store.advance_publish_one(&mut publication.publication, grant, receiving) }.map_err(Into::into)
    }

    fn withdraw_overtaken(&mut self, publication: &mut dyn ErasedWindowTransientPublication) -> bool {
        let Some(publication) = publication.as_any_mut().downcast_mut::<TypedWindowTransientPublication<O>>() else { return false };
        self.partition(&publication.window_id).store.withdraw_overtaken(&mut publication.publication)
    }

    fn generation_now(&mut self, window_id: &str) -> u64 {
        self.partition(window_id).store.generation_now()
    }

    fn maintenance_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        for partition in self.partitions.values() {
            let demand = partition.store.maintenance_returned_reads_demands(body)?;
            if demand != RetirementDemand::default() { return Ok(demand); }
        }
        Ok(Default::default())
    }

    fn maintenance_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault> {
        let grant = effect.grant();
        let demand = self.maintenance_demands(grant.maximum_copy_bytes).map_err(|error| Fault::from(error.into_message()))?;
        if demand == RetirementDemand::default() { return Ok(PluginLifecycleStep::Complete(Default::default())); }
        if !fits(grant, demand) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        let factory = &self.owners.as_ref().expect("live transient issuer remains").state_retirement;
        for partition in self.partitions.values_mut() {
            if partition.store.maintenance_returned_reads_demands(grant.maximum_copy_bytes).map_err(|error| Fault::from(error.into_message()))? != RetirementDemand::default() {
                let step = semio_plugin_window_config_registry::settle_step(partition.store.maintenance_returned_reads_step(factory, effect)).map_err(|error| Fault::from(error.into_message()))?;
                return Ok(PluginLifecycleStep::Progress(step.progress()));
            }
        }
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if let Some(owner) = self.partition_address.as_ref() {
            return Ok(owner.next_demand(body)?);
        }
        if let Some(partition) = (self.partition_open != 0).then(|| self.partitions.get_index(self.partition_close_cursor)).flatten() {
            if let Some(owner) = partition.disposer.as_ref() {
                return if owner.terminal_is_empty(&partition.store) { Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<dyn ArtifactOwnedDisposer<WindowTransientStore<O>>>>>() + size_of::<usize>() * 2, release_bytes: size_of_val(owner.as_ref()), depth: 1, ..Default::default() }) } else { owner.retirement_demands(&partition.store, body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(size_of::<usize>()); demand }) };
            }
            return Ok(RetirementDemand { copy_bytes: size_of::<usize>(), depth: 1, ..Default::default() });
        }
        if !self.partitions.is_empty() { return self.partitions.pop_demand(); }
        if !self.partitions.terminal_is_empty() { return self.partitions.backing_demand(); }
        if self.owners.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<WindowTransientOwnerBundle<O::State, O::Mutation>>(), depth: 1, ..Default::default() }); }
        self.factory_close.iter().flatten().next().map_or(Ok(Default::default()), |factory| factory.demands(body))
    }

    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault> {
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(PluginLifecycleStep::Complete(Default::default())); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes).map_err(|error| Fault::from(error.into_message()))?;
        if !fits(grant, demand) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        if let Some(owner) = self.partition_address.as_mut() {
            let step = semio_plugin_window_config_registry::settle_step(owner.step(grant.maximum_copy_bytes, &mut effect.nested(grant))).map_err(|error| Fault::from(error.into_message()))?;
            if owner.terminal_is_empty() { self.partition_address = None; }
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        let partition_count = self.partitions.len();
        if let Some(partition) = (self.partition_open != 0).then(|| self.partitions.get_index_mut(self.partition_close_cursor)).flatten() {
            if let Some(owner) = partition.disposer.as_mut() {
                if !owner.terminal_is_empty(&partition.store) {
                    let step = owner.close_step(&mut partition.store, effect)?;
                    return Ok(rotate_close(step, &mut self.partition_close_cursor, partition_count, &mut self.partition_blocked, self.partition_open));
                }
                drop(partition.disposer.take());
                self.partition_open -= 1;
                self.partition_close_cursor = (self.partition_close_cursor + 1) % partition_count;
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }));
            }
            self.partition_close_cursor = (self.partition_close_cursor + 1) % partition_count;
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if !self.partitions.is_empty() {
            let ((address, partition), progress) = self.partitions.pop_original(grant).map_err(|error| Fault::from(error.into_message()))?.expect("funded original transient partition remains");
            assert!(partition.store.close_terminal_is_empty() && partition.disposer.is_none());
            drop(partition);
            self.partition_address = Some(ControlledRetirement::new(address).map_err(|(error, _)| Fault::from(error.into_message()))?);
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        if !self.partitions.terminal_is_empty() {
            return self.partitions.close_backing_step(effect).map(|step| PluginLifecycleStep::Progress(step.progress())).map_err(|error| Fault::from(error.into_message()));
        }
        if let Some(owners) = self.owners.take() {
            let preparation: Arc<dyn FactoryRetirement> = owners.preparation;
            let state: Arc<dyn FactoryRetirement> = owners.state_retirement;
            let mutation: Arc<dyn FactoryRetirement> = owners.mutation_retirement;
            self.factory_close = [Some(FactoryAuthority::new(preparation)), Some(FactoryAuthority::new(state)), Some(FactoryAuthority::new(mutation))];
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let slot = self.factory_close.iter_mut().find(|slot| slot.is_some()).expect("original transient issuer retirement remains");
        let factory = slot.as_mut().unwrap();
        let step = semio_plugin_window_config_registry::settle_step(factory.step(grant.maximum_copy_bytes, &mut effect.nested(grant))).map_err(|error| Fault::from(error.into_message()))?;
        if factory.terminal_is_empty() { *slot = None; }
        Ok(PluginLifecycleStep::retained(step, self.terminal_is_empty()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.partitions.terminal_is_empty() && self.partition_address.is_none() && self.owners.is_none() && self.factory_close.iter().all(Option::is_none)
    }
}

/// 🔁️ Rotates a close past a child that cannot move, and forwards its wait once every open child waits, so a held read never reads as progress forever.
fn rotate_close(step: PluginLifecycleStep, cursor: &mut usize, count: usize, blocked: &mut usize, open: usize) -> PluginLifecycleStep {
    let waits = matches!(step, PluginLifecycleStep::AwaitingInput { .. } | PluginLifecycleStep::Blocked { .. });
    if !waits && step.progress() != Some(RetainedCloneProgress::default()) {
        *blocked = 0;
        return match step { PluginLifecycleStep::Complete(progress) => PluginLifecycleStep::Progress(progress), other => other };
    }
    *cursor = (*cursor + 1) % count;
    *blocked += usize::from(waits);
    if waits && *blocked >= open {
        *blocked = 0;
        return step;
    }
    PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>(), ..Default::default() })
}

/// 🗂️ Runtime registry of heterogeneous window-owned transient schemas.
pub struct WindowTransientOwnerRegistry {
    lifetime:u64,
    #[doc(hidden)]
    pub document_generation: u64,
    #[doc(hidden)]
    pub owners: WindowRegistry<&'static str, Option<Box<dyn ErasedWindowTransientStoreOwner>>>,
    owner_close_cursor: usize,
    #[doc(hidden)]
    pub owner_open: usize,
    #[doc(hidden)]
    pub owner_blocked: usize,
}

impl WindowTransientOwnerRegistry {
    /// 🪪️ Pins original registration to this registry lifetime across moves and same-address replacements.
    pub fn original_lifetime(&self)->u64{self.lifetime}
    #[doc(hidden)]
    pub fn for_document_generation(document_generation: u64) -> Self {
        static NEXT_LIFETIME:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        Self { lifetime:NEXT_LIFETIME.fetch_add(1,std::sync::atomic::Ordering::Relaxed), document_generation, owners: WindowRegistry::new(), owner_close_cursor: 0, owner_open: 0, owner_blocked: 0 }
    }

    #[doc(hidden)]
    pub fn document_generation(&self) -> u64 {
        self.document_generation
    }

    pub fn register<O: WindowTransientOwner>(&mut self) -> Result<(), Fault> {
        if O::WINDOW_KIND_ID.is_empty() || self.owners.contains_key(O::WINDOW_KIND_ID) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.owner"), "window transient owner id is empty or already registered"));
        }
        self.owners.insert(O::WINDOW_KIND_ID, Some(Box::new(TypedWindowTransientStoreOwner::<O> { partitions: WindowRegistry::new(), owners: Some(O::build_owners()), factory_close: [None, None, None], partition_close_cursor: 0, partition_open: 0, partition_blocked: 0, partition_address: None })));
        self.owner_open += 1;
        Ok(())
    }

    /// 🪞️ Borrows an existing committed partition for the exact document generation and owner type.
    /// The caller must independently verify that the window belongs to the current roster.
    pub fn borrow_committed<O: WindowTransientOwner>(&self, window_id: &str, document_generation: u64) -> Option<(u64, &O::State)> {
        if self.document_generation != document_generation { return None; }
        let owner = self.owners.get(O::WINDOW_KIND_ID)?.as_ref()?;
        let (owner_type, generation, state) = owner.borrow_committed(window_id)?;
        if owner_type != std::any::TypeId::of::<O>() { return None; }
        Some((generation, state.downcast_ref::<O::State>()?))
    }

    pub fn is_empty(&self) -> bool {
        self.owners.is_empty()
    }

    #[doc(hidden)]
    pub fn refresh_demands(&self, authority: &WindowTransientAuthority, body: usize) -> Result<RetirementDemand, ValueError> {
        self.owners.get(authority.window_kind_id.as_str()).and_then(Option::as_ref).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "window transient refresh has no registered concrete window owner"))?.refresh_demands(authority, body)
    }

    #[doc(hidden)]
    pub fn refresh(&mut self, authority: &mut WindowTransientAuthority, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_plugin_window_config_mutation::WindowAuthorityRefreshStep, Fault> {
        if authority.snapshot.document_generation != self.document_generation {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.document-generation"), "window transient refresh belongs to a replaced document"));
        }
        self.owners.get_mut(authority.window_kind_id.as_str()).and_then(Option::as_mut).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.owner"), "window transient refresh has no registered concrete window owner"))?.refresh(authority, effect)
    }

    #[doc(hidden)]
    pub fn capture(&mut self, view_state: Option<&ViewModel>) -> Result<Option<WindowTransientAuthority>, Fault> {
        let Some(view_state) = view_state else { return Ok(None) };
        let Some(window_id) = view_state.window_id.as_deref() else { return Ok(None) };
        let window = view_state
            .window_instances
            .iter()
            .find(|window| window.id == window_id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.window-context"), "target window is absent from the exact ViewModel window instance roster"))?;
        let Some(owner) = self.owners.get_mut(window.window_kind_id.as_str()).and_then(Option::as_mut) else { return Ok(None) };
        owner.capture(window_id, self.document_generation).map(Some)
    }

    /// 🖼️ Captures a declared render target only when its address and kind belong to this app's roster.
    pub fn capture_for_render(&mut self, view: &ViewModel, target: Option<(&str, &str)>) -> Result<Option<WindowTransientAuthority>, Fault> {
        let Some((id, kind)) = target else { return self.capture(Some(view)); };
        let window = view.window_instances.iter().find(|window| window.id == id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-target"), "render target is absent from the app window roster"))?;
        if window.window_kind_id != kind {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-kind"), "render target has a different window kind"));
        }
        let scoped = view.scope_window_instance(id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-target"), "render target cannot be scoped"))?;
        self.capture(Some(&scoped))?.map(Some)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-owner"), "render target has no registered transient owner"))
    }

    /// 📬️ Begins publishing `mutation` under the operation's captured `authority`; a refusal hands the mutation back.
    #[doc(hidden)]
    pub fn begin(&mut self, operation: semio_framework_job::OperationId, authority: &WindowTransientAuthority, mutation: WindowTransientMutation) -> Result<Box<dyn ErasedWindowTransientPublication>, RejectedWindowTransientEmission> {
        let refuse = |mutation, code: &str, message: &str| Err(RejectedWindowTransientEmission { mutation, fault: Fault::new(FaultOrigin::Framework, FaultCode::new(code), message) });
        if authority.snapshot.document_generation != self.document_generation {
            return refuse(mutation, "window-transient.document-generation", "window transient emission belongs to a replaced document");
        }
        if mutation.window_id != authority.window_id || mutation.window_kind_id != authority.window_kind_id {
            return refuse(mutation, "window-transient.address", "window transient emission does not match the operation's exact captured window authority");
        }
        let document_generation = self.document_generation;
        match self.owners.get_mut(authority.window_kind_id.as_str()).and_then(Option::as_mut) {
            Some(owner) => owner.begin(operation, authority.generation, document_generation, mutation),
            None => refuse(mutation, "window-transient.owner", "window transient emission has no registered concrete window owner"),
        }
    }

    #[doc(hidden)]
    pub fn advance(&mut self, publication: &mut dyn ErasedWindowTransientPublication, grant: store::os_store::one_item::ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance, PluginLifecyclePrimary> {
        if publication.document_generation() != self.document_generation {
            publication.begin_close();
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.document-generation"), "window transient publication belongs to a replaced document").into());
        }
        self.owners
            .get_mut(publication.window_kind_id())
            .and_then(Option::as_mut)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.owner"), "window transient publication lost its registered concrete window owner"))?
            .advance(publication, grant, receiving)
    }

    /// 🕊️ Withdraws a publication that a newer window write or a replaced document overtook: the lane is per-window ephemeral state, so it retires without a fault.
    pub fn withdraw_overtaken(&mut self, publication: &mut dyn ErasedWindowTransientPublication) -> bool {
        if publication.document_generation() != self.document_generation {
            if publication.accepted_receipt().is_some() || matches!(publication.phase(), store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Closing | store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Complete) { return false; }
            publication.begin_close();
            return true;
        }
        self.owners.get_mut(publication.window_kind_id()).and_then(Option::as_mut).is_some_and(|owner| owner.withdraw_overtaken(publication))
    }

    /// 🔁️ Whether this authority was captured on a document that has since been replaced, so its emission is obsolete.
    pub fn replaced(&self, authority: &WindowTransientAuthority) -> bool {
        authority.snapshot.document_generation != self.document_generation
    }

    /// ⏭️ Whether another write moved the window's transient root past `authority`: its write is begun only after a further
    /// refresh, never refused and lost.
    #[doc(hidden)]
    pub fn overtaken(&mut self, authority: &WindowTransientAuthority) -> bool {
        self.owners.get_mut(authority.window_kind_id.as_str()).and_then(Option::as_mut).is_some_and(|owner| owner.generation_now(&authority.window_id) != authority.generation)
    }

    #[doc(hidden)]
    pub fn maintenance_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        for owner in self.owners.values().flatten() {
            let demand = owner.maintenance_demands(body)?;
            if demand != RetirementDemand::default() { return Ok(demand); }
        }
        Ok(Default::default())
    }

    #[doc(hidden)]
    pub fn maintenance_terminal_is_empty(&self) -> bool {
        self.maintenance_demands(0).is_ok_and(|demand| demand == RetirementDemand::default())
    }

    #[doc(hidden)]
    pub fn maintenance_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault> {
        let grant = effect.grant();
        let demand = self.maintenance_demands(grant.maximum_copy_bytes).map_err(|error| Fault::from(error.into_message()))?;
        if demand == RetirementDemand::default() { return Ok(PluginLifecycleStep::Complete(Default::default())); }
        if !fits(grant, demand) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        for owner in self.owners.values_mut().flatten() {
            if owner.maintenance_demands(grant.maximum_copy_bytes).map_err(|error| Fault::from(error.into_message()))? != RetirementDemand::default() { return owner.maintenance_step(effect); }
        }
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    #[doc(hidden)]
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if self.owner_open != 0 {
            if let Some(owner) = self.owners.get_index(self.owner_close_cursor).unwrap().as_ref() {
                return if owner.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<dyn ErasedWindowTransientStoreOwner>>>() + size_of::<usize>() * 2, release_bytes: size_of_val(owner.as_ref()), depth: 1, ..Default::default() }) } else { owner.retirement_demands(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(size_of::<usize>()); demand }) };
            }
            return Ok(RetirementDemand { copy_bytes: size_of::<usize>(), depth: 1, ..Default::default() });
        }
        if !self.owners.is_empty() { return self.owners.pop_demand(); }
        self.owners.backing_demand()
    }

    #[doc(hidden)]
    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault> {
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(PluginLifecycleStep::Complete(Default::default())); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes).map_err(|error| Fault::from(error.into_message()))?;
        if !fits(grant, demand) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        if self.owner_open != 0 {
            let count = self.owners.len();
            let slot = self.owners.get_index_mut(self.owner_close_cursor).unwrap();
            if let Some(owner) = slot.as_mut() {
                if !owner.terminal_is_empty() {
                    let step = owner.close_step(effect)?;
                    return Ok(rotate_close(step, &mut self.owner_close_cursor, count, &mut self.owner_blocked, self.owner_open));
                }
                drop(slot.take());
                self.owner_open -= 1;
                self.owner_close_cursor = (self.owner_close_cursor + 1) % count;
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }));
            }
            self.owner_close_cursor = (self.owner_close_cursor + 1) % count;
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if !self.owners.is_empty() {
            let ((_, owner), progress) = self.owners.pop_original(grant).map_err(|error| Fault::from(error.into_message()))?.expect("funded original empty transient slot remains");
            assert!(owner.is_none());
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        self.owners.close_backing_step(effect).map(|step| PluginLifecycleStep::retained(step, self.terminal_is_empty())).map_err(|error| Fault::from(error.into_message()))
    }

    #[doc(hidden)]
    pub fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}

impl Default for WindowTransientOwnerRegistry {
    fn default() -> Self { Self::for_document_generation(0) }
}

/// 📦️ The ephemeral lanes of one completion payload: presence and transient mutations plus the window-transient mutations, retired as one owner.
#[derive(semio_framework_value::RetireOwned)]
pub struct EphemeralParts<P, T> {
    pub presence: Vec<P>,
    pub transient: Vec<T>,
    pub window_transient: Vec<WindowTransientMutation>,
}

//#region 🔖️TransientRoot
/// 📦️ Declares the ephemeral transfer of a whole-root window transient ([`transient_root!`]): the mutation's owned retirement
/// (the state is `RetireOwned`), `$mutation::footprint` (one admitted item of the encoded root's bytes, refused above the store's
/// one-item bound) and `$mutation::into_state`, under a compile-time assertion that state and mutation stay within the
/// transfer's inline bound (audit F8). [`window_transient_owners!`] declares it; a module that writes its own owners (one
/// owner pair per window kind with a window config) declares it alone.
#[macro_export]
macro_rules! window_transient_transfer {
    (state: $state:ident, mutation: $mutation:ident $(,)?) => {
        const _: () = assert!(
            std::mem::size_of::<$state>() <= $crate::__kernel::ARTIFACT_EPHEMERAL_TRANSFER_MAXIMUM_INLINE_BYTES && std::mem::size_of::<$mutation>() <= $crate::__kernel::ARTIFACT_EPHEMERAL_TRANSFER_MAXIMUM_INLINE_BYTES,
            concat!(stringify!($state), " exceeds the ephemeral transfer's inline bound: box its large fields")
        );

        impl $mutation {
            #[doc = "📏️ The one admitted item this mutation publishes: the encoded root's bytes."]
            pub fn footprint(&self) -> Result<$crate::__kernel::one_item::ArtifactStoreOneItemFootprint, String> {
                let Self::Snapshot { transient } = self;
                let footprint = $crate::__kernel::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item($crate::__pack_json::to_json_string(transient).len());
                footprint.is_admissible().then_some(footprint).ok_or_else(|| concat!(stringify!($state), " exceeds its retained publication envelope").to_string())
            }

            #[doc = "📦️ The root this mutation installs, moved out without a copy."]
            pub fn into_state(self) -> $state {
                let Self::Snapshot { transient } = self;
                transient
            }
        }

    };
}
//#endregion 🔖️TransientRoot

/// 🫧️ Read-only view of the TRANSIENT lane: ephemeral state local to this client that is
/// never document content — the typed replacement for plugin `thread_local!` scratch state.
pub struct TransientView<'a, T> {
    pub snapshot: &'a T,
    pub window: Option<&'a WindowTransientSnapshot>,
}

impl<T> TransientView<'_, T> {
    pub fn window<O: WindowTransientOwner>(&self) -> Option<&O::State> {
        self.window.and_then(WindowTransientSnapshot::get::<O>)
    }
}

#[path="✍️ephemeral-write/🦀️.rs"]
mod ephemeral_write;
pub use ephemeral_write::{EphemeralWrite,EPHEMERAL_WRITE_MAXIMUM};

#[path="🎟️capture/🦀️.rs"]
mod original_capture;
pub use original_capture::OriginalWindowTransientCapture;

#[path="🧾️issuer/🦀️.rs"]
mod mutation_issuer;
pub use mutation_issuer::CapturedWindowMutationIssuer;
