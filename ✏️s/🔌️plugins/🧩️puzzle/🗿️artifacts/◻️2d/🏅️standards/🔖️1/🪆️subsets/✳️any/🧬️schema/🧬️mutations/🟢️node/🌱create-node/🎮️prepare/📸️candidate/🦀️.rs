//! 📸️ Copies native snapshot and borrowed node ownership before bounded ordered placement.

use crate::standards::v1::subsets::any::schema::lookup::borrowed::BorrowedIdentity;
use crate::standards::v1::subsets::any::schema::preparation::native_preparation_child::{cursor_advance, cursor_retire, cursor_take, edit_progress, pay};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, RetirementPollExit};
use crate::standards::v1::subsets::any::schema::preparation::native_preparation_child::Puzzle2dCloseAxis;
use super::{Puzzle2dCreateNodeDisposition, Puzzle2dCreateNodePlan, Puzzle2dCreateNodePreparationCursor, Puzzle2dCreateNodePreparationStep};
use crate::standards::v1::subsets::any::schema::mutations::CreateNode;
use crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
use crate::standards::v1::subsets::any::schema::records::Puzzle2dNode;
use semio_framework_value::{ValueError, retained_clone::{RetainedCloneClose, RetainedFieldCursor, RetainedCloneCursor, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}};
use semio_framework_value_persistent::list::PagedListEditCursor;
use std::{mem::{ManuallyDrop, size_of}, ops::{Deref, DerefMut}};

#[path="📥️resident.rs"]
mod resident;
#[path="♻️cancel.rs"]
mod cancel;

pub struct Puzzle2dCreateNodeCandidate { pub plan: Puzzle2dCreateNodePlan, pub snapshot: Option<Puzzle2dSnapshot> }
pub struct Puzzle2dCreateNodeCandidateCursor { state: ManuallyDrop<Puzzle2dCreateNodeCandidateState> }

enum CloneOwner {
    Snapshot(RetainedFieldCursor<Puzzle2dSnapshot>),
    Node(RetainedFieldCursor<Puzzle2dNode>),
}

impl CloneOwner {
    fn snapshot(&mut self)->Result<&mut RetainedFieldCursor<Puzzle2dSnapshot>,ValueError>{
        match self{Self::Snapshot(cursor)=>Ok(cursor),Self::Node(_)=>Err(refusal("create snapshot clone is absent"))}
    }

    fn node(&mut self)->Result<&mut RetainedFieldCursor<Puzzle2dNode>,ValueError>{
        match self{Self::Node(cursor)=>Ok(cursor),Self::Snapshot(_)=>Err(refusal("create node clone is absent"))}
    }

    fn terminal_is_empty(&self)->bool{
        match self{Self::Snapshot(cursor)=>cursor.terminal_is_empty(),Self::Node(cursor)=>cursor.terminal_is_empty()}
    }

    fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        match self{Self::Snapshot(cursor)=>cursor_retire(cursor,effect),Self::Node(cursor)=>cursor_retire(cursor,effect)}
    }

    fn close_demand(&self,axis:Puzzle2dCloseAxis)->Result<usize,ValueError>{
        match self{Self::Snapshot(cursor)=>axis.retained::<Puzzle2dSnapshot,_>(cursor),Self::Node(cursor)=>axis.retained::<Puzzle2dNode,_>(cursor)}
    }
}

#[doc(hidden)]
pub struct Puzzle2dCreateNodeCandidateState {
    source: BorrowedIdentity,
    mutation: BorrowedIdentity,
    preparation: Puzzle2dCreateNodePreparationCursor,
    clone_owner: CloneOwner,
    plan: Option<Puzzle2dCreateNodePlan>,
    candidate: Option<Puzzle2dSnapshot>,
    pub pending: Option<Puzzle2dNode>,
    insertion: Option<PagedListEditCursor>,
    retirement: RetainedCloneClose,
    route: Option<resident::CandidateRoute>,
    cancel_route: Option<cancel::CancellationRoute>,
    answer: Option<Result<RetainedCloneStep,ValueError>>,
    pub phase: u8,
    closing: bool,
}

impl Deref for Puzzle2dCreateNodeCandidateCursor { type Target = Puzzle2dCreateNodeCandidateState; fn deref(&self) -> &Self::Target { &self.state } }
impl DerefMut for Puzzle2dCreateNodeCandidateCursor { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.state } }

