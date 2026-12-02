//! 🔗️ The original snapshot reader and mutation slot for CreateNode source admission.

use crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::{CreateNode,Puzzle2dMutation};
use crate::Puzzle2dSnapshot;
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceOwner,RetainedCloneBinding,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,RetainedOwnedProjectionAdmission,retained_clone_grant_admits};
use semio_framework_value::retained_clone::original_slot::RetainedOriginalSlot;
use store::os_store::snapshot_read::SnapshotRead;
use std::sync::Arc;

#[path="📸️snapshot.rs"]
mod snapshot;

pub(crate) type MutationFactory=Arc<dyn ArtifactOwnedValueRetirementFactory<Puzzle2dMutation>>;

/// 🧳️ Holds the actual Store sources until both are returned to their original owners.
pub(crate) struct Puzzle2dCreateNodeSources {
    snapshot: OriginalSourceOwner<Puzzle2dPlaySnapshot,SnapshotRead<Puzzle2dPlaySnapshot>>,
    mutation: RetainedOriginalSlot<Puzzle2dMutation>,
    snapshot_projection: RetainedOwnedProjectionAdmission<Puzzle2dSnapshot>,
    mutation_projection: RetainedOwnedProjectionAdmission<CreateNode>,
    returned_mutation_factory: Option<MutationFactory>,
    snapshot_drive:snapshot::SnapshotDrive,
}

fn projection_demand<S:?Sized,T:?Sized+Sync>(source:RetainedCloneRef<'_,S>,output:&RetainedOwnedProjectionAdmission<T>)->Result<(RetirementDemand,u64),ValueError> {
    if !output.terminal_is_empty(){return Err(ValueError::invariant("create source projection is occupied"));}
    let binding:Option<RetainedCloneBinding>=None;
    let mut demand=source.binding_demand(&binding)?.ok_or_else(||ValueError::invariant("create source projection is bound"))?;
    let prefix=RetainedCloneRef::<S>::projection_demand::<T>().copy_bytes+2*std::mem::size_of::<Option<()>>();
    demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<std::ptr::NonNull<T>>>()).and_then(|bytes|bytes.checked_add(prefix)).ok_or_else(||ValueError::invariant("create source projection extent overflow"))?;
    demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::invariant("create source projection depth overflow"))?;
    let work=source.binding_work_demand(&binding)?.checked_add(RetainedCloneRef::<S>::projection_work_demand(1)?).and_then(|work|work.checked_add(1)).ok_or_else(||ValueError::invariant("create source projection work overflow"))?;Ok((demand,work))
}

fn admit_projection<'r,T:?Sized+Sync>(projected:RetainedCloneRef<'_,T>,output:&mut RetainedOwnedProjectionAdmission<T>,mut demand:RetirementDemand,work:u64,prefix:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
    demand.copy_bytes-=prefix;demand.depth-=1;
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    if !effect.performed(1)?{return Err(ValueError::invariant("create projection reply scope exceeded Work"));}
    let mut route=None;let mut scope=reply.scope_mapped(&mut route,(),move |result|match result{
        Ok(step)=>{let mut progress=step.progress().checked_add(RetainedCloneProgress{copied_bytes:prefix,..Default::default()})?;progress.copied_items=progress.copied_items.max(1);Ok(match step{RetainedCloneStep::Complete(_)=>RetainedCloneStep::Complete(progress),RetainedCloneStep::Progress(_)=>RetainedCloneStep::Progress(progress)})},
        Err(error)=>{let progress=error.retained_progress().checked_add(RetainedCloneProgress{copied_bytes:prefix,..Default::default()})?;Err(error.with_retained_progress(progress))},
    })?;
    let mut child=effect.reborrow(grant,work)?;drop(output.admit(projected,&mut child,scope.borrow()?)?);
    if !scope.is_recorded(){return Err(ValueError::invariant("create synchronous projection admission stayed pending"));}Ok(scope.forwarded())
}

