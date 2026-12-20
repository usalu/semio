//! 📸️ Resident original receiving of one CreateNode candidate.

use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use crate::standards::v1::subsets::any::schema::mutations::CreateNode;
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::candidate::{Puzzle2dCreateNodeCandidate,Puzzle2dCreateNodeCandidateCursor};
use crate::Puzzle2dSnapshot;
use semio_framework_value::{OriginalReceivingPrimary,OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value::native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectPhase,NativeReceivingEffectPoll,NativeReceivingFailure};
use semio_framework_value::retained_clone::{OriginalEffectAuthority,OriginalEffectBirthProducer,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,retained_clone_grant_admits};
use std::mem::{ManuallyDrop,size_of};

#[path="♻️output.rs"]
mod output;
pub(crate) use output::CandidateOutputCancel;

type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Answer<'r>=OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Identity=(u64,usize,usize,usize);

#[derive(Clone,Copy,PartialEq,Eq)]
enum Action{Direct,Clone,Take}

pub(crate) struct Call<'turn,'source>{
    snapshot:RetainedCloneRef<'turn,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'turn,CreateNode>,
    body:usize,maximum:u64,source:Option<OriginalSourceTurnIdentity>,original:Option<&'turn mut OriginalRetirementCloseLoan<'source>>,
    output:&'turn mut Option<Puzzle2dCreateNodeCandidate>,action:Action,
}

/// 🧳️ Holds the actual candidate under the original receiving authority.
pub(crate) struct CandidateProducer{cursor:Puzzle2dCreateNodeCandidateCursor}
impl Default for CandidateProducer{fn default()->Self{Self{cursor:Default::default()}}}
impl CandidateProducer{pub(crate) fn cursor_mut(&mut self)->&mut Puzzle2dCreateNodeCandidateCursor{&mut self.cursor}}

