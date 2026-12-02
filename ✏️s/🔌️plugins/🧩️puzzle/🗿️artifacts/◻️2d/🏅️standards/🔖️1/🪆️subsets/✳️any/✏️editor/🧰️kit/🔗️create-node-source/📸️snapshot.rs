//! 📸️ Drives the actual snapshot Source projection and unique handback in resident slots.

use super::*;
use semio_framework_value::retained_clone::{OriginalEffectAction,OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalSourceMode,OriginalWorkBindingIdentity,admit_retained_clone_progress};
use std::mem::size_of;

type LoanIdentity=(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>,OriginalWorkBindingIdentity);
type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Complete<'r>=OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Route{invocation:OriginalEffectInvocationIdentity,mode:OriginalSourceMode,body:usize,grant:RetainedCloneGrant,binding:OriginalWorkBindingIdentity,loan:Option<LoanIdentity>,nested:bool,child:RetirementDemand,demand:RetirementDemand,child_work:u64,work:u64,prefix:usize}

#[derive(Default)]
pub(super) struct SnapshotDrive{route:Option<Route>,inner:Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,answer:Option<Result<RetainedCloneStep,ValueError>>}
impl SnapshotDrive{pub(super) fn is_empty(&self)->bool{self.route.is_none()&&self.inner.is_none()&&self.answer.is_none()}}

impl Puzzle2dCreateNodeSources{
    /// 📥️ Captures the actual caller-owned SnapshotRead into its original Source owner.
    pub fn snapshot_capture_into<'r>(&mut self,input:&mut Option<SnapshotRead<Puzzle2dPlaySnapshot>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if !self.snapshot_drive.is_empty(){return Err(ValueError::invariant("snapshot Source action remains pending"));}self.snapshot.capture_into(input,effect,reply)}
    pub fn snapshot_capture_demand()->(RetirementDemand,u64){(OriginalSourceOwner::<Puzzle2dPlaySnapshot,SnapshotRead<Puzzle2dPlaySnapshot>>::capture_demand(),1)}