fn project_snapshot_from<'r>(source:RetainedCloneRef<'_,Puzzle2dPlaySnapshot>,output:&mut RetainedOwnedProjectionAdmission<Puzzle2dSnapshot>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> {
    let (demand,work)=projection_demand(source,output)?;
    if effect.work_source_turn().is_none(){return Err(ValueError::invariant("create snapshot projection requires original Work"));}
    if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
    let projection_work=RetainedCloneRef::<Puzzle2dPlaySnapshot>::projection_work_demand(1)?;
    if !effect.performed(projection_work)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"create snapshot projection exceeded original Work"))));}
    let prefix=RetainedCloneRef::<Puzzle2dPlaySnapshot>::projection_demand::<Puzzle2dSnapshot>().copy_bytes+2*std::mem::size_of::<Option<()>>();
    admit_projection(source.project(1,|snapshot|snapshot.typed.as_ref()),output,demand,work-projection_work-1,prefix,effect,reply)
}

fn project_mutation_from<'r>(source:RetainedCloneRef<'_,Puzzle2dMutation>,output:&mut RetainedOwnedProjectionAdmission<CreateNode>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> {
    let (demand,work)=projection_demand(source,output)?;
    if effect.work_source_turn().is_none(){return Err(ValueError::invariant("create mutation projection requires original Work"));}
    if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
    let projection_work=RetainedCloneRef::<Puzzle2dMutation>::projection_work_demand(1)?;
    if !effect.performed(projection_work)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"create mutation projection exceeded original Work"))));}
    let projected=match source.try_project(1,|mutation|match mutation{Puzzle2dMutation::CreateNode(payload)=>Ok(payload),_=>Err(ValueError::invariant("create mutation source has a different variant"))}){Ok(source)=>source,Err(error)=>return Ok(reply.complete(Err(error)))};
    let prefix=RetainedCloneRef::<Puzzle2dMutation>::projection_demand::<CreateNode>().copy_bytes+2*std::mem::size_of::<Option<()>>();
    admit_projection(projected,output,demand,work-projection_work-1,prefix,effect,reply)
}

impl Default for Puzzle2dCreateNodeSources {
    fn default()->Self {Self {snapshot:OriginalSourceOwner::vacant(),mutation:RetainedOriginalSlot::vacant(),snapshot_projection:RetainedOwnedProjectionAdmission::vacant(),mutation_projection:RetainedOwnedProjectionAdmission::vacant(),returned_mutation_factory:None,snapshot_drive:Default::default()}}
}

