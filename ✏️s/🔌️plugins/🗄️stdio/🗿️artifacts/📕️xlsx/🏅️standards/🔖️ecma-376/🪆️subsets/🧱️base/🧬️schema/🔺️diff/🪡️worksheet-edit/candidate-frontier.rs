//! 🪴 Paid original child capture and private indexed worksheet preparation.
use super::{capture_receiver::WorksheetCaptureReceiver,candidate_slot::{WorksheetCandidateAllocation,WorksheetCandidateSlot},commit_sources::WorksheetCommitSources,indexed_insertion::WorksheetIndexedEdit,sparse_swap::WorksheetChildrenStorage,swap_transaction::WorksheetSwapTransaction};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedCloneGrant,native_decoding::{NativeReceivingEffectOutcome,OriginalConstructionPostProof},RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectReply,RetainedCloneClose,RetainedOwnedProjectionAdmission,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::{diff::{retained_children_clone::RetainedXmlChildrenClone,retained_children_source::RetainedXmlChildrenSource},snapshot::XmlNode};
use semio_framework_value_edit::{IndexedEditStep,indexed_edit::{Done,Reply}};
use std::mem::{ManuallyDrop,size_of};
const DRAIN_BEGIN:u8=3;
const DRAIN_CURSOR:u8=4;
const DRAIN_ALIAS:u8=5;