    /// 📏️ Quotes the selected original Source action and its resident nested projection route.
    pub fn snapshot_source_demand(&self,mode:OriginalSourceMode,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        if mode==OriginalSourceMode::Unique&&!self.snapshot_projection.terminal_is_empty(){return Err(ValueError::invariant("snapshot projection is still retained"));}
        if let Some(route)=self.snapshot_drive.route{if route.mode!=mode||route.body!=body{return Err(ValueError::invariant("snapshot Source pending selection changed"));}return Ok(Some((route.demand,route.work)));}
        let Some(child)=self.snapshot.demand(mode,body)? else{return Ok(None)};let nested=self.snapshot.projection_drive_required_for(mode)?;
        let prefix=2*size_of::<Option<Route>>() + if nested{2*size_of::<Option<OriginalEffectAction<RetainedCloneStep,ValueError>>>()+2*size_of::<Option<Result<RetainedCloneStep,ValueError>>>()}else{0};
        let mut demand=child;demand.copy_bytes=demand.copy_bytes.checked_add(prefix).ok_or_else(||ValueError::invariant("snapshot Source route copy overflow"))?;demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::invariant("snapshot Source route depth overflow"))?;
        let work=self.snapshot.work_demand(mode,body)?.checked_add(1).ok_or_else(||ValueError::invariant("snapshot Source route Work overflow"))?;Ok(Some((demand,work)))
    }
    pub fn snapshot_source_pending(&self)->bool{self.snapshot_drive.route.is_some()}
    pub fn snapshot_source_requires_original_birth(&self,mode:OriginalSourceMode)->bool{mode==OriginalSourceMode::Unique&&self.snapshot_projection.terminal_is_empty()&&self.snapshot_drive.route.is_none()&&self.snapshot.requires_original_birth()}
    pub fn snapshot_source_requires_original_control(&self,mode:OriginalSourceMode)->bool{self.snapshot_drive.route.map_or_else(||mode==OriginalSourceMode::Unique&&self.snapshot.requires_original_control(),|route|route.mode==mode&&route.loan.is_some())}
    /// 🌱️ Continues the selected source-handback birth with its actual original loan.
    pub fn snapshot_source_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if !self.snapshot_source_requires_original_birth(OriginalSourceMode::Unique){return semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("snapshot Source has no selected original birth").into()),work:0});}self.snapshot.original_birth_step(original,grant)
    }

    /// 📬️ Starts or recovers the exact selected Source/projection action.
    pub fn snapshot_source_into<'r>(&mut self,mode:OriginalSourceMode,body:usize,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Complete<'r>,ValueError>{
        if mode==OriginalSourceMode::Unique&&!self.snapshot_projection.terminal_is_empty(){return Err(ValueError::invariant("snapshot projection is still retained"));}
        let invocation=effect.invocation().ok_or_else(||ValueError::invariant("snapshot Source requires original invocation"))?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}{return Err(ValueError::invariant("snapshot Source callback mode changed"));}
        let invocation=invocation.identity();
        let loan=match original.as_deref_mut(){Some(loan)=>{let binding=loan.original_work().binding_identity()?;if !binding.matches_effect(effect){return Err(ValueError::invariant("snapshot Source loan changed Work"));}Some((loan.ledger_identity(),loan.retirement_recipient_identity(),binding))},None=>None};
        let route=if let Some(route)=self.snapshot_drive.route{
            if !recover||route.invocation!=invocation||route.mode!=mode||route.body!=body||route.grant!=effect.grant()||route.binding!=OriginalWorkBindingIdentity::from_effect(effect)||route.loan!=loan{return Err(ValueError::invariant("snapshot Source recovery changed its selected action"));}route
        }else{
            if recover||!self.snapshot_drive.is_empty(){return Err(ValueError::invariant("snapshot Source has no matching pending action"));}
            if self.snapshot_source_requires_original_birth(mode){return Err(ValueError::invariant("snapshot Source requires its original birth"));}
            if self.snapshot_source_requires_original_control(mode)!=loan.is_some(){return Err(ValueError::invariant("snapshot Source has the wrong original loan"));}
            let Some((demand,work))=self.snapshot_source_demand(mode,body)? else{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))};
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
            let nested=self.snapshot.projection_drive_required_for(mode)?;let prefix=2*size_of::<Option<Route>>() + if nested{2*size_of::<Option<OriginalEffectAction<RetainedCloneStep,ValueError>>>()+2*size_of::<Option<Result<RetainedCloneStep,ValueError>>>()}else{0};let mut child=demand;child.copy_bytes-=prefix;child.depth-=1;
            if !effect.performed(1)?{return Err(ValueError::invariant("snapshot Source route exceeded Work"));}
            Route{invocation,mode,body,grant:effect.grant(),binding:OriginalWorkBindingIdentity::from_effect(effect),loan,nested,child,demand,child_work:work-1,work,prefix}
        };
        let drive=&mut self.snapshot_drive;let mut scope=reply.scope_mapped(&mut drive.route,route,move |result|{
            let child=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};let violation=match &result{Ok(_)=>admit_retained_clone_progress(grant,child,"snapshot Source child").err(),Err(_)=>None};let mut progress=child.checked_add(RetainedCloneProgress{copied_bytes:route.prefix,..Default::default()}).map_err(OriginalRetirementFailure::from)?;progress.copied_items=progress.copied_items.max(1);if let Some(error)=violation{return Err(OriginalRetirementFailure::from(error).with_retained_progress(progress));}result.map(|_|RetainedCloneStep::Progress(progress)).map_err(|error|error.with_retained_progress(progress))
        })?;
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:route.child.copy_bytes,maximum_capacity_bytes:route.child.capacity_bytes,maximum_release_bytes:route.child.release_bytes,maximum_depth:route.child.depth};let remaining=effect.remaining_work_units()?;let mut child=effect.reborrow(grant,route.child_work.min(remaining))?;
        if route.nested{
            let frame=self.snapshot.projection_frame(&child)?;
            if drive.answer.is_none(){let mut context=frame.context()?;if !frame.authority()?.drive(&mut context,&mut child,&mut drive.inner)?{return Ok(scope.forwarded());}if !drive.inner.as_mut().ok_or_else(||ValueError::invariant("snapshot projection action is absent"))?.transfer_reply(&mut drive.answer)?{return Ok(scope.forwarded());}}
            if drive.inner.is_some(){frame.authority()?.finish(&mut drive.inner)?;}semio_framework_value::retained_clone::forward_original_value_reply(&mut drive.answer,scope.borrow()?)?;
        }else{
            let token=scope.borrow()?;drop(match(original.as_deref_mut(),recover){(None,false)=>self.snapshot.prepare_into(mode,body,&mut child,token),(None,true)=>self.snapshot.recover_prepare_into(mode,body,&mut child,token),(Some(loan),false)=>self.snapshot.prepare_original_into(mode,body,loan,&mut child,token),(Some(loan),true)=>self.snapshot.recover_prepare_original_into(mode,body,loan,&mut child,token)}?);
        }
        Ok(scope.forwarded())
    }
    /// 📏️ Quotes the actual retained snapshot projection failure before Unique handback.
    pub fn snapshot_source_failure_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.snapshot_drive.is_empty()||self.snapshot.failure().is_none(){return Err(ValueError::invariant("snapshot Source has no settled failure"));}Ok((self.snapshot.failure_demand(),1))}
    /// 📤️ Moves the original failure into its caller-owned retirement slot.
    pub fn snapshot_source_failure_into<'r>(&mut self,output:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.snapshot_source_failure_demand()?;self.snapshot.take_failure_into(output,effect,reply)}

    /// 📤️ Quotes and returns the same SnapshotRead once every Source alias is gone.
    pub fn snapshot_return_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.snapshot_drive.is_empty()||!self.snapshot_projection.terminal_is_empty()||self.snapshot.demand(OriginalSourceMode::Unique,0)?.is_some(){return Err(ValueError::invariant("snapshot Source is not ready to return"));}Ok((self.snapshot.return_demand(),1))}
    pub fn snapshot_return_into<'r>(&mut self,output:&mut Option<SnapshotRead<Puzzle2dPlaySnapshot>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.snapshot_return_demand()?;self.snapshot.return_into(output,effect,reply)}
}
