//! 🧬️ Initialization folds the actual ledger operation through its installed original semantic producer.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;
use semio_os_store_replay_operation::{ArtifactDerivedOperation,ArtifactDerivedOperationMode,ArtifactReplayPreparationContext,ArtifactReplayPreparationMode,ArtifactReplayPreparationRequest,ArtifactReplayPreparationTask};
use semio_os_store_replay_operation::native::history::{OriginalHistoryInput,OriginalHistorySource};
use semio_framework_value::retained_clone::{RetainedOwnedProjection,retained_clone_grant_admits};

pub struct NativeInitializationFold<P,M:Sync+'static>{
    replacement:semio_os_store_operation_wire::OriginalReplacementReceiving<M>,
    replacement_key:Option<(usize,usize)>,
    failure:Option<semio_framework_job::OriginalTurnFailure>,
    history:Option<OriginalHistorySource<Edit<M>>>,
    issuer:Option<Arc<dyn ArtifactOwnedValueRetirementFactory<Edit<M>>>>,
    issuer_close:Option<semio_framework_value::FactoryAuthority>,
    input:OriginalHistoryInput<M>,
    owner:Option<ArtifactDerivedOperation<P,M>>,
    next:Option<Arc<P>>,
    next_close:Option<Box<dyn ErasedSnapshotRetirement>>,
    revision:[u8;32],
    phase:u8,
    closing:bool,
}
impl<P,M:Sync+'static> NativeInitializationFold<P,M>{
    /// 🔎️ The retained fold phase of the current mutation.
    pub fn phase(&self)->u8{self.phase}
}
impl<P,M:Sync+'static> Default for NativeInitializationFold<P,M>{fn default()->Self{Self{replacement:Default::default(),replacement_key:None,failure:None,history:None,issuer:None,issuer_close:None,input:Default::default(),owner:None,next:None,next_close:None,revision:[0;32],phase:0,closing:false}}}
fn poll_outcome<T:Into<RetainedCloneStep>>(poll:semio_framework_value::RetainedWorkPoll<T,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::RetainedWorkOutcome{match poll{semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},semio_framework_value::RetainedWorkPoll::Complete(turn)=>semio_framework_value::RetainedWorkOutcome{result:turn.result.map(Into::into).map_err(semio_framework_value::OriginalRetirementFailure::into_value_error),work:turn.work}}}
fn value_poll_outcome(poll:semio_framework_value::RetainedWorkPoll)->semio_framework_value::RetainedWorkOutcome{match poll{semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn}}
fn demand<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
pub(super) fn invalid_scope()->ValueError{invalid("original native receiving scope left no result")}
use semio_framework_job::OriginalTurnFailure;
pub(super) fn refuse_scope(outcome:Option<semio_framework_job::OriginalNativeReceivingOutcome>)->Result<(),OriginalTurnFailure>{
    let outcome=outcome.ok_or_else(invalid_scope)?;
    if outcome.source_refusal.is_some()||outcome.call.is_err(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original native receiving scope refused").with_retained_progress(outcome.retained_progress()).into())}
    Ok(())
}
pub(super) fn post_receiving<T>(cx:&mut StepContext<'_>,result:Result<T,ValueError>,progress:impl FnOnce(&T)->RetainedCloneProgress)->Result<T,OriginalTurnFailure>{
    match result{
        Ok(value)=>{let p=progress(&value);semio_framework_job::receive_original_receiving_work(cx,semio_framework_value::RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(p)),work:u128::from(p.copied_items as u64)})?;Ok(value)}
        Err(error)=>match semio_framework_job::receive_original_receiving_work(cx,semio_framework_value::RetainedWorkOutcome{result:Err::<RetainedCloneStep,_>(error),work:0}){Err(failure)=>Err(failure),Ok(_)=>Err(invalid_scope().into())},
    }
}