impl Puzzle2dCreateNodeSources {
    pub fn snapshot(&mut self)->&mut OriginalSourceOwner<Puzzle2dPlaySnapshot,SnapshotRead<Puzzle2dPlaySnapshot>> {&mut self.snapshot}
    pub fn mutation(&mut self)->&mut RetainedOriginalSlot<Puzzle2dMutation> {&mut self.mutation}
    /// 📏️ Quotes the actual factory-backed read admission until its original loan is available.
    pub fn mutation_read_demand(&self,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        if self.mutation.is_empty(){return Err(ValueError::invariant("create mutation original is absent"));}
        let key=self.mutation.key();if self.mutation.borrow(key).is_ok(){return Ok(None);}
        Ok(Some((self.mutation.demands(key,body)?,self.mutation.read_work_demand(key,body)?)))
    }
    /// 📥️ Advances or recovers the slot's own read and retains its exact factory issuer.
    pub fn mutation_read_into<'r>(&mut self,factory:&MutationFactory,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
        if self.returned_mutation_factory.is_some(){return Err(ValueError::invariant("create mutation factory return remains resident"));}
        let key=self.mutation.key();if recover{self.mutation.recover_advance_read_into(key,factory,effect,reply)}else{self.mutation.advance_read_into(key,factory,effect,reply)}
    }
    /// 📏️ Quotes return of the actual read only after the projected CreateNode alias is closed.
    pub fn mutation_read_return_demand(&self,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        if !self.mutation_projection.terminal_is_empty(){return Err(ValueError::invariant("create mutation projection is still retained"));}
        if self.mutation.read_failure().is_some(){return Err(ValueError::invariant("create mutation read retains an unreturned failure"));}
        if !self.mutation.has_read(){return Ok(None);}let key=self.mutation.key();let demand=self.mutation.return_demands(key,body)?;let work=self.mutation.return_work_demand(key,body)?;let actual_body=demand.copy_bytes;
        if self.mutation.return_demands(key,actual_body)?!=demand||self.mutation.return_work_demand(key,actual_body)?!=work{return Err(ValueError::invariant("create mutation return quote changes under its actual copy grant"));}Ok(Some((demand,work)))
    }
    pub fn mutation_read_requires_original_birth(&self)->bool{self.mutation_projection.terminal_is_empty()&&self.mutation.read_requires_original_birth()}
    pub fn mutation_read_requires_original_control(&self)->bool{self.mutation_projection.terminal_is_empty()&&self.mutation.read_requires_original_control()}
    /// 🌱️ Continues the slot's selected original read retirement birth.
    pub fn mutation_read_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if !self.mutation_read_requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("create mutation read has no selected original birth").into()),work:0});}self.mutation.read_original_birth_step(original,grant)}
    /// ♻️ Returns the actual read and its cloned factory into this pair's resident slot.
    pub fn mutation_read_return_into<'r>(&mut self,body:usize,original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
        if !self.mutation_projection.terminal_is_empty(){return Err(ValueError::invariant("create mutation projection is still retained"));}
        if body!=effect.grant().maximum_copy_bytes{return Err(ValueError::invariant("create mutation return body differs from its actual copy grant"));}
        let key=self.mutation.key();if !recover{let(demand,_)=self.mutation_read_return_demand(body)?.ok_or_else(||ValueError::invariant("create mutation read return is absent"))?;if demand.copy_bytes!=body{return Err(ValueError::invariant("create mutation return changed its selected body"));}}match(original,recover){
            (None,false)=>self.mutation.return_read_into(key,&mut self.returned_mutation_factory,effect,reply),
            (None,true)=>self.mutation.recover_return_read_into(key,&mut self.returned_mutation_factory,effect,reply),
            (Some(original),false)=>self.mutation.return_read_original_into(key,&mut self.returned_mutation_factory,original,effect,reply),
            (Some(original),true)=>self.mutation.recover_return_read_original_into(key,&mut self.returned_mutation_factory,original,effect,reply),
        }
    }
    /// 📏️ Quotes the actual retained read failure before source handback resumes.
    pub fn mutation_read_failure_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if self.mutation.read_failure().is_none(){return Err(ValueError::invariant("create mutation read has no retained failure"));}Ok((self.mutation.read_failure_demand()?,1))}
    /// 📤️ Hands the same failure to a caller-owned retirement slot under its own grant.
    pub fn mutation_read_failure_into<'r>(&mut self,output:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.mutation_read_failure_demand()?;self.mutation.take_read_failure_into(output,effect,reply)}
    /// 📏️ Quotes movement of the independently returned factory reference to its owner.
    pub fn mutation_factory_return_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.mutation.has_read()||self.returned_mutation_factory.is_none(){return Err(ValueError::invariant("create mutation factory is not ready to return"));}
        Ok((RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<MutationFactory>>(),depth:1,..Default::default()},1))
    }
    pub fn return_mutation_factory(&mut self,output:&mut Option<MutationFactory>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_boundary();let result=(||{if output.is_some(){return Err(ValueError::invariant("create mutation factory recipient is occupied"));}let(demand,work)=self.mutation_factory_return_demand()?;if effect.work_source_turn().is_none(){return Err(ValueError::invariant("create mutation factory return requires original Work"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(work)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"create mutation factory return exceeded Work"));}*output=self.returned_mutation_factory.take();Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same original mutation factory return")}
    }
    pub fn snapshot_projection_demand(&self)->Result<(RetirementDemand,u64),ValueError> {
        let source=self.snapshot.original()?;projection_demand(source,&self.snapshot_projection)
    }
    pub fn project_snapshot_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> {
        project_snapshot_from(self.snapshot.original()?,&mut self.snapshot_projection,effect,reply)
    }
    pub fn mutation_projection_demand(&self)->Result<(RetirementDemand,u64),ValueError> {
        let source=self.mutation.borrow(self.mutation.key())?;projection_demand(source,&self.mutation_projection)
    }
    pub fn project_mutation_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> {
        project_mutation_from(self.mutation.borrow(self.mutation.key())?,&mut self.mutation_projection,effect,reply)
    }
    pub fn loans(&self)->Result<(RetainedCloneRef<'_,Puzzle2dSnapshot>,RetainedCloneRef<'_,CreateNode>),ValueError> {Ok((self.snapshot_projection.borrow()?,self.mutation_projection.borrow()?))}
    pub fn snapshot_projection(&mut self)->&mut RetainedOwnedProjectionAdmission<Puzzle2dSnapshot> {&mut self.snapshot_projection}
    pub fn mutation_projection(&mut self)->&mut RetainedOwnedProjectionAdmission<CreateNode> {&mut self.mutation_projection}
    pub fn mutation_transfer_demand()->(RetirementDemand,u64) {(RetainedOriginalSlot::<Puzzle2dMutation>::transfer_demand(),1)}

    pub fn install_mutation(&mut self,input:&mut Option<Puzzle2dMutation>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome {
        let before=effect.performed_boundary();
        let result=(||{
            if !self.mutation.is_empty() || self.returned_mutation_factory.is_some() || input.is_none() {return Err(ValueError::invariant("create mutation source installation requires its original input"));}
            let (demand,work)=Self::mutation_transfer_demand();
            if effect.work_source_turn().is_none(){return Err(ValueError::invariant("create mutation source requires original Work"));}
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !effect.performed(work)? {return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"create mutation installation exceeded original Work"));}
            let progress=self.mutation.install_original(self.mutation.key(),input,effect.grant())?.ok_or_else(||ValueError::invariant("funded create mutation installation stalled"))?;
            Ok(RetainedCloneStep::Complete(progress))
        })();
        RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same original create mutation installation")}
    }

    pub fn return_mutation(&mut self,output:&mut Option<Puzzle2dMutation>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome {
        let before=effect.performed_boundary();
        let result=(||{
            if self.mutation.is_empty() || self.mutation.has_read() || self.returned_mutation_factory.is_some() || output.is_some(){return Err(ValueError::invariant("create mutation return requires unique original, returned factory and empty output"));}
            let (demand,work)=Self::mutation_transfer_demand();
            if effect.work_source_turn().is_none(){return Err(ValueError::invariant("create mutation return requires original Work"));}
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !effect.performed(work)? {return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"create mutation return exceeded original Work"));}
            let progress=self.mutation.take_original(self.mutation.key(),output,effect.grant())?.ok_or_else(||ValueError::invariant("funded create mutation return stalled"))?;
            Ok(RetainedCloneStep::Complete(progress))
        })();
        RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same original create mutation return")}
    }
    pub fn terminal_is_empty(&self)->bool {self.snapshot_projection.terminal_is_empty()&&self.mutation_projection.terminal_is_empty()&&self.snapshot.terminal_is_empty()&&self.mutation.is_empty()&&self.returned_mutation_factory.is_none()&&self.snapshot_drive.is_empty()}
}

impl Drop for Puzzle2dCreateNodeSources {
    fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"create node source pair retains original owners");}
}

#[cfg(test)]
#[path="🧪️tests.rs"]
mod tests;