impl Default for Puzzle2dCreateNodeCandidateCursor {
    fn default() -> Self { Self { state: ManuallyDrop::new(Puzzle2dCreateNodeCandidateState { source: Default::default(), mutation: Default::default(), preparation: Default::default(), clone_owner: CloneOwner::Snapshot(Default::default()), plan: None, candidate: None, pending: None, insertion: None, retirement: Default::default(), route:None, cancel_route:None, answer:None, phase: 0, closing: false }) } }
}

impl Puzzle2dCreateNodeCandidateCursor {
    /// 🪪️ Checks both actual retained sources without interpreting either payload.
    pub fn authenticate(&self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>)->Result<(),ValueError>{self.source.check(source)?;self.mutation.check(mutation)?;Ok(())}
    pub fn advance(&mut self, source: RetainedCloneRef<'_, Puzzle2dSnapshot>, mutation: RetainedCloneRef<'_, CreateNode>, body:usize,effect:&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant=effect.grant();
        if self.closing || self.phase == 13 || self.route.is_some() { return Err(refusal("create candidate is closing, spent or awaiting recovery")); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if let Some(progress)=self.source.bind(source,effect)?{return Ok(RetainedCloneStep::Progress(progress))}
        if let Some(progress)=self.mutation.bind(mutation,effect)?{return Ok(RetainedCloneStep::Progress(progress))}
        match self.phase {
            0 => {
                let step = self.preparation.advance(source, mutation, effect)?;
                let progress = match step { Puzzle2dCreateNodePreparationStep::Pending(progress) => progress, Puzzle2dCreateNodePreparationStep::Complete { plan, progress } => { self.plan = self.preparation.take(); self.preparation.begin_close(); self.phase = 1; if self.plan != Some(plan) { return Err(refusal("create candidate lost its scalar plan")); } progress } };
                Ok(RetainedCloneStep::Progress(progress))
            }
            1 => match self.preparation_close_step(effect) {
                semio_framework_value::RetainedWorkPoll::Pending{..}=>Err(refusal("create preparation closure requires original pending recovery")),
                semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error()),
            }
            2 => {
                let step = cursor_advance(self.clone_owner.snapshot()?,source,body,effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 3; }
                Ok(RetainedCloneStep::Progress(step.progress()))
            }
            3 => {
                let state=&mut *self.state;
                let step=cursor_take(state.clone_owner.snapshot()?,&mut state.candidate,effect)?;
                if state.candidate.is_some(){state.phase=4;}
                Ok(close_progress(step))
            }
            4 => {
                let step=self.clone_owner.close(effect)?;
                if self.clone_owner.terminal_is_empty() { self.phase = 14; }
                Ok(close_progress(step))
            }
            14 => {
                let bytes=size_of::<CloneOwner>();
                if grant.maximum_copy_bytes<bytes||!pay(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                self.clone_owner=CloneOwner::Node(Default::default());
                self.phase=5;
                Ok(payload_progress(bytes))
            }
            5 => {
                let step = cursor_advance(self.clone_owner.node()?,mutation.project(1, |payload| &payload.node),body,effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 6; }
                Ok(RetainedCloneStep::Progress(step.progress()))
            }
            6 => {
                let state=&mut *self.state;
                let step=cursor_take(state.clone_owner.node()?,&mut state.pending,effect)?;
                if state.pending.is_some(){state.phase=7;}
                Ok(close_progress(step))
            }
            7 => {
                let step=self.clone_owner.close(effect)?;
                if self.clone_owner.terminal_is_empty() { self.phase = 8; }
                Ok(close_progress(step))
            }
            8 => {
                let bytes=size_of::<Option<PagedListEditCursor>>();
                if grant.maximum_copy_bytes < bytes||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let position = self.plan.and_then(|plan| plan.position).ok_or_else(|| refusal("create candidate has no admitted insertion position"))?;
                let length = self.candidate.as_ref().ok_or_else(|| refusal("create candidate lost its snapshot"))?.nodes.len();
                self.insertion = Some(PagedListEditCursor::insert(position, length));self.phase = 9;
                Ok(payload_progress(bytes))
            }
            9 => match self.insertion_step(effect) {
                semio_framework_value::RetainedWorkPoll::Pending{..}=>Err(refusal("create insertion requires original pending recovery")),
                semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result,
            }
            10 => { let bytes=size_of::<Option<PagedListEditCursor>>();if grant.maximum_copy_bytes<bytes||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); } self.insertion = None;self.phase = 11;Ok(payload_progress(bytes)) }
            11 => {
                if grant.maximum_copy_bytes < size_of::<u8>()||!pay(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.phase = 12;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), retained_capacity_bytes: 0, released_bytes: 0 }))
            }
            12 => Ok(RetainedCloneStep::Complete(Default::default())),
            _ => Err(refusal("create candidate has an unknown ownership phase")),
        }
    }

    pub fn preparation_close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
        use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};
        if self.closing||self.phase!=1{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(refusal("create preparation closure is not selected").into()),work:0});}
        if !self.preparation.terminal_is_empty(){return self.preparation.close_step(effect).map(close_progress);}
        let before=effect.performed_boundary();
        let result:Result<RetainedCloneStep,ValueError>=(||{let bytes=size_of::<u8>();if effect.grant().maximum_items==0||effect.grant().maximum_depth==0||effect.grant().maximum_copy_bytes<bytes||!pay(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()));}self.phase=if self.plan.is_some_and(|plan|plan.disposition==Puzzle2dCreateNodeDisposition::Changed){2}else{11};Ok(payload_progress(bytes))})();
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_since(before).expect("same original preparation close receipt")})
    }

    pub fn insertion_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkPoll<RetainedCloneStep,ValueError>{
        use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};
        use semio_framework_value_persistent::list::PagedListEditOutcome;
        if self.closing || self.phase!=9 {return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(refusal("create insertion is not selected")),work:0});}
        let state=&mut *self.state;
        let Some(candidate)=state.candidate.as_mut() else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(refusal("create insertion lost its snapshot")),work:0})};
        let Some(insertion)=state.insertion.as_mut() else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(refusal("create insertion lost its ordered cursor")),work:0})};
        insertion.step(&mut candidate.nodes,&mut state.pending,effect).map(|outcome|match outcome{
            PagedListEditOutcome::Denied=>RetainedCloneStep::Progress(Default::default()),
            PagedListEditOutcome::Ready(step)=>{if step.complete{state.phase=10;}RetainedCloneStep::Progress(edit_progress(step))},
        }).map_err(insertion_failure)
    }

    /// 🌱️ Reports whether the selected clone close needs its original allocation birth.
    pub fn advance_requires_original_birth(&self)->bool{
        match (&self.clone_owner,self.phase){
            (CloneOwner::Snapshot(cursor),4)=>cursor.close_started()&&cursor.requires_original_birth(),
            (CloneOwner::Node(cursor),7)=>cursor.close_started()&&cursor.requires_original_birth(),
            _=>false,
        }
    }

    /// 🔐️ Reports whether the selected clone close needs its original retirement loan.
    pub fn advance_requires_original_control(&self)->bool{
        match (&self.clone_owner,self.phase){
            (CloneOwner::Snapshot(cursor),4)=>cursor.close_started()&&cursor.requires_original_control(),
            (CloneOwner::Node(cursor),7)=>cursor.close_started()&&cursor.requires_original_control(),
            _=>false,
        }
    }

    /// 🪴️ Drives the selected clone birth using its authenticated original loan.
    pub fn advance_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->OriginalRetirementPoll{
        if self.closing||self.route.is_some()||!self.advance_requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(refusal("create candidate has no selected original clone birth").into()),work:0});}
        let phase=self.phase;
        match (&mut self.clone_owner,phase){
            (CloneOwner::Snapshot(cursor),4)=>cursor.close_original_birth_step(original,grant),
            (CloneOwner::Node(cursor),7)=>cursor.close_original_birth_step(original,grant),
            _=>unreachable!(),
        }
    }

    pub fn take_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing||self.phase!=12||self.plan.is_none(){return Err(refusal("create candidate is not ready to transfer"));}
        Ok((RetirementDemand{copy_bytes:size_of::<Option<Puzzle2dCreateNodePlan>>()+size_of::<Option<Puzzle2dSnapshot>>()+size_of::<Puzzle2dCreateNodeCandidate>()+size_of::<Option<Puzzle2dCreateNodeCandidate>>()+size_of::<u8>(),depth:1,..Default::default()},1))
    }
    pub fn take_into<'r>(&mut self,output:&mut Option<Puzzle2dCreateNodeCandidate>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        let result=(||{
            if output.is_some(){return Err(refusal("create candidate recipient is occupied"));}
            let (demand,work)=self.take_demand()?;
            if effect.work_source_turn().is_none(){return Err(refusal("create candidate transfer requires original Work"));}
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !pay(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let plan=self.plan.take().expect("funded candidate plan");let snapshot=self.candidate.take();self.phase=13;
            *output=Some(Puzzle2dCreateNodeCandidate{plan,snapshot});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();Ok(reply.complete(result))
    }
    pub fn begin_close(&mut self) -> bool { if self.route.is_some()||self.answer.is_some(){return false;}self.closing = true;self.preparation.begin_close();true }

    pub fn advance_demand(&self,source:RetainedCloneRef<'_,Puzzle2dSnapshot>,mutation:RetainedCloneRef<'_,CreateNode>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        use crate::standards::v1::subsets::any::schema::preparation::native_preparation_child::{cursor_retire_demand,edit_fault};
        if self.closing || self.phase==13 || self.route.is_some() {return Err(refusal("create candidate is closing, spent or awaiting recovery"));}
        let source_bound=self.source.check(source)?;let mutation_bound=self.mutation.check(mutation)?;
        if !source_bound {return Ok((self.source.bind_demand(),1));}
        if !mutation_bound {return Ok((self.mutation.bind_demand(),1));}
        let fixed=|bytes| (RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},1);
        match (&self.clone_owner,self.phase){
            (_,0)=>self.preparation.advance_demand(source,mutation),
            (_,1) if self.preparation.terminal_is_empty()=>Ok(fixed(size_of::<u8>())),
            (_,1)=>Ok((RetirementDemand{copy_bytes:self.preparation.next_close_copy_byte_demand()?,capacity_bytes:self.preparation.next_close_capacity_byte_demand(body)?,release_bytes:self.preparation.next_close_release_byte_demand()?,depth:self.preparation.next_close_depth_demand()?},1)),
            (CloneOwner::Snapshot(cursor),2)=>{let selected=cursor.advance_selection(source,body,maximum)?;Ok((selected.demand(),selected.work()))},
            (CloneOwner::Snapshot(cursor),3)=>Ok((cursor.take_demand()?,cursor.take_work_demand()?)),
            (CloneOwner::Snapshot(cursor),4)=>Ok((cursor_retire_demand::<Puzzle2dSnapshot,_>(cursor,body)?,if cursor.terminal_is_empty(){0}else if cursor.close_started(){cursor.close_work_demand(body)?}else{cursor.begin_close_work_demand()?})),
            (_,14)=>Ok(fixed(size_of::<CloneOwner>())),
            (CloneOwner::Node(cursor),5)=>{let selected=cursor.advance_selection(mutation.project(1,|payload|&payload.node),body,maximum)?;Ok((selected.demand(),selected.work()))},
            (CloneOwner::Node(cursor),6)=>Ok((cursor.take_demand()?,cursor.take_work_demand()?)),
            (CloneOwner::Node(cursor),7)=>Ok((cursor_retire_demand::<Puzzle2dNode,_>(cursor,body)?,if cursor.terminal_is_empty(){0}else if cursor.close_started(){cursor.close_work_demand(body)?}else{cursor.begin_close_work_demand()?})),
            (_,8|10)=>Ok(fixed(size_of::<Option<PagedListEditCursor>>())),
            (_,9)=>{let candidate=self.candidate.as_ref().ok_or_else(||refusal("create candidate lost its snapshot"))?;let insertion=self.insertion.as_ref().ok_or_else(||refusal("create candidate lost its insertion cursor"))?;Ok((insertion.step_demand(&candidate.nodes,&self.pending).map_err(edit_fault)?,insertion.step_work_demand(&candidate.nodes,&self.pending).map_err(edit_fault)?))},
            (_,11)=>Ok(fixed(size_of::<u8>())),
            (_,12)=>Ok((RetirementDemand{depth:1,..Default::default()},0)),
            _=>Err(refusal("create candidate has an unknown ownership phase")),
        }
    }

    fn close_demand(&self,axis:Puzzle2dCloseAxis)->Result<usize,ValueError>{
        if !self.preparation.terminal_is_empty(){return match axis {Puzzle2dCloseAxis::Copy=>self.preparation.next_close_copy_byte_demand(),Puzzle2dCloseAxis::Capacity(body)=>self.preparation.next_close_capacity_byte_demand(body),Puzzle2dCloseAxis::Release=>self.preparation.next_close_release_byte_demand(),Puzzle2dCloseAxis::Depth=>self.preparation.next_close_depth_demand()}}
        if !self.clone_owner.terminal_is_empty(){return self.clone_owner.close_demand(axis)}
        if self.pending.is_some(){return axis.owned::<Puzzle2dNode>(&self.retirement,true)}
        if self.candidate.is_some()||!self.retirement.is_empty(){return axis.owned::<Puzzle2dSnapshot>(&self.retirement,self.candidate.is_some())}
        if self.insertion.is_some(){return axis.inline::<Option<PagedListEditCursor>>()}
        if self.plan.is_some(){return axis.inline::<Option<Puzzle2dCreateNodePlan>>()}
        Ok(axis.select(if self.source.is_empty(){self.mutation.close_demand()}else{self.source.close_demand()}))
    }

    pub fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{self.close_demand(Puzzle2dCloseAxis::Copy)}
    pub fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{self.close_demand(Puzzle2dCloseAxis::Capacity(body))}
    pub fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{self.close_demand(Puzzle2dCloseAxis::Release)}
    pub fn next_close_depth_demand(&self)->Result<usize,ValueError>{self.close_demand(Puzzle2dCloseAxis::Depth)}

    pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let result=self.close_stepped(effect);RetirementPollExit::settle(effect,result)}
    fn close_stepped(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
        let grant=effect.grant();
        if !self.closing || self.cancel_route.is_some() { return Err(refusal("create candidate closure was not started or awaits recovery").into()); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !self.preparation.terminal_is_empty() { return RetirementPollExit::resume(self.preparation.close_step(effect)).map(close_progress); }
        if !self.clone_owner.terminal_is_empty() { return Ok(close_progress(self.clone_owner.close(effect)?)); }
        let state=&mut *self.state;
        if !state.retirement.is_empty(){return RetirementPollExit::resume(state.retirement.step_granted(grant.maximum_copy_bytes,effect)).map(close_progress);}
        if state.pending.is_some()||state.candidate.is_some() {
            let turn=if state.pending.is_some(){state.retirement.begin_granted(&mut state.pending,effect)}
                else{state.retirement.begin_granted(&mut state.candidate,effect)};
            return Ok(RetainedCloneStep::Progress(turn.result?.map(|step|step.progress()).unwrap_or_default()));
        }
        if self.insertion.is_some() { let bytes=size_of::<Option<PagedListEditCursor>>();if grant.maximum_copy_bytes<bytes||!pay(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()));}self.insertion=None;return Ok(payload_progress(bytes)); }
        if self.plan.is_some() { let bytes=size_of::<Option<Puzzle2dCreateNodePlan>>();if grant.maximum_copy_bytes<bytes||!pay(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()));}self.plan=None;return Ok(payload_progress(bytes)); }
        let progress=if self.source.is_empty(){self.mutation.close(effect)?}else{self.source.close(effect)?};
        Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
    }

    pub fn terminal_is_empty(&self) -> bool { self.closing && self.route.is_none() && self.cancel_route.is_none() && self.answer.is_none() && self.preparation.terminal_is_empty() && self.clone_owner.terminal_is_empty() && self.plan.is_none() && self.candidate.is_none() && self.pending.is_none() && self.insertion.is_none() && self.retirement.is_empty() && self.source.is_empty() && self.mutation.is_empty() }
}

impl Drop for Puzzle2dCreateNodeCandidateCursor { fn drop(&mut self) { let empty = self.terminal_is_empty();assert!(std::thread::panicking() || empty, "create candidate abandoned before controlled closure");if empty { unsafe { ManuallyDrop::drop(&mut self.state); } } } }

fn insertion_failure(failure:semio_framework_value_persistent::list::PagedListEditFailure)->ValueError {
    use semio_framework_value_persistent::list::{PagedListEditFailure,PagedListError};
    match failure {
        PagedListEditFailure::Edit(error)=>ValueError::from(error),
        PagedListEditFailure::Work(error)=>error,
        PagedListEditFailure::Allocation{error,copied_bytes}=>ValueError::from(PagedListError{kind:error.kind,reason:error.reason}).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0||error.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,released_bytes:0}),
    }
}

fn payload_progress(bytes: usize) -> RetainedCloneStep { RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: 0, released_bytes: 0 }) }
fn close_progress(step: RetainedCloneStep) -> RetainedCloneStep { RetainedCloneStep::Progress(step.progress()) }
fn refusal(message: &'static str) -> ValueError { ValueError::invariant(message) }



#[cfg(test)]
#[path="🧪️failure.rs"]
mod failure_tests;