fn fault()->ValueError{ValueError::invariant("worksheet candidate frontier is not ready")}
/// 🌱 Selects the exact original worksheet clone-capture prefix action.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetCapturePrefixStage{Source,AliasBirth,AliasAdmission,CloneBirth,CloneAdvance,ReceiverBirth,ReceiverActive}
/// 🧹 Selects the first owned candidate child that must close before its source aliases.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetCandidateCloseStage{Swap,Held,Returned,Retirement,Insertion,CaptureFailure,Receiver,Capture,Allocation,Slot,Alias,Acceptance,Source,Complete}
/// 🧳 Keeps each original capture child and private insertion under its paid owner.
pub struct WorksheetCandidateFrontier{source:Option<RetainedXmlChildrenSource>,alias:Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>,capture:Option<RetainedXmlChildrenClone>,receiver:WorksheetCaptureReceiver,capture_failure:ManuallyDrop<Option<NativeReceivingEffectOutcome<ValueError>>>,capture_accepted:bool,slot:WorksheetCandidateSlot,allocation:Option<WorksheetCandidateAllocation>,insertion:Option<WorksheetIndexedEdit>,swap:Option<WorksheetSwapTransaction>,held:ManuallyDrop<Option<Vec<XmlNode>>>,returned:ManuallyDrop<Option<Box<Option<Vec<XmlNode>>>>>,retirement:RetainedCloneClose,capture_flight:semio_framework_replication_retained::retained::Flight}
super::vacant_seed::vacant_seed! {
    WorksheetCandidateFrontier;
    nested receiver: WorksheetCaptureReceiver = WorksheetCaptureReceiver::default();
    WorksheetCaptureReceiver::seed_template();
    0: source = None,
    1: alias = None,
    2: capture = None,
    3: capture_failure = ManuallyDrop::new(None),
    4: capture_accepted = false,
    5: slot = WorksheetCandidateSlot::new(),
    6: allocation = None,
    7: insertion = None,
    8: swap = None,
    9: held = ManuallyDrop::new(None),
    10: returned = ManuallyDrop::new(None),
    11: retirement = RetainedCloneClose::vacant(),
    12: capture_flight = Default::default(),
}
impl Drop for WorksheetCandidateFrontier{
    fn drop(&mut self){
        let handed_back=self.held.is_none()&&self.returned.is_none()&&self.capture_failure.is_none();
        assert!(handed_back||std::thread::panicking(),"worksheet candidate requires paid retirement of its handed-back payloads");
        if handed_back{unsafe{ManuallyDrop::drop(&mut self.held);ManuallyDrop::drop(&mut self.returned);ManuallyDrop::drop(&mut self.capture_failure);}}
    }
}
impl WorksheetCandidateFrontier{
    /// 📏 Quotes the original parent child-vector witness.
    pub fn source_demand()->RetirementDemand{RetainedXmlChildrenSource::birth_demand()}
    /// 🎟️ Binds the exact admitted commit parent as the clone source.
    pub fn begin_source(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if self.alias.is_some()||self.capture.is_some()||self.insertion.is_some()||!self.receiver.terminal_is_empty()||self.capture_accepted{return RetainedWorkOutcome{result:Err(fault()),work:0}}match sources.borrow(effect){Ok((parent,_))=>RetainedXmlChildrenSource::receive(parent,&mut self.source,effect),Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📏 Quotes the empty native child-vector admission slot.
    pub fn alias_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>>(),depth:1,..Default::default()}}
    /// 🌱 Creates an empty alias slot under the same original source.
    pub fn begin_alias(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.source.is_none()||self.alias.is_some()||self.capture.is_some()||!self.receiver.terminal_is_empty()||self.capture_accepted{return Err(fault())}let demand=Self::alias_birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}sources.borrow(effect)?;self.alias=Some(Default::default());Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📏 Quotes admission of the real original child vector.
    pub fn alias_demand(&self,sources:&WorksheetCommitSources)->Result<RetirementDemand,ValueError>{let(parent,_)=sources.inspect()?;self.source.as_ref().ok_or_else(fault)?.demand(parent,self.alias.as_ref().ok_or_else(fault)?)}
    /// ⛽ Quotes native child-vector alias work.
    pub fn alias_work(&self,sources:&WorksheetCommitSources)->Result<u64,ValueError>{let(parent,_)=sources.inspect()?;self.source.as_ref().ok_or_else(fault)?.work_demand(parent,self.alias.as_ref().ok_or_else(fault)?)}
    /// 📥 Admits the child vector under the original retained projection.
    pub fn admit_alias(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let(parent,_)=sources.borrow(effect)?;let mut answer=None;drop(self.source.as_ref().ok_or_else(fault)?.admit_into(parent,self.alias.as_mut().ok_or_else(fault)?,effect,OriginalEffectReply::borrow(&mut answer)?)?);match answer.ok_or_else(fault)??{RetainedCloneStep::Complete(progress)=>Ok(Some(progress)),RetainedCloneStep::Progress(_)=>Ok(None)}})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📏 Quotes the genuine child-vector clone owner.
    pub fn capture_birth_demand()->RetirementDemand{RetainedXmlChildrenClone::birth_demand()}
    /// ⛽ Quotes original clone-owner birth work.
    pub fn capture_birth_work()->Result<u64,ValueError>{RetainedXmlChildrenClone::birth_work()}
    /// 🎟️ Moves the admitted original vector alias into the native clone cursor.
    pub fn begin_capture(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if !self.receiver.terminal_is_empty()||self.capture_accepted{return RetainedWorkOutcome{result:Err(fault()),work:0}}match sources.borrow(effect){Ok((parent,_))=>RetainedXmlChildrenClone::receive(parent,&mut self.alias,&mut self.capture,effect),Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 🧬 Lends the original clone owner for its native reply, capture and retirement protocols.
    pub fn capture_mut(&mut self)->Option<&mut RetainedXmlChildrenClone>{self.capture.as_mut()}
    /// ♻️ Lends the clone owner for its native terminal release.
    pub fn capture_retirement(&mut self)->&mut Option<RetainedXmlChildrenClone>{&mut self.capture}
    /// 🌱 Moves the ready original clone into its native capture receiver.
    pub fn begin_capture_receiver(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.receiver.begin(sources,&mut self.capture,effect)}
    /// 📥 Lends the native receiving and acknowledgement owner while preserving clone custody.
    pub fn capture_receiver_mut(&mut self)->&mut WorksheetCaptureReceiver{&mut self.receiver}
    /// 📖 Lends the stationary original receiving frontier for admission quotes.
    pub fn capture_receiver(&self)->&WorksheetCaptureReceiver{&self.receiver}
    /// 📦 Takes the exact settled native capture refusal into its paid retirement owner.
    pub fn retain_capture_failure(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            let mut answer=None;
            drop(self.receiver.transfer_semantic_failure(&mut self.capture_failure,effect,OriginalEffectReply::borrow(&mut answer)?)?);
            answer.ok_or_else(fault)?
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📥 Lends the original receiver and its paid refusal destination under the issued Source.
    pub fn capture_refusal_parts<'a>(
        &'a mut self,sources:&WorksheetCommitSources,effect:&RetainedAllocationEffect<'_>,
    )->Result<(&'a mut WorksheetCaptureReceiver,&'a mut Option<NativeReceivingEffectOutcome<ValueError>>),ValueError>{
        sources.borrow(effect)?;
        if self.receiver.original_source().is_none()||effect.work_source_turn()!=self.receiver.original_source(){
            return Err(fault());
        }
        Ok((&mut self.receiver,&mut self.capture_failure))
    }

    /// ✅ Reports paid handback of the authenticated capture and original clone.
    pub fn capture_is_accepted(&self)->bool{self.capture_accepted}
    /// 📤 Returns the original clone and its authenticated completed-capture state.
    pub fn handback_capture_receiver(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.receiver.handback(sources,&mut self.capture,&mut self.capture_accepted,effect)}
    /// 📏 Quotes retirement of the consumed capture completion marker.
    pub fn clear_capture_acceptance_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}
    /// ♻️ Returns the capture completion marker only after its clone has closed.
    pub fn clear_capture_acceptance(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.capture_accepted||self.capture.is_some()||self.insertion.is_some()||!self.receiver.terminal_is_empty(){return Err(fault())}let demand=Self::clear_capture_acceptance_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}sources.borrow(effect)?;self.capture_accepted=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 🧭 Selects the first unfinished source-bound capture prefix owner.
    pub fn capture_prefix_stage(&self)->WorksheetCapturePrefixStage{use WorksheetCapturePrefixStage::*;if !self.receiver.terminal_is_empty(){ReceiverActive}else if let Some(clone)=self.capture.as_ref(){if clone.clone_ready(){ReceiverBirth}else{CloneAdvance}}else if let Some(alias)=self.alias.as_ref(){if alias.terminal_is_empty(){AliasAdmission}else{CloneBirth}}else if self.source.is_some(){AliasBirth}else{Source}}
    /// 📏 Quotes the exact selected native capture prefix frontier.
    pub fn capture_prefix_demand(&self,sources:&WorksheetCommitSources,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{use WorksheetCapturePrefixStage::*;match self.capture_prefix_stage(){Source=>Ok((Self::source_demand(),2)),AliasBirth=>Ok((Self::alias_birth_demand(),1)),AliasAdmission=>Ok((self.alias_demand(sources)?,self.alias_work(sources)?)),CloneBirth=>Ok((Self::capture_birth_demand(),Self::capture_birth_work()?)),CloneAdvance=>{let selection=self.capture.as_ref().ok_or_else(fault)?.selection(body,maximum)?;Ok((selection.demand(),selection.work()))},ReceiverBirth=>Ok((WorksheetCaptureReceiver::birth_demand(),1)),ReceiverActive=>self.receiver.receive_quote().map(|(_,demand,work)|(demand,work))}}
    /// ⏭️ Advances one local prefix action; reply-driven alias and clone actions use their native methods.
    pub fn advance_capture_prefix_local(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{use WorksheetCapturePrefixStage::*;match self.capture_prefix_stage(){Source=>self.begin_source(sources,effect),AliasBirth=>self.begin_alias(sources,effect),CloneBirth=>self.begin_capture(sources,effect),ReceiverBirth=>self.begin_capture_receiver(sources,effect),_=>RetainedWorkOutcome{result:Err(fault()),work:0}}}
    /// 🪢 Invokes or recovers the original admitted child-vector alias reply.
    pub fn capture_alias_into<'r>(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let(parent,_)=sources.borrow(effect)?;let source=self.source.as_ref().ok_or_else(fault)?;let alias=self.alias.as_mut().ok_or_else(fault)?;if recover{source.recover_into(alias,reply)}else{source.admit_into(parent,alias,effect,reply)}}
    /// 🧬 Invokes or recovers the exact original XML clone cursor action.
    pub fn capture_clone_into<'r>(&mut self,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{self.capture.as_mut().ok_or_else(fault)?.advance_into(body,maximum,effect,reply,recover)}
    /// 📏 Quotes the next native candidate allocation action.
    pub fn candidate_demand(&self)->RetirementDemand{self.slot.birth_demand()}
    /// ⛽ Quotes the next native candidate allocation action.
    pub fn candidate_work(&self)->u64{self.slot.birth_work_demand()}
    /// 📦 Advances the original Store-funded private candidate slot.
    pub fn advance_candidate(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{if !self.capture_accepted||!self.receiver.terminal_is_empty()||self.capture.is_none(){return RetainedWorkOutcome{result:Err(fault()),work:0}}match sources.borrow(effect){Ok(_)=>self.slot.advance(&mut self.allocation,effect),Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// ♻️ Lends the incomplete slot for its own original cancellation protocol.
    pub fn candidate_slot_mut(&mut self)->&mut WorksheetCandidateSlot{&mut self.slot}
    /// 📤 Lends an untransferred allocation for paid cancellation handback.
    pub fn candidate_allocation_mut(&mut self)->&mut Option<WorksheetCandidateAllocation>{&mut self.allocation}
    /// 📏 Quotes transfer of the finished clone into the indexed insertion owner.
    pub fn insertion_birth_demand()->RetirementDemand{WorksheetIndexedEdit::birth_demand()}
    /// ⛽ Quotes the indexed insertion transfer.
    pub fn insertion_birth_work()->u64{WorksheetIndexedEdit::birth_work()}
    /// 🎟️ Binds the actual parent and authored alias to the captured candidate without committing.
    pub fn begin_insertion(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let result=(||{if !self.capture_accepted{return Err(fault())}let(parent,addition)=sources.borrow(effect)?;let capture=self.capture.as_mut().ok_or_else(fault)?;Ok(if sources.is_removal(){WorksheetIndexedEdit::receive_removal(parent,addition,capture,&mut self.allocation,sources.index(),&mut self.insertion,effect)}else if sources.is_replacement(){WorksheetIndexedEdit::receive_replacement(parent,addition,capture,&mut self.allocation,sources.index(),&mut self.insertion,effect)}else{WorksheetIndexedEdit::receive(parent,addition,capture,&mut self.allocation,sources.index(),&mut self.insertion,effect)})})();match result{Ok(turn)=>turn,Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📏 Quotes the next private indexed planning turn.
    pub fn prepare_demand(&self)->Result<RetirementDemand,ValueError>{self.insertion.as_ref().ok_or_else(fault)?.prepare_demand()}
    /// ⛽ Quotes actual private indexed planning work.
    pub fn prepare_work(&self)->Result<u64,ValueError>{Ok(self.insertion.as_ref().ok_or_else(fault)?.prepare_work_demand())}
    /// 📐 Advances only the private plan against the same admitted original aliases.
    pub fn prepare_insertion(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<IndexedEditStep>{match sources.borrow(effect){Ok((parent,addition))=>match self.insertion.as_mut(){Some(insertion)=>insertion.prepare(parent,addition,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}},Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📏 Quotes the selected native indexed commit from the resident original aliases.
    pub fn commit_demand(&self,sources:&WorksheetCommitSources,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{sources.commit_demand(self.insertion.as_ref().ok_or_else(fault)?,body,maximum)}
    /// ⛽ Quotes actual selected native commit work.
    pub fn commit_work(&self,sources:&WorksheetCommitSources,body:usize,maximum:u64)->Result<u64,ValueError>{sources.commit_work_demand(self.insertion.as_ref().ok_or_else(fault)?,body,maximum)}
    /// 👶 Reports whether the selected native commit needs original-controller birth.
    pub fn commit_requires_original_birth(&self)->bool{self.insertion.as_ref().is_some_and(WorksheetIndexedEdit::commit_requires_original_birth)}
    /// 🪪 Reports whether the selected native commit needs its original controller.
    pub fn commit_requires_original_control(&self)->bool{self.insertion.as_ref().is_some_and(WorksheetIndexedEdit::commit_requires_original_control)}
    /// 🌱 Advances the selected native commit's original-controller birth.
    pub fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.insertion.as_mut(){Some(insertion)=>insertion.commit_original_birth_step(original,grant),None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0})}}
    /// ⏭️ Drives or recovers the exact indexed action against its original resident aliases.
    pub fn commit_into<'r>(&mut self,sources:&WorksheetCommitSources,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,original:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<Done<'r>,ValueError>{sources.commit_parts(self.insertion.as_mut().ok_or_else(fault)?,effect)?.advance_into(body,maximum,effect,reply,recover,original)}
    /// 📏 Quotes transfer of the finished private candidate into a swap transaction.
    pub fn swap_birth_demand()->RetirementDemand{WorksheetCommitSources::stage_swap_demand()}
    /// ⛽ Quotes the private swap transaction birth.
    pub fn swap_birth_work()->u64{WorksheetCommitSources::stage_swap_work()}
    /// 📦 Stages only an already retired, complete indexed edit at the original private post.
    pub fn stage_swap<S:WorksheetChildrenStorage>(&mut self,sources:&WorksheetCommitSources,original:RetainedCloneRef<'_,S>,post:&mut S,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{match self.insertion.as_mut(){Some(insertion)=>sources.stage_swap(insertion,original,post,&mut self.swap,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}}}
    /// 📏 Quotes application or rollback of the exact staged physical swap.
    pub fn swap_application_demand(&self,applied:bool)->Result<(RetirementDemand,u64),ValueError>{Ok(self.swap.as_ref().ok_or_else(fault)?.application_demand(applied))}
    /// ⏭️ Applies or rolls back and retains the original Post and Work receipt.
    pub fn set_swap_applied<S:WorksheetChildrenStorage>(&mut self,sources:&WorksheetCommitSources,applied:bool,original:RetainedCloneRef<'_,S>,post:&mut S,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{match sources.borrow(effect){Ok((parent,_))=>match self.swap.as_mut(){Some(swap)=>swap.set_applied(applied,original,parent,post,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}},Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📬 Reports whether this swap still awaits its original Post.
    pub fn commit_post_pending(&self)->bool{self.swap.as_ref().is_some_and(WorksheetSwapTransaction::post_pending)}
    /// ✅ Authenticates the originating Store Post and finished Work against the physical swap.
    pub fn acknowledge_commit_post<S:WorksheetChildrenStorage>(&mut self,sources:&WorksheetCommitSources,original:RetainedCloneRef<'_,S>,post:&mut S,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,recover:bool)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if !recover&&!self.commit_post_pending(){return RetainedWorkOutcome{result:Err(fault()),work:0}}match sources.borrow(effect){Ok((parent,_))=>match self.swap.as_mut(){Some(swap)=>if recover{swap.recover_post(original,parent,post,proof,effect)}else{swap.settle(original,parent,post,proof,effect)},None=>RetainedWorkOutcome{result:Err(fault()),work:0}},Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// ✅ Reports accepted publication of the physical swap, separate from semantic admission.
    pub fn swap_is_accepted(&self)->bool{self.swap.as_ref().is_some_and(WorksheetSwapTransaction::is_accepted)}
    /// 📏 Quotes return of the displaced original or rolled-back candidate vector.
    pub fn swap_handback_demand()->RetirementDemand{WorksheetSwapTransaction::handback_demand()}
    /// 📤 Hands the exact held vector to its caller only after acceptance or rollback.
    pub fn handback_swap<S:WorksheetChildrenStorage>(&mut self,sources:&WorksheetCommitSources,original:RetainedCloneRef<'_,S>,post:&mut S,held:&mut Option<Vec<XmlNode>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{match sources.borrow(effect){Ok((parent,_))=>WorksheetSwapTransaction::handback(&mut self.swap,original,parent,post,held,effect),Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📤 Returns the held vector for ordered closure without lending the private post.
    pub fn handback_swap_for_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{WorksheetSwapTransaction::handback_for_close(&mut self.swap,&mut self.held,effect)}
    /// ♻️ Lends the held vector to its native retained retirement owner.
    pub fn held_retirement(&mut self)->&mut Option<Vec<XmlNode>>{&mut self.held}
    /// 🧭 Selects the first actual owner for ordered cancellation and retirement.
    pub fn close_stage(&self)->WorksheetCandidateCloseStage{use WorksheetCandidateCloseStage::*;if self.swap.is_some(){Swap}else if !self.retirement.is_empty(){Retirement}else if self.held.is_some(){Held}else if self.returned.is_some(){Returned}else if self.insertion.is_some(){Insertion}else if self.capture_failure.is_some(){CaptureFailure}else if !self.receiver.terminal_is_empty(){Receiver}else if self.capture.is_some(){Capture}else if self.allocation.is_some(){Allocation}else if !self.slot.terminal_is_empty(){Slot}else if self.alias.is_some(){Alias}else if self.capture_accepted{Acceptance}else if self.source.is_some(){Source}else{Complete}}
    /// 📏 Quotes sealing the indexed children for their original close route.
    pub fn insertion_begin_close_demand()->RetirementDemand{WorksheetIndexedEdit::begin_close_demand()}
    /// 🛑 Seals the indexed children under their admitted worksheet parent.
    pub fn insertion_begin_close(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{match sources.borrow(effect){Ok((parent,_))=>match self.insertion.as_mut(){Some(insertion)=>insertion.begin_close(parent,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}},Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📏 Quotes the exact selected native indexed retirement child.
    pub fn insertion_retirement_demands(&self,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{self.insertion.as_ref().ok_or_else(fault)?.retirement_demands(body)}
    /// 🪪 Lends the selected indexed close child, including its original-loan and recovery APIs.
    pub fn insertion_retirement<'a>(&'a mut self,sources:&WorksheetCommitSources,effect:&RetainedAllocationEffect<'_>)->Result<Option<super::indexed_insertion::WorksheetIndexedRetirement<'a>>,ValueError>{let(parent,_)=sources.borrow(effect)?;self.insertion.as_mut().ok_or_else(fault)?.retirement(parent,effect)}
    /// 📏 Quotes return of the indexed owner's still-owned private candidate allocation.
    pub fn insertion_candidate_handback_demand()->RetirementDemand{WorksheetIndexedEdit::candidate_handback_demand()}
    /// 📤 Hands the private candidate allocation to the caller for its native retirement.
    pub fn handback_insertion_candidate(&mut self,sources:&WorksheetCommitSources,output:&mut Option<Box<Option<Vec<XmlNode>>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{match sources.borrow(effect){Ok((parent,_))=>match self.insertion.as_mut(){Some(insertion)=>insertion.handback_candidate(parent,output,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}},Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📏 Quotes return of an untransferred native candidate allocation.
    pub fn allocation_handback_demand()->RetirementDemand{WorksheetCandidateAllocation::handback_demand()}
    /// 📤 Returns an untransferred candidate allocation under its original issuer.
    pub fn handback_allocation(&mut self,output:&mut Option<Box<Option<Vec<XmlNode>>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{WorksheetCandidateAllocation::handback(&mut self.allocation,output,effect)}
    /// 📐 Lends the indexed owner for its exact plan, native commit and cancellation protocols.
    pub fn insertion_mut(&mut self)->Option<&mut WorksheetIndexedEdit>{self.insertion.as_mut()}
    /// 📏 Quotes returning a terminal indexed owner.
    pub fn insertion_release_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<WorksheetIndexedEdit>>(),depth:1,..Default::default()}}
    /// ♻️ Returns a terminal indexed owner under its original source.
    pub fn release_insertion(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let Some(owner)=self.insertion.as_ref() else{return Ok(None)};if !owner.terminal_is_empty(){return Err(fault())}let demand=Self::insertion_release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}sources.borrow(effect)?;self.insertion=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// ♻️ Lends an untransferred vector alias for its original native closure.
    pub fn alias_retirement(&mut self)->Option<&mut RetainedOwnedProjectionAdmission<Vec<XmlNode>>>{self.alias.as_mut()}
    /// ♻️ Returns an empty untransferred alias slot after its original native closure.
    pub fn release_alias(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let Some(alias)=self.alias.as_ref() else{return Ok(None)};if !alias.terminal_is_empty(){return Err(fault())}let demand=Self::alias_birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}sources.borrow(effect)?;self.alias=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// ♻️ Returns the metadata witness after every alias and clone has closed.
    pub fn retire_source(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if !matches!(self.close_stage(),WorksheetCandidateCloseStage::Source|WorksheetCandidateCloseStage::Complete){return RetainedWorkOutcome{result:Err(fault()),work:0}}RetainedXmlChildrenSource::retire(&mut self.source,effect)}
    /// ✅ Reports complete original capture, allocation and insertion closure.
    pub fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.alias.is_none()&&self.capture.is_none()&&self.slot.terminal_is_empty()&&self.allocation.is_none()&&self.insertion.is_none()&&self.swap.is_none()&&self.held.is_none()&&self.returned.is_none()&&self.retirement.is_empty()&&self.capture_flight.idle()&&self.capture_failure.is_none()&&self.receiver.terminal_is_empty()&&!self.capture_accepted}
}

#[path="physical-commit.rs"]
mod physical_commit;

#[path="candidate-close.rs"]
mod candidate_close;

#[path="indexed-preparation.rs"]
mod indexed_preparation;

#[path="capture-preparation.rs"]
mod capture_preparation;
