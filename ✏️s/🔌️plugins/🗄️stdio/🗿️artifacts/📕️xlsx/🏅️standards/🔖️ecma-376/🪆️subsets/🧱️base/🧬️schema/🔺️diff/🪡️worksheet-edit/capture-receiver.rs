//! 📥 Native source-bound capture of an admitted worksheet child clone.
use super::commit_sources::WorksheetCommitSources;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,native_decoding::{NativeDecodeControl,NativeReceivingEffectState,NativeResidentSuccessAck},retained_clone::{OriginalEffectAuthority,OriginalSourceTurnIdentity,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::diff::retained_children_clone::{RetainedXmlCaptureContext,RetainedXmlCaptureProducer,RetainedXmlChildrenClone};
use std::mem::size_of;
fn fault()->ValueError{ValueError::invariant("worksheet native capture is not ready")}
/// 🧾 Selects a real native acknowledgement metadata transition.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetCaptureMetadata{Bind,CancelBinding,Prepare,CloseMetadata,Rearm,CloseAuthority}
/// 🚦 Selects the next native receiving or paid ownership turn.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetCaptureReceiveStage{
    Metadata(WorksheetCaptureMetadata),
    Semantic,
    Acknowledgement,
    TransferSemanticFailure,
    Accept,
    ClearRequest,
    TransferProducer,
    Handback,
}
/// ♻️ Selects one paid cancellation operation after native Post has settled.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetCaptureCloseStage{CancelAcknowledgement,ClearRequest,TransferProducer,Handback}
/// 🧳 Keeps the clone producer, native receiving action and acknowledgement under their original source.
pub struct WorksheetCaptureReceiver{authority:Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>,producer:Option<RetainedXmlCaptureProducer>,ack:NativeResidentSuccessAck<ValueError>,source:Option<OriginalSourceTurnIdentity>,request:Option<(RetirementDemand,u64)>,accepted:bool,checkpoint_unresolved:bool}
super::vacant_seed::vacant_seed! {
    WorksheetCaptureReceiver;
    nested ack: NativeResidentSuccessAck<ValueError> = NativeResidentSuccessAck::vacant();
    unsafe {
        semio_framework_value_native_storage::NativeSeedTemplate::fields("xlsx.worksheet-capture-receiver",
            NativeResidentSuccessAck::<ValueError>::vacant_field_count(),
            NativeResidentSuccessAck::<ValueError>::vacant_field_size,
            NativeResidentSuccessAck::<ValueError>::write_vacant_field,
        )
    };
    0: authority = None,
    1: producer = None,
    2: source = None,
    3: request = None,
    4: accepted = false,
    5: checkpoint_unresolved = false,
}
impl WorksheetCaptureReceiver{
    /// 🧭 Orders capture from binding to handback using only live receipt and producer state.
    pub fn receive_stage(&self)->Result<WorksheetCaptureReceiveStage,ValueError>{
        use WorksheetCaptureMetadata::*;
        use WorksheetCaptureReceiveStage::*;
        if self.source.is_none()||self.checkpoint_unresolved||self.ack.source_post_pending(){
            return Err(fault());
        }
        if self.producer.is_some(){return Ok(Handback);}
        if self.authority.is_none(){return Err(fault());}
        if self.request.is_none(){
            if self.accepted&&self.ack.terminal_is_empty(){return Ok(TransferProducer);}
            if self.ack.binding_needed(){return Ok(Metadata(Bind));}
            return Ok(Semantic);
        }
        if self.ack.semantic_reporting(){return Ok(Semantic);}
        if self.ack.acknowledgement_pending()||self.ack.acknowledgement_reporting(){return Ok(Acknowledgement);}
        if let Some(result)=self.ack.result(){
            if matches!(result,RetainedCloneStep::Complete(_))&&!self.accepted{return Ok(Accept);}
            return Ok(Metadata(CloseMetadata));
        }
        if self.ack.authority_close_demand().is_ok(){
            return Ok(Metadata(if self.accepted{CloseAuthority}else{Rearm}));
        }
        if self.ack.reusable()||self.ack.terminal_is_empty(){return Ok(ClearRequest);}
        if self.ack.semantic_success_ready(){
            return Ok(if self.ack.authority_preparation_needed(){Metadata(Prepare)}else{Acknowledgement});
        }
        if self.ack.semantic_ready(){return Ok(TransferSemanticFailure);}
        Ok(Semantic)
    }
    /// 📏 Quotes the selected receiver action on its exact live source.
    pub fn receive_quote(&self)->Result<(WorksheetCaptureReceiveStage,RetirementDemand,u64),ValueError>{
        use WorksheetCaptureReceiveStage::*;
        let stage=self.receive_stage()?;
        let (demand,work)=match stage{
            Metadata(operation)=>(self.metadata_demand(operation)?,1),
            Semantic=>self.capture_demand()?,
            Acknowledgement=>(self.ack.acknowledgement_demand()?,1),
            TransferSemanticFailure=>(self.ack.semantic_transfer_demand()?,1),
            Accept=>(Self::accept_demand(),1),
            ClearRequest=>(Self::clear_request_demand(),1),
            TransferProducer=>(Self::producer_transfer_demand()?,1),
            Handback=>(Self::handback_demand(),3),
        };
        Ok((stage,demand,work))
    }