impl OriginalEffectProducer for CandidateProducer{
    type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'turn,'source>=Call<'turn,'source> where 'source:'turn;
    fn validate_context<'turn,'source>(&self,call:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{self.cursor.authenticate(call.snapshot,call.mutation)}
    fn source_turn<'turn,'source>(&self,call:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity> where 'source:'turn{call.source}
    fn receive<'r,'turn,'source>(&mut self,call:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Answer<'r>,ValueError> where 'source:'turn{
        match call.action{
            Action::Direct=>Ok(reply.complete(self.cursor.advance(call.snapshot,call.mutation,call.body,effect).map_err(Into::into))),
            Action::Clone=>match call.original.as_deref_mut(){Some(original)=>self.cursor.advance_clone_original_into(call.snapshot,call.mutation,call.body,call.maximum,original,effect,reply),None=>self.cursor.advance_clone_into(call.snapshot,call.mutation,call.body,call.maximum,effect,reply)},
            Action::Take=>{let mut result=None;drop(self.cursor.take_into(call.output,effect,OriginalEffectReply::borrow(&mut result)?)?);Ok(match result{Some(value)=>reply.complete(value.map_err(OriginalRetirementFailure::from)),None=>reply.pending()})},
        }
    }
    fn recover<'r,'turn,'source>(&mut self,call:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Answer<'r>,ValueError> where 'source:'turn{
        match call.action{
            Action::Clone=>match call.original.as_deref_mut(){Some(original)=>self.cursor.recover_advance_clone_original_into(call.snapshot,call.mutation,call.body,call.maximum,original,effect,reply),None=>self.cursor.recover_advance_clone_into(call.snapshot,call.mutation,call.body,call.maximum,effect,reply)},
            Action::Direct|Action::Take=>Err(ValueError::invariant("candidate synchronous action cannot recover an unrecorded reply")),
        }
    }
}

impl OriginalEffectBirthProducer for CandidateProducer{
    type Original<'loan>=OriginalRetirementCloseLoan<'loan>;
    fn requires_original_birth(&self)->bool{self.cursor.advance_requires_original_birth()}
    fn close_original_birth<'turn,'source,'loan>(&mut self,_:&mut Self::Context<'turn,'source>,original:&mut Self::Original<'loan>,grant:RetainedCloneGrant)->OriginalRetirementPoll where 'source:'turn{self.cursor.advance_original_birth_step(original,grant)}
}

#[derive(Clone,Copy)]
struct Selection{action:Action,demand:RetirementDemand,work:u64,body:usize,maximum:u64,snapshot:Identity,mutation:Identity,controlled:bool}

/// 📬️ Retains both source identities, the exact selected action and its candidate output.
pub(crate) struct CandidateReceiving{
    authority:ManuallyDrop<Option<OriginalEffectAuthority<CandidateProducer>>>,frame:NativeReceivingEffect<OriginalRetirementFailure>,
    selected:Option<Selection>,birth:Option<Selection>,output:ManuallyDrop<Option<Puzzle2dCreateNodeCandidate>>,last_work:u64,cancel_requested:bool,
}
impl Default for CandidateReceiving{fn default()->Self{Self{authority:ManuallyDrop::new(Some(OriginalEffectAuthority::new(CandidateProducer::default()))),frame:Default::default(),selected:None,birth:None,output:ManuallyDrop::new(None),last_work:0,cancel_requested:false}}}

impl CandidateReceiving{
    pub(crate) fn last_work(&self)->u64{self.last_work}
    pub(crate) fn request_cancel(&mut self){self.cancel_requested=true;}
    pub(crate) fn idle(&self)->bool{self.selected.is_none()&&self.birth.is_none()&&self.frame.phase()==NativeReceivingEffectPhase::Empty}
    pub(crate) fn cancellation_needs_output_retirement(&self)->bool{self.cancel_requested&&self.output.is_some()&&self.idle()}
    pub(crate) fn pending_demand(&self)->Option<RetirementDemand>{self.frame.pending_demand().or_else(||self.selected.map(|selection|selection.demand))}
    pub(crate) fn has_pending_recovery(&self)->bool{self.frame.has_pending_recovery()}
    pub(crate) fn has_pending_birth(&self)->bool{self.birth.is_some()}
    pub(crate) fn pending_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{self.frame.pending_recovery().map(semio_framework_value::native_decoding::construction::NativeRecoveryLoan::Retirement)}
    pub(crate) fn finish_receiving_recovery(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{control.finish_retirement_receiving(&mut self.frame)}

    /// 📏️ Quotes the paid handoff of the candidate into an empty caller-owned slot.
    pub(crate) fn output_transfer_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.selected.is_some()||self.birth.is_some()||self.frame.phase()!=NativeReceivingEffectPhase::Empty||self.output.is_none(){return Err(ValueError::invariant("candidate receiving output is not available"));}
        Ok((RetirementDemand{copy_bytes:2*size_of::<Option<Puzzle2dCreateNodeCandidate>>(),depth:1,..Default::default()},1))
    }
    pub(crate) fn transfer_output(&mut self,output:&mut Option<Puzzle2dCreateNodeCandidate>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_boundary();let result=(||{if self.cancel_requested{return Err(ValueError::invariant("cancelled candidate requires its cancellation owner"));}if output.is_some(){return Err(ValueError::invariant("candidate output recipient is occupied"));}let(demand,work)=self.output_transfer_demand()?;if effect.work_source_turn().is_none(){return Err(ValueError::invariant("candidate output requires original Work"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(work)?{return Err(ValueError::invariant("candidate output exceeded original Work"));}*output=self.output.take();Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("candidate output retains original Work")}
    }
    /// ♻️ Moves the settled result into the actual cancellation owner only after recovery.
    pub(crate) fn cancel_output_demand(&self,output:&CandidateOutputCancel)->Result<(RetirementDemand,u64),ValueError>{if !self.cancellation_needs_output_retirement(){return Err(ValueError::invariant("candidate cancellation output is not ready"));}output.admit_demand()}
    pub(crate) fn cancel_output_into(&mut self,output:&mut CandidateOutputCancel,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{if !self.cancellation_needs_output_retirement(){return RetainedWorkOutcome{result:Err(ValueError::invariant("candidate cancellation output is not ready")),work:0};}output.admit(&mut self.output,effect)}
    pub(crate) fn producer_transfer_demand()->Result<RetirementDemand,ValueError>{OriginalEffectAuthority::<CandidateProducer>::producer_transfer_demand()}
    pub(crate) fn transfer_producer(&mut self,snapshot:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,output:&mut Option<CandidateProducer>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
        if self.selected.is_some()||self.birth.is_some()||self.frame.phase()!=NativeReceivingEffectPhase::Empty||self.output.is_some(){return RetainedWorkOutcome{result:Err(ValueError::invariant("candidate receiver still owns an action or output")),work:0};}
        let context=Call{snapshot,mutation,body:0,maximum:0,source:effect.work_source_turn(),original:None,output:&mut self.output,action:Action::Direct};OriginalEffectAuthority::<CandidateProducer>::transfer_producer(&mut self.authority,&context,output,effect)
    }

    pub(crate) fn advance(&mut self,snapshot:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64,grant:RetainedCloneGrant,control:&mut NativeDecodeControl<'_>)->Result<RetainedCloneStep,NativeReceivingFailure>{
        self.last_work=0;
        if self.selected.is_none()&&self.birth.is_none()&&self.cancel_requested{return Ok(RetainedCloneStep::Progress(Default::default()));}
        if self.selected.is_none()&&self.birth.is_none()&&self.output.is_some(){return Ok(RetainedCloneStep::Complete(Default::default()));}
        let authority=self.authority.as_mut().ok_or_else(||ValueError::invariant("candidate producer is absent"))?;
        if self.birth.is_some()||(self.selected.is_none()&&authority.inspect(|p|p.cursor.advance_requires_original_birth())){
            let birth=match self.birth{Some(birth)=>{if birth.snapshot!=snapshot.reference_identity()||birth.mutation!=mutation.reference_identity()||birth.body!=body||birth.maximum!=maximum{return Err(ValueError::invariant("candidate birth changed its sources or quote").into());}birth},None=>{
                let(demand,work)=authority.inspect(|p|p.cursor.advance_clone_demand(snapshot,mutation,body,maximum))?;if !retained_clone_grant_admits(grant,demand)||work>maximum{return Ok(RetainedCloneStep::Progress(Default::default()));}
                let birth=Selection{action:Action::Clone,demand,work,body,maximum,snapshot:snapshot.reference_identity(),mutation:mutation.reference_identity(),controlled:true};self.birth=Some(birth);birth
            }};
            if !retained_clone_grant_admits(grant,birth.demand){return Ok(RetainedCloneStep::Progress(Default::default()));}
            let actual=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:birth.demand.copy_bytes,maximum_capacity_bytes:birth.demand.capacity_bytes,maximum_release_bytes:birth.demand.release_bytes,maximum_depth:birth.demand.depth};
            let poll=control.with_retirement(actual,|funding|funding.with_original_close(|original|{let source=original.original_work().binding_identity()?.source_turn();let mut call=Call{snapshot,mutation,body:birth.body,maximum:birth.maximum,source,original:None,output:&mut self.output,action:Action::Clone};original.with_work_limit(birth.work,|loan|authority.drive_original_birth(&mut call,loan,actual))?}))?;
            return match poll{RetainedWorkPoll::Pending{work}=>{let performed=u64::try_from(work).map_err(|_|ValueError::invariant("candidate birth Work overflow"))?;self.birth.as_mut().expect("candidate birth retained").work=birth.work.checked_sub(performed).ok_or_else(||ValueError::invariant("candidate birth exceeded Work"))?;self.last_work=performed;Ok(RetainedCloneStep::Progress(Default::default()))},RetainedWorkPoll::Complete(turn)=>{self.birth=None;self.last_work=u64::try_from(turn.work).unwrap_or(u64::MAX);turn.result.map_err(NativeReceivingFailure::from)}};
        }
        let selected=match self.selected{Some(selected)=>{if selected.snapshot!=snapshot.reference_identity()||selected.mutation!=mutation.reference_identity()||selected.body!=body||selected.maximum!=maximum{return Err(ValueError::invariant("candidate recovery changed its sources or quote").into());}selected},None=>{
            let(action,demand,work,controlled)=authority.inspect(|p|{
                if let Ok((d,w))=p.cursor.take_demand(){return Ok((Action::Take,d,w,false));}
                if matches!(p.cursor.phase,2..=7){let(d,w)=p.cursor.advance_clone_demand(snapshot,mutation,body,maximum)?;return Ok((Action::Clone,d,w,p.cursor.advance_requires_original_control()));}
                let(d,w)=p.cursor.advance_demand(snapshot,mutation,body,maximum)?;Ok::<_,ValueError>((Action::Direct,d,w,false))
            })?;
            if !retained_clone_grant_admits(grant,demand)||work>maximum{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let selected=Selection{action,demand,work,body,maximum,snapshot:snapshot.reference_identity(),mutation:mutation.reference_identity(),controlled};self.selected=Some(selected);selected
        }};
        if !retained_clone_grant_admits(grant,selected.demand){return Ok(RetainedCloneStep::Progress(Default::default()));}
        let poll=control.receive_original_effect(selected.demand,selected.work,&mut self.frame,authority,|control,effect,authority,action|{
            if selected.controlled{control.with_retirement(effect.grant(),|funding|funding.with_original_close(|original|{let source=effect.work_source_turn();let mut call=Call{snapshot,mutation,body:selected.body,maximum:selected.maximum,source,original:Some(original),output:&mut self.output,action:selected.action};authority.drive(&mut call,effect,action)}))}
            else{let mut call=Call{snapshot,mutation,body:selected.body,maximum:selected.maximum,source:effect.work_source_turn(),original:None,output:&mut self.output,action:selected.action};authority.drive(&mut call,effect,action)}
        })?;
        match poll{NativeReceivingEffectPoll::Pending{work}=>{self.last_work=u64::try_from(work).unwrap_or(u64::MAX);Ok(RetainedCloneStep::Progress(Default::default()))},NativeReceivingEffectPoll::Complete(turn)=>{self.last_work=u64::try_from(turn.work).unwrap_or(u64::MAX);self.selected=None;turn.result.map(|step|if selected.action==Action::Take{step}else{RetainedCloneStep::Progress(step.progress())}).map_err(NativeReceivingFailure::from)}}
    }
}

impl Drop for CandidateReceiving{fn drop(&mut self){let empty=self.authority.is_none()&&self.output.is_none()&&self.selected.is_none()&&self.birth.is_none()&&self.frame.phase()==NativeReceivingEffectPhase::Empty;assert!(std::thread::panicking()||empty,"candidate receiving abandoned original ownership");if empty{unsafe{ManuallyDrop::drop(&mut self.authority);ManuallyDrop::drop(&mut self.output);}}}}

#[cfg(test)]
#[path="🧪️tests.rs"]
mod tests;
