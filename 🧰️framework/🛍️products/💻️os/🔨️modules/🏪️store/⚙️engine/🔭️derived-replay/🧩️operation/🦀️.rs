//! 🧩️ Store coordinator admissions bind original semantic producers to the component frontier.
use super::*;
use semio_framework_value::{RetirementDemand,ValueRefusalKind};
use std::mem::ManuallyDrop;
fn funded(grant:RetainedCloneGrant,demand:RetirementDemand)->bool { grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth }
fn header<T>()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()} }
fn refusal(message:&'static str)->ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated,message) }
/// 🧳️ Owns the sole initialized prefix of one reserved derived operation.
pub struct ArtifactDerivedOperationBirth<P,M:Sync>{allocation:Option<Box<std::mem::MaybeUninit<ArtifactDerivedOperation<P,M>>>>,phase:u8,progress:semio_os_store_replay_operation::ArtifactReplayPreparationProgress}
impl<P,M:Sync> ArtifactDerivedOperationBirth<P,M>{
    pub fn new()->Self{Self{allocation:Some(Box::<ArtifactDerivedOperation<P,M>>::new_uninit()),phase:0,progress:semio_os_store_replay_operation::ArtifactReplayPreparationProgress{items:1,bytes:size_of::<Self>()+size_of::<Option<Self>>()+size_of::<ArtifactDerivedOperation<P,M>>()}}}
    pub fn release(mut self){self.allocation.take();}
}
impl<P,M:Sync> Drop for ArtifactDerivedOperationBirth<P,M>{fn drop(&mut self){assert!(self.allocation.is_none()||std::thread::panicking(),"derived operation birth retains its paid backing until transfer or release");}}
impl<'a, P, M, Log> StoreDerived<'a, P, M, Log>
where
    P: semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
    Log: std::ops::Deref<Target = StoreLog<P, M>>,
{
    /// 🎟️ Quotes the installed original producer before any projection alias transfers.
    pub fn derived_operation_birth_demand(&self,source:&ArtifactDerivedSnapshot<P>)->Result<RetirementDemand,ValueError> {
        self.admit_derived_source(&source.registry,source.generation,source.revision).map_err(|_|refusal("derived operation requires this Store's current original source"))?;
        self.owned_mutation_retirement_factory()?;
        if self.owners.initial_snapshot_retirement_factory.is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"derived operation requires its installed snapshot cleanup issuer"));}
        self.owners.replay_preparation_factory.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"derived operation requires its installed semantic factory"))?;
        let demand=RetirementDemand{copy_bytes:size_of::<ArtifactDerivedOperation<P,M>>()+SnapshotRead::<P>::capture_copy_byte_demand()+5*size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>(),depth:1,..Default::default()};
        Ok(demand)
    }
    /// 🌱️ Moves a genuine retained input and original Store read into its installed semantic producer.
    pub fn begin_derived_operation(&self,slot:&mut Option<ArtifactDerivedOperation<P,M>>,source:&ArtifactDerivedSnapshot<P>,input:&mut Option<semio_framework_value::retained_clone::RetainedOwnedProjection<M>>,operation_index:u32,mode:ArtifactDerivedOperationMode,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,ValueError> {
        if slot.is_some(){return Err(refusal("derived operation slot retains its original producer"));}
        let demand=self.derived_operation_birth_demand(source)?;if !funded(grant,demand){return Ok(None);}
        if input.is_none(){return Err(refusal("derived operation requires a genuine original input projection"));}
        let context=ArtifactReplayPreparationContext{mode:ArtifactReplayPreparationMode::Prefix,operation_index,generation:source.generation,base_revision:source.revision};
        let alias=Arc::clone(&source.owner);let lease=match self.owners.snapshot_read_leases.try_issue_original(Arc::clone(&alias)){Ok(lease)=>lease,Err((refusal,alias))=>{drop(alias);let error=refusal.into_value_error();if error.kind==semio_framework_value::ValueRefusalKind::OwnershipLimit{return Ok(None);}return Err(error);}};
        let mut owner=ArtifactDerivedOperation{base:ManuallyDrop::new(Some(SnapshotRead::new(alias,lease))),producer:ManuallyDrop::new(Some(Arc::clone(self.owners.replay_preparation_factory.as_ref().unwrap()))),registry:Some(source.registry.clone()),context,failed_read:ManuallyDrop::new(None),failed_input:ManuallyDrop::new(input.take()),registry_close:ManuallyDrop::new(None),mode,policy:self.merge_policy(),task:ManuallyDrop::new(None),task_close:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),mutation:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(Some(Arc::clone(self.owners.initial_snapshot_retirement_factory.as_ref().unwrap()))),mutations:ManuallyDrop::new(Some(Arc::clone(self.owners.mutation_retirement_factory.as_ref().unwrap()))),factory_pending:std::array::from_fn(|_|None),factory_close:None,message:0,accepted:true,ready:false,finished:false,closing:false,last_work:0,progress:Default::default()};
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};owner.record(progress);*slot=Some(owner);Ok(Some(progress))
    }
    /// 📦️ Quotes one bounded group of final-address initialization.
    pub fn derived_operation_boxed_birth_demand(&self,source:&ArtifactDerivedSnapshot<P>,birth:&ArtifactDerivedOperationBirth<P,M>)->Result<RetirementDemand,ValueError>{
        self.derived_operation_birth_demand(source)?;
        let phase=birth.phase;let copy=match phase{
            0=>size_of::<Option<semio_framework_value_snapshot_read::SnapshotReadRegistryAliasRetirement>>(),
            1=>size_of::<Option<ErasedSnapshotRead>>(),
            2=>size_of::<Option<semio_os_store_replay_operation::ArtifactReplayPreparationTask<P,M>>>()+size_of::<Option<semio_os_store_replay_operation::ArtifactReplayPreparationRetirement<P,M>>>(),
            3=>size_of::<Option<ArtifactReplayPrepared<P,M>>>(),
            4=>size_of::<Option<M>>(),
            5=>size_of::<Option<Box<dyn ErasedSnapshotRetirement>>>()+size_of::<[Option<Arc<dyn semio_framework_value::FactoryRetirement>>;5]>()+size_of::<Option<Box<semio_framework_value::FactoryAuthority>>>(),
            6=>size_of::<Option<SnapshotRead<P>>>()+size_of::<Option<Arc<dyn semio_os_store_replay_operation::ArtifactReplayPreparationFactory<P,M>>>>()+size_of::<Option<SnapshotReadRegistryHandle>>()+size_of::<Option<semio_framework_value::retained_clone::RetainedOwnedProjection<M>>>()+size_of::<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<P>>>>()+size_of::<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<M>>>>()+size_of::<ArtifactReplayPreparationContext>()+size_of::<ArtifactDerivedOperationMode>()+size_of::<protocol::MergePolicy>()+size_of::<semio_os_store_replay_operation::ArtifactReplayPreparationProgress>()+size_of::<usize>()+size_of::<u64>()+4*size_of::<bool>()+SnapshotRead::<P>::capture_copy_byte_demand()+5*size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>(),
            _=>return Err(refusal("derived operation birth phase is invalid")),
        };
        Ok(RetirementDemand{copy_bytes:if phase==0{copy+2*size_of::<ArtifactDerivedOperationBirth<P,M>>()}else{2*copy+2*size_of::<ArtifactDerivedOperationBirth<P,M>>()},depth:1,..Default::default()})
    }
    /// 🌱️ Writes only one funded group into the reserved original backing.
    pub fn begin_derived_operation_boxed(&self,slot:&mut Option<ArtifactDerivedOperationBirth<P,M>>,source:&ArtifactDerivedSnapshot<P>,input:&mut Option<semio_framework_value::retained_clone::RetainedOwnedProjection<M>>,operation_index:u32,mode:ArtifactDerivedOperationMode,grant:RetainedCloneGrant)->Result<Option<(Option<Box<ArtifactDerivedOperation<P,M>>>,RetainedCloneProgress)>,ValueError>{
        if slot.is_none(){return Err(refusal("derived operation requires its reserved final backing"));}
        let demand=self.derived_operation_boxed_birth_demand(source,slot.as_ref().unwrap())?;if !funded(grant,demand){return Ok(None);}
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
        let birth=slot.as_mut().unwrap();let pointer=birth.allocation.as_mut().unwrap().as_mut_ptr();
        match birth.phase{
            0=>unsafe{std::ptr::addr_of_mut!((*pointer).registry_close).cast::<Option<semio_framework_value_snapshot_read::SnapshotReadRegistryAliasRetirement>>().write(None);},
            1=>unsafe{std::ptr::addr_of_mut!((*pointer).failed_read).write(ManuallyDrop::new(None));},
            2=>unsafe{std::ptr::addr_of_mut!((*pointer).task).write(ManuallyDrop::new(None));std::ptr::addr_of_mut!((*pointer).task_close).write(ManuallyDrop::new(None));},
            3=>unsafe{std::ptr::addr_of_mut!((*pointer).prepared).write(ManuallyDrop::new(None));},
            4=>unsafe{std::ptr::addr_of_mut!((*pointer).mutation).write(ManuallyDrop::new(None));},
            5=>unsafe{std::ptr::addr_of_mut!((*pointer).retirement).write(ManuallyDrop::new(None));std::ptr::addr_of_mut!((*pointer).factory_pending).write(std::array::from_fn(|_|None));std::ptr::addr_of_mut!((*pointer).factory_close).write(None);},
            6=>{
                if input.is_none(){return Err(refusal("derived operation requires a genuine original input projection"));}
                let context=ArtifactReplayPreparationContext{mode:ArtifactReplayPreparationMode::Prefix,operation_index,generation:source.generation,base_revision:source.revision};
                let alias=Arc::clone(&source.owner);let lease=match self.owners.snapshot_read_leases.try_issue_original(Arc::clone(&alias)){Ok(lease)=>lease,Err((refusal,alias))=>{drop(alias);let error=refusal.into_value_error();if error.kind==semio_framework_value::ValueRefusalKind::OwnershipLimit{return Ok(None);}return Err(error);}};
                let producer=Arc::clone(self.owners.replay_preparation_factory.as_ref().unwrap());let registry=source.registry.clone();let policy=self.merge_policy();let snapshots=Arc::clone(self.owners.initial_snapshot_retirement_factory.as_ref().unwrap());let mutations=Arc::clone(self.owners.mutation_retirement_factory.as_ref().unwrap());
                unsafe{
                    std::ptr::addr_of_mut!((*pointer).base).write(ManuallyDrop::new(Some(SnapshotRead::new(alias,lease))));
                    std::ptr::addr_of_mut!((*pointer).producer).write(ManuallyDrop::new(Some(producer)));
                    std::ptr::addr_of_mut!((*pointer).registry).write(Some(registry));
                    std::ptr::addr_of_mut!((*pointer).context).write(context);
                    std::ptr::addr_of_mut!((*pointer).failed_input).write(ManuallyDrop::new(input.take()));
                    std::ptr::addr_of_mut!((*pointer).mode).write(mode);std::ptr::addr_of_mut!((*pointer).policy).write(policy);
                    std::ptr::addr_of_mut!((*pointer).snapshots).write(ManuallyDrop::new(Some(snapshots)));std::ptr::addr_of_mut!((*pointer).mutations).write(ManuallyDrop::new(Some(mutations)));
                    std::ptr::addr_of_mut!((*pointer).message).write(0);std::ptr::addr_of_mut!((*pointer).accepted).write(true);std::ptr::addr_of_mut!((*pointer).ready).write(false);std::ptr::addr_of_mut!((*pointer).finished).write(false);std::ptr::addr_of_mut!((*pointer).closing).write(false);
                    std::ptr::addr_of_mut!((*pointer).last_work).write(0);std::ptr::addr_of_mut!((*pointer).progress).write(semio_os_store_replay_operation::ArtifactReplayPreparationProgress{items:birth.progress.items.saturating_add(1),bytes:birth.progress.bytes.saturating_add(progress.copied_bytes)});
                }
                let allocation=birth.allocation.take().unwrap();*slot=None;let owner=unsafe{allocation.assume_init()};return Ok(Some((Some(owner),progress)));
            }
            _=>return Err(refusal("derived operation birth phase is invalid")),
        }
        birth.phase+=1;birth.progress.items=birth.progress.items.saturating_add(1);birth.progress.bytes=birth.progress.bytes.saturating_add(progress.copied_bytes);Ok(Some((None,progress)))
    }
    /// 📏️ Requires this Store's original issuer before exposing the next retained work frontier.
    pub fn derived_operation_demands(&self,owner:&ArtifactDerivedOperation<P,M>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
        if !owner.registry.as_ref().is_none_or(|registry|registry.ptr_eq(&self.owners.snapshot_read_leases)){return Err(refusal("foreign derived operation issuer"));}owner.demands(self.generation(),self.content_revision(),body,maximum_work_units)
    }
    /// 🧳️ Keeps a refused replay request's original read, projection and exact issuers for paid closure.
    pub fn retain_refused_replay_request(&self,request:ArtifactReplayPreparationRequest<P,M>)->ArtifactDerivedOperation<P,M>{
        ArtifactDerivedOperation{base:ManuallyDrop::new(None),producer:ManuallyDrop::new(None),registry:Some(self.owners.snapshot_read_leases.clone()),context:request.context,failed_read:ManuallyDrop::new(Some(request.base.into_erased())),failed_input:ManuallyDrop::new(Some(request.input)),registry_close:ManuallyDrop::new(None),mode:ArtifactDerivedOperationMode::HistoryPrefix,policy:self.merge_policy(),task:ManuallyDrop::new(None),task_close:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),mutation:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(Some(request.snapshots)),mutations:ManuallyDrop::new(Some(request.mutations)),factory_pending:std::array::from_fn(|_|None),factory_close:None,message:0,accepted:false,ready:false,finished:false,closing:true,last_work:0,progress:Default::default()}
    }
    /// ⏯️ Supplies the current frontier to the original retained operation; closing needs no source reads.
    pub fn step_derived_operation(&self,owner:&mut ArtifactDerivedOperation<P,M>,body:usize,grant:RetainedCloneGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,deadline:&mut dyn FnMut()->bool)->Result<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{
        if !owner.registry.as_ref().is_none_or(|registry|registry.ptr_eq(&self.owners.snapshot_read_leases)){return Err(refusal("foreign derived operation issuer").into());}owner.step(self.generation(),self.content_revision(),body,grant,receiving,deadline)
    }
    /// 📤️ Transfers only a completely settled result from the same unchanged Store authority.
    pub fn take_derived_operation(&self,owner:&mut ArtifactDerivedOperation<P,M>,grant:RetainedCloneGrant)->Result<Option<((Option<ArtifactDerivedSnapshot<P>>,Vec<protocol::MutationMessage>),RetainedCloneProgress)>,ValueError> {
        if !owner.is_finished(){return Ok(None);}if !owner.registry.as_ref().is_some_and(|registry|registry.ptr_eq(&self.owners.snapshot_read_leases)){return Err(refusal("derived operation handoff requires its original Store issuer"));}if owner.context.generation!=self.generation()||owner.context.base_revision!=self.content_revision(){return Err(refusal("derived operation result moved from its original Store frontier"));}
        let demand=header::<ArtifactReplayPrepared<P,M>>();if !funded(grant,demand){return Ok(None);}let mut prepared=owner.prepared.take().unwrap();owner.finished=false;owner.closing=true;let result=(prepared.next.take().map(|next|self.seal_derived_snapshot(next)),std::mem::take(&mut prepared.messages));let p=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};owner.record(p);Ok(Some((result,p)))
    }
}