    /// 🛰️ Drives only turns owned by the native receiving controller.
    pub fn advance_receiving(&mut self,sources:&WorksheetCommitSources,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{
        match self.receive_stage()?{
            WorksheetCaptureReceiveStage::Semantic=>self.advance(sources,control),
            WorksheetCaptureReceiveStage::Acknowledgement=>self.advance_acknowledgement(control),
            _=>Err(fault()),
        }
    }

    /// ⛽ Advances one local acknowledgement or producer ownership step.
    pub fn advance_local(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        match self.receive_stage(){
            Ok(WorksheetCaptureReceiveStage::Accept)=>self.accept(effect),
            Ok(WorksheetCaptureReceiveStage::ClearRequest)=>self.clear_request(effect),
            Ok(WorksheetCaptureReceiveStage::TransferProducer)=>self.transfer_producer(sources,effect),
            _=>RetainedWorkOutcome{result:Err(fault()),work:0},
        }
    }

    /// 📫 Quotes the exact original native capture or acknowledgement still open at cancellation.
    pub fn pending_close_native_demand(&self)->Option<RetirementDemand>{
        if self.ack.semantic_pending()||self.ack.semantic_reporting(){return self.request.map(|request|request.0)}
        if self.ack.acknowledgement_pending()||self.ack.acknowledgement_reporting(){return self.ack.acknowledgement_demand().ok()}
        None
    }

    /// 🛟 Recovers the already-open capture frame without admitting a fresh operation.
    pub fn recover_close_native(&mut self,sources:&WorksheetCommitSources,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
        let turn=self.source.ok_or_else(fault)?;
        if self.checkpoint_unresolved||control.source_witness()?.identity()!=turn{return Err(fault())}
        if self.ack.semantic_pending()||self.ack.semantic_reporting(){
            let(demand,work)=self.request.ok_or_else(fault)?;
            let(parent,_)=sources.inspect()?;
            let authority=self.authority.as_mut().ok_or_else(fault)?;
            return control.resume_resident_semantic(demand,work,&mut self.ack,authority,|effect,authority,action|{
                authority.drive(&mut RetainedXmlCaptureContext{parent,turn},effect,action)
            })
        }
        control.resume_resident_success(&mut self.ack)
    }

    /// 📏 Quotes paid cancellation while keeping unresolved native receipts with their original owners.
    pub fn close_quote(&self)->Result<(WorksheetCaptureCloseStage,RetirementDemand,u64),ValueError>{
        use WorksheetCaptureCloseStage::*;
        if self.source.is_none()||self.checkpoint_unresolved||self.ack.source_post_pending(){
            return Err(fault());
        }
        Ok(if self.acknowledgement_cancel_needed(){
            (CancelAcknowledgement,self.acknowledgement_cancel_demand()?,1)
        }else if self.request.is_some(){
            (ClearRequest,Self::clear_request_demand(),1)
        }else if self.authority.is_some(){
            (TransferProducer,Self::producer_transfer_demand()?,1)
        }else if self.producer.is_some(){
            (Handback,Self::handback_demand(),3)
        }else{
            return Err(fault());
        })
    }

    /// ♻️ Closes one receiver child and retains the clone until paid handback.
    pub fn close_local(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();
        let result=(||match self.close_quote()?.0{
            WorksheetCaptureCloseStage::ClearRequest=>self.clear_request(effect).result,
            WorksheetCaptureCloseStage::TransferProducer=>self.transfer_producer(sources,effect).result,
            WorksheetCaptureCloseStage::CancelAcknowledgement=>{
                let mut answer=None;
                drop(self.acknowledgement_cancel_into(effect,semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut answer)?)?);
                Ok(Some(answer.ok_or_else(fault)??.progress()))
            }
            WorksheetCaptureCloseStage::Handback=>Err(fault()),
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📦 Transfers the original failed outcome to the caller's paid retirement owner.
    pub fn transfer_semantic_failure<'r>(
        &mut self,
        output:&mut Option<semio_framework_value::native_decoding::NativeReceivingEffectOutcome<ValueError>>,
        effect:&mut RetainedAllocationEffect<'_>,
        reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>,
    )->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        if self.receive_stage()?!=WorksheetCaptureReceiveStage::TransferSemanticFailure||effect.work_source_turn()!=self.source{
            return Err(fault());
        }
        self.ack.transfer_semantic_into(output,effect,reply)
    }

    /// 📏 Quotes movement of the original clone into its native producer authority.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<RetainedXmlChildrenClone>>()+size_of::<Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>>()+size_of::<Option<OriginalSourceTurnIdentity>>(),depth:1,..Default::default()}}
    /// 🌱 Moves the ready clone into the source-bound native capture authority.
    pub fn begin(&mut self,sources:&WorksheetCommitSources,clone:&mut Option<RetainedXmlChildrenClone>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.terminal_is_empty(){return Err(fault())}let current=clone.as_ref().ok_or_else(fault)?;let turn=effect.work_source_turn().ok_or_else(fault)?;let(parent,_)=sources.borrow(effect)?;if !current.clone_ready()||!current.matches_original(parent,effect)?{return Err(fault())}let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=Some(turn);self.authority=Some(OriginalEffectAuthority::new(RetainedXmlCaptureProducer::new(clone.take().ok_or_else(fault)?)));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 🪪 Reports the exact original Source held by this capture receiver.
    pub fn original_source(&self)->Option<OriginalSourceTurnIdentity>{self.source}
    /// 📏 Returns the exact selected quote while its native action remains pending.
    pub fn capture_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if self.checkpoint_unresolved{return Err(fault())}if let Some(request)=self.request{return Ok(request)}if self.accepted||self.producer.is_some(){return Err(fault())}self.authority.as_ref().ok_or_else(fault)?.producer().capture_demand()}
    /// 🧾 Lends the real native actor for source binding, acknowledgement, failure and cancellation settlement.
    pub fn acknowledgement_mut(&mut self)->&mut NativeResidentSuccessAck<ValueError>{&mut self.ack}
    /// 📏 Quotes the selected original acknowledgement metadata transition.
    pub fn metadata_demand(&self,operation:WorksheetCaptureMetadata)->Result<RetirementDemand,ValueError>{if self.source.is_none()||self.checkpoint_unresolved{return Err(fault())}use WorksheetCaptureMetadata::*;match operation{Bind=>self.ack.bind_semantic_demand(),CancelBinding=>self.ack.cancel_unprepared_binding_demand(),Prepare=>self.ack.prepare_authority_demand(),CloseMetadata=>self.ack.metadata_close_demand(),Rearm=>self.ack.rearm_authority_demand(),CloseAuthority=>self.ack.authority_close_demand()}}
    /// 📬 Performs the selected transition under its actual construction and Work binding.
    pub fn metadata_into<'r>(&mut self,operation:WorksheetCaptureMetadata,binding:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if self.source.is_none()||effect.work_source_turn()!=self.source||self.checkpoint_unresolved||!binding.matches_effect(effect){return Err(fault())}use WorksheetCaptureMetadata::*;match operation{Bind=>self.ack.bind_semantic_into(binding,effect,reply),CancelBinding=>self.ack.cancel_unprepared_binding_into(binding,effect,reply),Prepare=>self.ack.prepare_authority_into(binding,effect,reply),CloseMetadata=>self.ack.close_metadata_into(binding,effect,reply),Rearm=>self.ack.rearm_authority_into(binding,effect,reply),CloseAuthority=>self.ack.close_authority_into(binding,effect,reply)}}
    /// 🛂 Settles only the exact published metadata Post and finished original Work proof.
    pub fn metadata_accept_post(&mut self,proof:&semio_framework_value::native_decoding::OriginalConstructionAcceptedProof<'_>)->Result<bool,ValueError>{if self.source.is_none()||self.checkpoint_unresolved{return Err(fault())}self.ack.accept_close(proof)}
    /// 🛑 Retains the exact published metadata refusal before cancellation continues.
    pub fn metadata_refuse_into<'r>(&mut self,loan:&semio_framework_value::retained_clone::OriginalConstructionLoan<'_>,work:&semio_framework_value::retained_clone::OriginalWorkBorrow<'_>,proof:&semio_framework_value::retained_clone::OriginalWorkActionProof,completion:&mut Option<semio_framework_value::retained_clone::OriginalConstructionCompletion>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if self.source.is_none()||effect.work_source_turn()!=self.source||self.checkpoint_unresolved{return Err(fault())}self.ack.refuse_close_into(loan,work,proof,completion,effect,reply)}
    /// 📏 Quotes custody of the actual published metadata refusal.
    pub fn metadata_refuse_demand(&self)->Result<RetirementDemand,ValueError>{self.ack.refuse_close_demand()}
    /// 👁️ Lends the published refusal without moving its original owner.
    pub fn metadata_published_refusal(&self)->Option<&semio_framework_value::retained_clone::OriginalConstructionCompletion>{self.ack.published_failure_completion()}
    /// 🛑 Reports the native acknowledgement child that still needs cancellation.
    pub fn acknowledgement_cancel_needed(&self)->bool{self.ack.cancel_needed()}
    /// 📏 Quotes the next ordered native acknowledgement cancellation child.
    pub fn acknowledgement_cancel_demand(&self)->Result<RetirementDemand,ValueError>{self.ack.cancel_demand()}
    /// ♻️ Cancels one native acknowledgement child while preserving any published refusal owner.
    pub fn acknowledgement_cancel_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if self.source.is_none()||effect.work_source_turn()!=self.source||self.checkpoint_unresolved{return Err(fault())}self.ack.cancel_into(effect,reply)}
    /// 📏 Quotes retirement of the exact published metadata refusal.
    pub fn metadata_failure_close_demand(&self)->Result<RetirementDemand,ValueError>{self.ack.failure_close_demand()}
    /// ♻️ Retires the refused completion under its exact original payout proof.
    pub fn metadata_failure_close_into<'r>(&mut self,binding:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,loan:&mut semio_framework_value::retained_clone::OriginalConstructionLoan<'_>,payout:&semio_framework_value::retained_clone::OriginalConstructionEffectProof,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if self.source.is_none()||effect.work_source_turn()!=self.source||self.checkpoint_unresolved{return Err(fault())}self.ack.close_failure_into(binding,loan,payout,effect,reply)}
    /// ⏳ Reports the metadata action whose actual published Post still needs proof.
    pub fn metadata_post_pending(&self)->bool{self.ack.source_post_pending()}
    /// ⏭️ Invokes or recovers the same native action and selected original source.
    pub fn advance(&mut self,sources:&WorksheetCommitSources,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{let turn=self.source.ok_or_else(fault)?;if control.original_work_source_turn()?!=Some(turn)||(self.ack.semantic_ready()&&!self.ack.semantic_reporting()){return Err(fault())}let request=self.capture_demand()?;let(parent,_)=sources.inspect()?;let authority=self.authority.as_mut().ok_or_else(fault)?;self.request=Some(request);let state=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||control.receive_resident_semantic(request.0,request.1,&mut self.ack,authority,|_,effect,authority,action,_|{let mut context=RetainedXmlCaptureContext{parent,turn};authority.drive(&mut context,effect,action)})));match state{Ok(result)=>{if result.is_err()&&matches!(self.ack.semantic_phase(),semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty){self.request=None}result},Err(payload)=>{if matches!(self.ack.semantic_phase(),semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty){self.checkpoint_unresolved=true}std::panic::resume_unwind(payload)}}}
    /// 🧾 Advances the original native success acknowledgement.
    pub fn advance_acknowledgement(&mut self,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{if self.checkpoint_unresolved||control.original_work_source_turn()?!=self.source||self.request.is_none(){return Err(fault())}match std::panic::catch_unwind(std::panic::AssertUnwindSafe(||control.advance_resident_success(&mut self.ack))){Ok(result)=>result,Err(payload)=>{if !self.ack.acknowledgement_pending()&&!self.ack.acknowledgement_ready(){self.checkpoint_unresolved=true}std::panic::resume_unwind(payload)}}}
    /// 📏 Quotes recording an authenticated complete capture result.
    pub fn accept_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}
    /// ✅ Records completion only while its actual successful native acknowledgement is resident.
    pub fn accept(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.accepted||effect.work_source_turn()!=self.source||!matches!(self.ack.result(),Some(RetainedCloneStep::Complete(_))){return Err(fault())}let demand=Self::accept_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.accepted=true;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📏 Quotes retirement of the selected request after its native receipt is closed.
    pub fn clear_request_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<(RetirementDemand,u64)>>(),depth:1,..Default::default()}}
    /// ♻️ Returns a settled request only after the actual acknowledgement and producer action release custody.
    pub fn clear_request(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.checkpoint_unresolved||self.request.is_none()||effect.work_source_turn()!=self.source||!(self.ack.terminal_is_empty()||self.ack.reusable())||self.authority.as_ref().ok_or_else(fault)?.has_pending_action(){return Err(fault())}let demand=Self::clear_request_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.request=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📏 Quotes transfer of the idle actual producer from its original authority.
    pub fn producer_transfer_demand()->Result<RetirementDemand,ValueError>{OriginalEffectAuthority::<RetainedXmlCaptureProducer>::producer_transfer_demand()}
    /// 📤 Transfers the original producer only after its native action and actor are closed.
    pub fn transfer_producer(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if self.checkpoint_unresolved||self.request.is_some()||!self.ack.terminal_is_empty(){return RetainedWorkOutcome{result:Err(fault()),work:0}}let turn=match self.source{Some(turn) if effect.work_source_turn()==Some(turn)=>turn,_=>return RetainedWorkOutcome{result:Err(fault()),work:0}};match sources.borrow(effect){Ok((parent,_))=>OriginalEffectAuthority::transfer_producer(&mut self.authority,&RetainedXmlCaptureContext{parent,turn},&mut self.producer,effect),Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}}
    /// 📏 Quotes handback of the admitted clone and receiver metadata.
    pub fn handback_demand()->RetirementDemand{let mut demand=RetainedXmlCaptureProducer::handback_demand();demand.copy_bytes+=size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<bool>();demand}
    /// 📤 Returns the exact original clone and its authenticated completion state.
    pub fn handback(&mut self,sources:&WorksheetCommitSources,clone:&mut Option<RetainedXmlChildrenClone>,accepted:&mut bool,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.authority.is_some()||self.request.is_some()||!self.ack.terminal_is_empty()||self.producer.is_none()||*accepted||effect.work_source_turn()!=self.source{return Err(fault())}let demand=Self::handback_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<3{return Ok(None)}let(parent,_)=sources.borrow(effect)?;if !effect.performed(1)?{return Ok(None)}let Some(mut progress)=RetainedXmlCaptureProducer::handback(&mut self.producer,parent,clone,effect).result? else{return Ok(None)};*accepted=self.accepted;self.accepted=false;self.source=None;progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// ✅ Reports release of every native actor, action and original producer owner.
    pub fn terminal_is_empty(&self)->bool{self.authority.is_none()&&self.producer.is_none()&&self.ack.terminal_is_empty()&&self.source.is_none()&&self.request.is_none()&&!self.accepted&&!self.checkpoint_unresolved}
}