impl<P,M> NativeInitializationFold<P,M>
where P:ToValue+RetireOwned+Send+Sync+'static,M:Mutation<P>+ToValue+FromValue+OpBinary+OpText+RetireOwned+Send+'static,
{
    pub fn take_failure(&mut self)->Option<semio_framework_job::OriginalTurnFailure>{self.failure.take()}
    pub fn active(&self)->bool{self.phase!=0||!self.terminal_is_empty()}
    pub fn terminal_is_empty(&self)->bool{self.replacement.terminal_is_empty()&&self.replacement_key.is_none()&&self.history.is_none()&&self.issuer.is_none()&&self.issuer_close.is_none()&&self.input.is_none()&&self.owner.is_none()&&self.next.is_none()&&self.next_close.is_none()}
    fn physical(cx:&mut StepContext<'_>,quote:RetirementDemand,work:impl FnOnce(RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>)->Result<RetainedCloneProgress,OriginalTurnFailure>{
        let grant=cx.retained_grant();
        if cx.should_yield()||!retained_clone_grant_admits(grant,quote){return Ok(Default::default());}
        let mut outcome=None;let mut result=None;
        if !cx.with_native_receiving(&mut outcome,|control,_|{control.admit_turn_capacity(grant.maximum_capacity_bytes)?;if quote.capacity_bytes!=0{control.charge(quote.capacity_bytes)?;}result=Some(work(grant));Ok(())})?{return Ok(Default::default());}
        refuse_scope(outcome)?;
        post_receiving(cx,result.ok_or_else(invalid_scope)?,|progress|*progress)
    }
    fn physical_work(cx:&mut StepContext<'_>,quote:RetirementDemand,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome)->Result<RetainedCloneProgress,OriginalTurnFailure>{
        let grant=cx.retained_grant();
        if cx.should_yield()||!retained_clone_grant_admits(grant,quote){return Ok(Default::default());}
        let Some((turn,performed))=cx.with_original_source_effect(grant,|_,effect|run(effect))?else{return Ok(Default::default());};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        match turn.result{
            Ok(step)=>{let progress=step.progress();cx.consume_retained(progress)?;Ok(progress)}
            Err(error)=>{let _=cx.consume_retained(error.retained_progress());Err(error.into())}
        }
    }
    fn close_poll(cx:&mut StepContext<'_>,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>,&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::OriginalRetirementPoll,ValueError>)->Result<RetainedCloneStep,OriginalTurnFailure>{
        let Some((polled,_))=cx.with_original_source_effect(grant,run)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};
        match polled?{
            semio_framework_value::RetainedWorkPoll::Pending{work}=>{cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));Ok(RetainedCloneStep::Progress(Default::default()))},
            semio_framework_value::RetainedWorkPoll::Complete(turn)=>semio_framework_job::receive_original_retained_work(cx,turn),
        }
    }
    pub fn advance(&mut self,envelope:&mut ArtifactEnvelope<P,M>,runtime:&mut ArtifactStoreInitializationRuntime<P>,owners:&DocumentStoreOwners<P,M>,edit:usize,mutation:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.closing{return Err(invalid("closing initialization fold cannot accept another original operation").into());}
        if self.phase>=4{return self.finish(envelope,runtime,owners,cx);}
        if self.phase==0&&self.terminal_is_empty()&&!runtime.supersessions.is_empty(){
            let original=envelope.vcs.edits.get(edit).ok_or_else(||invalid("native effective initialization edit absent"))?;
            let selected=native_digest::with_operation_identity::<P,M,_>(original,mutation,|id|Ok(runtime.supersessions.get(id).map(|value|matches!(value.replacement,semio_os_spr::InputReplacement::Withdrawn))))?;
            if selected==Some(true){let mut completed=false;Self::physical(cx,RetirementDemand{copy_bytes:256,depth:1,..Default::default()},|_|{completed=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:256,..Default::default()})})?;return Ok(completed)}
            if selected==Some(false){let quote=demand::<semio_os_store_operation_wire::OriginalReplacementReceiving<M>>();Self::physical(cx,quote,|_|{self.replacement=Default::default();self.replacement_key=Some((edit,mutation));self.phase=1;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()})})?;return Ok(false)}
        }
        if self.replacement_key.is_some()&&self.owner.is_none()&&!self.input.is_some(){
            let original=envelope.vcs.edits.get(edit).ok_or_else(||invalid("native replacement original edit absent"))?;let factory=owners.mutation_retirement.as_ref().ok_or_else(||invalid("native replacement original mutation issuer absent"))?;
            let result=native_digest::with_operation_identity::<P,M,_>(original,mutation,|id|{let row=runtime.supersessions.get_mut(id).ok_or_else(||invalid("native replacement original supersession absent"))?;if let semio_os_spr::InputReplacement::Input{schema,..}=&row.replacement{if schema!=&envelope.schema{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"native replacement schema differs from its original artifact"))}}Ok(self.replacement.advance(&mut row.replacement,&owners.operation_wire,factory,cx))})?;
            match result{Ok(true)=>{if let Err(error)=self.replacement.take_input(self.input.slot(),cx){self.failure=Some(error)}},Ok(false)=>{},Err(error)=>self.failure=Some(error)}return Ok(false);
        }
        if self.replacement_key.is_none()&&self.issuer.is_none(){
            let quote=owners.history_edit_read_issuer_demands();
            Self::physical(cx,quote,|grant|owners.admit_history_edit_read_issuer(&mut self.issuer,grant).map(RetainedCloneStep::progress))?;return Ok(false);
        }
        if self.replacement_key.is_none()&&self.history.is_none(){
            let key=envelope.vcs.edits.retained_read_key_at(edit).ok_or_else(||invalid("initialization original edit key absent"))?;
            Self::physical(cx,OriginalHistorySource::<Edit<M>>::constructor_demand(),|grant|{let Some((source,receipt))=OriginalHistorySource::admit(key,self.issuer.as_ref().unwrap(),grant)?else{return Ok(Default::default());};self.history=Some(source);self.phase=1;Ok(receipt)})?;return Ok(false);
        }
        if self.replacement_key.is_none() && !self.input.is_some() && self.owner.is_none() {
            let history=self.history.as_mut().unwrap();let quote=history.projection_demands(&envelope.vcs.edits,cx.retained_grant().maximum_copy_bytes,&self.input,mutation+1,|edit|&edit.forwards[mutation])?;
            Self::physical_work(cx,quote,|effect|history.advance(&mut envelope.vcs.edits,&mut self.input,mutation+1,|edit|&edit.forwards[mutation],effect))?;return Ok(false);
        }
        if self.owner.is_none(){
            let factory=owners.replay_preparation.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"initialization requires its original installed native semantic producer"))?;
            let mut quote=factory.preparation_birth_demand_for(self.input.borrow()?);
            let overhead=ArtifactStoreInitializationRuntime::<P>::native_snapshot_read_demand().copy_bytes+size_of::<ArtifactDerivedOperation<P,M>>()+2*size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>();
            quote.copy_bytes=quote.copy_bytes.checked_add(overhead).ok_or_else(||invalid("native initialization producer movement overflow"))?;
            let generation=cx.generation().0;
            Self::physical(cx,quote,|grant|{
                let Some((base,_))=runtime.admit_native_snapshot_read(generation,grant)?else{return Ok(Default::default());};
                self.revision=runtime.revision.revision(runtime.current_checkpoint_id.as_deref());
                let context=ArtifactReplayPreparationContext{mode:ArtifactReplayPreparationMode::Prefix,operation_index:mutation.try_into().map_err(|_|invalid("initialization operation index exceeds native wire"))?,generation,base_revision:self.revision};
                let snapshots=owners.initial_snapshot_retirement.as_ref().ok_or_else(||invalid("initialization original snapshot issuer absent"))?;
                let mutations=owners.mutation_retirement.as_ref().ok_or_else(||invalid("initialization original mutation issuer absent"))?;
                let request=ArtifactReplayPreparationRequest{base,input:self.input.take().unwrap(),context,snapshots:Arc::clone(snapshots),mutations:Arc::clone(mutations)};
                let mut owner=ArtifactDerivedOperation{last_work:0,base:ManuallyDrop::new(None),producer:ManuallyDrop::new(None),registry:Some((**runtime.read_registry).clone()),context,failed_read:ManuallyDrop::new(None),failed_input:ManuallyDrop::new(None),registry_close:ManuallyDrop::new(None),mode:ArtifactDerivedOperationMode::HistoryPrefix,policy:semio_os_spr::MergePolicy::default(),task:ManuallyDrop::new(None),task_close:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),mutation:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(Some(Arc::clone(snapshots))),mutations:ManuallyDrop::new(Some(Arc::clone(mutations))),factory_pending:std::array::from_fn(|_|None),factory_close:None,message:0,accepted:true,ready:false,finished:false,closing:false,progress:Default::default()};
                match factory.begin(request,RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant}){
                    Ok((cursor,mut receipt))=>{*owner.task=Some(ArtifactReplayPreparationTask::new(context,cursor));self.owner=Some(owner);self.phase=2;receipt.copied_bytes+=overhead;Ok(receipt)}
                    Err((error,request))=>{*owner.failed_read=Some(request.base.into_erased());*owner.failed_input=Some(request.input);owner.factory_pending[2]=Some(request.snapshots);owner.factory_pending[3]=Some(request.mutations);owner.cancel();self.owner=Some(owner);let mut receipt=error.retained_progress();receipt.copied_items=receipt.copied_items.max(1);receipt.copied_bytes+=overhead;Err(error.with_retained_progress(receipt))}
                }
            })?;return Ok(false);
        }
        let owner=self.owner.as_mut().unwrap();
        if owner.is_finished(){
            let foreign=owner.prepared.as_ref().is_some_and(|prepared|prepared.foreign_steps);
            if foreign{
                let original=envelope.vcs.edits.get(edit).ok_or_else(||invalid("native initialization foreign edit absent"))?;let identity=CursorRevisionAccumulator::hash_record(b"edit-id",&[original.id.as_bytes()]);let key=(identity,mutation);let index=&mut runtime.revision.unit_flags;
                if !index.contains_key(&key){
                    let capacity=index.next_insert_capacity_byte_demand(&key,cx.retained_grant().maximum_copy_bytes)?;let quote=RetirementDemand{copy_bytes:if capacity==0{size_of::<(([u8;32],usize),bool)>()}else{0},capacity_bytes:capacity,depth:index.next_insert_depth_demand(&key)?,release_bytes:0};
                    Self::physical(cx,quote,|grant|{if capacity!=0{return index.reserve_insert_step(&key,grant).map_err(|(error,receipt)|error.with_retained_progress(receipt));}index.insert_reserved(key,true,grant).map_err(|_|invalid("native initialization original foreign flag insertion refused"))?;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()})})?;return Ok(false);
                }
            }
            Self::physical(cx,demand::<semio_os_store_replay_operation::ArtifactReplayPrepared<P,M>>(),|_|{let mut prepared=owner.prepared.take().ok_or_else(||invalid("native initialization result owner absent"))?;if !matches!(&prepared.inverse,Ok(rows)if rows.terminal_is_empty())||prepared.messages.capacity()!=0||prepared.apply_refusal.is_some()||prepared.input_refusal.is_some(){*owner.prepared=Some(prepared);return Err(invalid("native initialization producer left unsettled result fields"));}self.next=prepared.next.take();owner.cancel();self.phase=4;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<semio_os_store_replay_operation::ArtifactReplayPrepared<P,M>>(),..Default::default()})})?;return Ok(false);
        }
        let grant=cx.retained_grant();let quote=owner.demands(cx.generation().0,self.revision,grant.maximum_copy_bytes,cx.fuel_remaining())?;
        if cx.should_yield()||!retained_clone_grant_admits(grant,quote){return Ok(false);}
        let generation=cx.generation().0;let clock=cx.clock_source();let deadline=cx.deadline_us();
        let mut outcome=None;let mut stepped=None;
        if !cx.with_native_receiving(&mut outcome, |control, available| {
            let step = if owner.requires_original_control()
                && (!control.has_retirement_failure_storage() || control.failure_storage_birth_pending())
            {
                match control.prepare_failure_storage(available) {
                    semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
                    semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result,
                }
            } else {
                owner.step(generation, self.revision, available.maximum_copy_bytes, available, control, &mut || clock().is_none_or(|now| now >= deadline))
            };
            stepped = Some(step);
            Ok(())
        })? { return Ok(false); }
        refuse_scope(outcome)?;post_receiving(cx,stepped.ok_or_else(invalid_scope)?.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error),|step|step.progress())?;Ok(false)
    }
    pub fn close_demands(&self,envelope:&ArtifactEnvelope<P,M>,runtime:&ArtifactStoreInitializationRuntime<P>,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(owner)=self.owner.as_ref(){return if owner.terminal_is_empty(){Ok(demand::<Option<ArtifactDerivedOperation<P,M>>>())}else{owner.demands(owner.context.generation,owner.context.base_revision,body,u64::MAX)};}
        if self.input.occupied(){return if self.input.terminal_is_empty(){Ok(demand::<Option<RetainedOwnedProjection<M>>>())}else{self.input.close_demand(body)};}
        if let Some(owner)=self.next_close.as_ref(){return semio_framework_value::factory_ticket_demands(owner,body);}
        if self.closing&&self.next.is_some(){return Ok(RetirementDemand{capacity_bytes:ReturnedSnapshotReadRetirement::<P>::constructor_capacity_bytes(),depth:1,..Default::default()});}
        if self.replacement_key.is_some(){return self.replacement.close_demands(body);}
        if let Some(history)=self.history.as_ref(){return if history.terminal_is_empty(){Ok(demand::<Option<OriginalHistorySource<Edit<M>>>>())}else{history.close_demands(&envelope.vcs.edits,body)};}
        let read=runtime.native_read_retirement_demands(body)?;
        if read!=Default::default(){return Ok(read);}
        if self.next.is_some(){return Ok(ArtifactStoreInitializationRuntime::<P>::adopt_native_next_demand());}
        if self.issuer.is_some(){return Ok(demand::<Arc<dyn semio_framework_value::FactoryRetirement>>());}
        if let Some(owner)=self.issuer_close.as_ref(){return if owner.terminal_is_empty(){Ok(demand::<Option<semio_framework_value::FactoryAuthority>>())}else{owner.demands(body)};}
        Ok(demand::<u8>())
    }
    fn retire_owner(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(owner)=self.owner.as_mut()else{return Ok(true);};
        owner.cancel();
        if owner.terminal_is_empty(){Self::physical(cx,demand::<Option<ArtifactDerivedOperation<P,M>>>(),|_|{self.owner=None;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<ArtifactDerivedOperation<P,M>>>(),..Default::default()})})?;return Ok(self.owner.is_none());}
        let grant=cx.retained_grant();let quote=owner.demands(owner.context.generation,owner.context.base_revision,grant.maximum_copy_bytes,u64::MAX)?;
        if owner.pending_receiving_recovery(){
            let demand=owner.pending_receiving_demand().unwrap_or(quote);
            cx.recover_native_receiving(demand,|control|owner.recover_receiving(grant.maximum_copy_bytes,control))?;
            return Ok(false);
        }
        if !retained_clone_grant_admits(grant,quote){return Ok(false);}
        Self::close_poll(cx,grant,|cx,effect|cx.with_native_retirement(|control|Ok(owner.close_step_controlled(grant.maximum_copy_bytes,effect,control))))?;Ok(false)
    }
    fn finish(&mut self,envelope:&mut ArtifactEnvelope<P,M>,runtime:&mut ArtifactStoreInitializationRuntime<P>,owners:&DocumentStoreOwners<P,M>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.retire_owner(cx)?{return Ok(false);}
        if self.input.occupied(){
            if self.input.terminal_is_empty(){Self::physical(cx,demand::<Option<RetainedOwnedProjection<M>>>(),|_|{self.input.vacate();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<RetainedOwnedProjection<M>>>(),..Default::default()})})?;}
            else{let quote=self.input.close_demand(cx.retained_grant().maximum_copy_bytes)?;Self::physical_work(cx,quote,|effect|match self.input.as_mut(){Some(input)=>poll_outcome(input.close_step(effect)),None=>semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("initialization input owner is absent")),work:0}})?;}
            return Ok(false);
        }
        if self.next_close.is_some(){
            let quote=semio_framework_value::factory_ticket_demands(self.next_close.as_ref().unwrap(),cx.retained_grant().maximum_copy_bytes)?;let grant=cx.retained_grant();
            if !retained_clone_grant_admits(grant,quote){return Ok(false);}
            Self::close_poll(cx,grant,|cx,effect|cx.with_native_retirement(|control|Ok(semio_framework_value::close_factory_ticket_controlled(&mut self.next_close,effect.grant().maximum_copy_bytes,effect,control))))?;return Ok(false);
        }
        if self.closing&&self.next.is_some(){
            let quote=RetirementDemand{capacity_bytes:ReturnedSnapshotReadRetirement::<P>::constructor_capacity_bytes(),depth:1,..Default::default()};
            Self::physical_work(cx,quote,|effect|{let Some(factory)=owners.initial_snapshot_retirement.as_ref()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid("initialization original snapshot issuer absent")),work:0}};let mut alias=Some(Arc::clone(factory));let outcome=poll_outcome(ReturnedSnapshotReadRetirement::<P>::admit_original(&mut self.next,&mut alias,&mut self.next_close,effect));drop(alias);outcome})?;return Ok(false);
        }
        if let Some((edit,mutation))=self.replacement_key{
            let original=envelope.vcs.edits.get(edit).ok_or_else(||invalid("closing native replacement edit absent"))?;
            let result=native_digest::with_operation_identity::<P,M,_>(original,mutation,|id|{let row=runtime.supersessions.get_mut(id).ok_or_else(||invalid("closing original supersession absent"))?;Ok(self.replacement.close(&mut row.replacement,cx))})?;
            match result{Ok(true)=>{let quote=demand::<Option<(usize,usize)>>();Self::physical(cx,quote,|_|{self.replacement_key=None;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()})})?;},Ok(false)=>{},Err(error)=>self.failure=Some(error)}return Ok(false);
        }
        if let Some(history)=self.history.as_mut(){
            history.begin_close();
            if history.terminal_is_empty(){Self::physical(cx,demand::<Option<OriginalHistorySource<Edit<M>>>>(),|_|{self.history=None;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<OriginalHistorySource<Edit<M>>>>(),..Default::default()})})?;}
            else{let quote=history.close_demands(&envelope.vcs.edits,cx.retained_grant().maximum_copy_bytes)?;Self::physical_work(cx,quote,|effect|self.history.as_mut().unwrap().close_step(&mut envelope.vcs.edits,effect))?;}
            return Ok(false);
        }
        let factory=owners.initial_snapshot_retirement.as_ref().ok_or_else(||invalid("initialization original snapshot issuer absent"))?;
        let quote=runtime.native_read_retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
        if quote!=Default::default(){Self::physical_work(cx,quote,|effect|semio_framework_value::RetainedWorkOutcome{result:runtime.settle_native_read_step(factory,effect),work:0})?;return Ok(false);}
        if self.next.is_some(){Self::physical_work(cx,ArtifactStoreInitializationRuntime::<P>::adopt_native_next_demand(),|effect|semio_framework_value::RetainedWorkOutcome{result:runtime.adopt_native_next::<M>(&mut self.next,factory,effect).map(RetainedCloneStep::Progress),work:0})?;return Ok(false);}
        if self.issuer.is_some(){Self::physical(cx,demand::<Arc<dyn semio_framework_value::FactoryRetirement>>(),|_|{self.issuer_close=Some(semio_framework_value::FactoryAuthority::new(self.issuer.take().unwrap()));Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>(),..Default::default()})})?;return Ok(false);}
        if let Some(owner)=self.issuer_close.as_ref(){
            if owner.terminal_is_empty(){Self::physical(cx,demand::<Option<semio_framework_value::FactoryAuthority>>(),|_|{self.issuer_close=None;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_framework_value::FactoryAuthority>>(),..Default::default()})})?;}
            else{let quote=owner.demands(cx.retained_grant().maximum_copy_bytes)?;Self::physical_work(cx,quote,|effect|match self.issuer_close.as_mut(){Some(owner)=>poll_outcome(owner.step(effect.grant().maximum_copy_bytes,effect)),None=>semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("initialization issuer closure is absent")),work:0}})?;}
            return Ok(false);
        }
        let mut complete=false;
        Self::physical(cx,demand::<u8>(),|_|{self.phase=0;self.closing=false;complete=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<u8>(),..Default::default()})})?;
        Ok(complete)
    }
    pub fn begin_close(&mut self){self.closing=true;if let Some(owner)=self.owner.as_mut(){owner.cancel();}if let Some(history)=self.history.as_mut(){history.begin_close();}}
    pub fn close(&mut self,envelope:&mut ArtifactEnvelope<P,M>,runtime:&mut ArtifactStoreInitializationRuntime<P>,owners:&DocumentStoreOwners<P,M>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.closing=true;self.finish(envelope,runtime,owners,cx)}
}
