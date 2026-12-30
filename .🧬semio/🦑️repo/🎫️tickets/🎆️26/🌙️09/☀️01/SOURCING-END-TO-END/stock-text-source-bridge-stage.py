from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
OWNER=Path("🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🔗️source-owner/🦀️.rs")
CHILD=Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs")
code=r"""
use semio_framework_value::{OriginalRetirementFailure,OriginalRetirementCloseLoan,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneStep,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::{OriginalSourceMode,OriginalSourceOwner};
use semio_framework_value::native_decoding::{NativeDecodeControl,OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};
use semio_framework_value_native_receiver_protocol::{NativeReceivingChild,NativeReceivingFailure,NativeReceivingResetAck,NativeReceivingRecoverySlot,NativeReceivingHandoff,NativeReceivingDecoderBinding};
use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;

struct StockTextPrepareProducer{mode:OriginalSourceMode,body:usize,original_loan:bool}
struct StockTextPrepareContext<'turn,'source>{source:OriginalSourceTurnIdentity,owner:&'turn mut OriginalSourceOwner<String,String>,original:Option<&'turn mut OriginalRetirementCloseLoan<'source>>}
impl semio_framework_value::RetireOwned for StockTextPrepareProducer{
    type RetirementCursor=<() as semio_framework_value::RetireOwned>::RetirementCursor;
    fn controlled_retirement_supported()->bool{<() as semio_framework_value::RetireOwned>::controlled_retirement_supported()}
    fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::RetireOwned::retirement_seed(())}
}
impl OriginalEffectProducer for StockTextPrepareProducer{
    type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;
    type Context<'turn,'source>=StockTextPrepareContext<'turn,'source> where 'source:'turn;
    fn validate_context<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{if context.original.is_some()!=self.original_loan{return Err(ValueError::invariant("stock Source action changed its original loan route"))}Ok(())}
    fn source_turn<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity> where 'source:'turn{Some(context.source)}
    fn receive<'reply,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError> where 'source:'turn{
        match context.original.as_deref_mut(){Some(original)=>context.owner.prepare_original_into(self.mode,self.body,original,effect,reply),None=>context.owner.prepare_into(self.mode,self.body,effect,reply)}
    }
    fn recover<'reply,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError> where 'source:'turn{
        match context.original.as_deref_mut(){Some(original)=>context.owner.recover_prepare_original_into(self.mode,self.body,original,effect,reply),None=>context.owner.recover_prepare_into(self.mode,self.body,effect,reply)}
    }
}

fn stock_text_decoder_capture(control:&mut NativeDecodeControl<'_>,output:&mut Option<NativeReceivingDecoderBinding>,effect:&mut RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,ValueError>{
    if output.is_some(){return Err(ValueError::invariant("stock decoder capture slot is occupied"))}
    let source=control.source_witness()?.identity();let work=control.original_work_borrow().binding_identity()?;
    if effect.work_source_turn()!=Some(source)||!work.matches_effect(effect)||control.retirement_recipient_identity().is_none(){return Err(ValueError::invariant("stock decoder capture changed its original Source or Work"))}
    let bytes=2*std::mem::size_of::<Option<NativeReceivingDecoderBinding>>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Default::default())}
    *output=Some(NativeReceivingDecoderBinding::capture(control)?);Ok(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})
}
fn stock_text_arm<'reply>(child:&mut NativeReceivingChild<OriginalRetirementFailure>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
    child.arm_fresh_request(demand,grant,work,body,maximum,1,effect,reply)
}
fn stock_text_cancel_unstarted<'reply>(child:&mut NativeReceivingChild<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,arm:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
    child.cancel_fresh_request_linked(proof,arm,ack,effect,reply)
}
fn stock_text_receive(proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,control:&mut NativeDecodeControl<'_>,child:&mut NativeReceivingChild<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<StockTextPrepareProducer>,owner:&mut OriginalSourceOwner<String,String>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64)->semio_framework_value::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
    child.poll_local_retained_proven(proof,control,demand,grant,work,body,maximum,authority,|control,effect,authority,action|{
        let source=control.source_witness()?.identity();let mut context=StockTextPrepareContext{source,owner,original:None};authority.drive(&mut context,effect,action)
    })
}
fn stock_text_recovery_admit<'reply>(slot:&mut NativeReceivingRecoverySlot<OriginalRetirementFailure>,child:&mut NativeReceivingChild<OriginalRetirementFailure>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{slot.admit(child,effect,reply)}
fn stock_text_recovery_transfer<'reply>(slot:&mut NativeReceivingRecoverySlot<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,child:&mut NativeReceivingChild<OriginalRetirementFailure>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{slot.transfer(proof,child,effect,reply)}
fn stock_text_recovery_take<'reply>(slot:&mut NativeReceivingRecoverySlot<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,output:&mut Option<NativeReceivingHandoff<OriginalRetirementFailure>>,decoder:NativeReceivingDecoderBinding,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{slot.take_owned_bound(proof,output,decoder,effect,reply)}
fn stock_text_handoff_take<'reply>(handoff:&mut NativeReceivingHandoff<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,output:&mut Option<semio_framework_value::native_decoding::NativeReceivingEffectOutcome<OriginalRetirementFailure>>,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{handoff.transfer(proof,preceding,output,ack,effect,reply)}
fn stock_text_handoff_begin_retirement<'reply>(handoff:&mut NativeReceivingHandoff<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{handoff.begin_retirement(proof,effect,reply)}
fn stock_text_handoff_retire(handoff:&mut NativeReceivingHandoff<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,control:&mut NativeRetirementDecodeControl<'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{handoff.retirement_step(proof,control,effect)}
fn stock_text_reset<'reply>(slot:&mut NativeReceivingRecoverySlot<OriginalRetirementFailure>,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,child:&mut NativeReceivingChild<OriginalRetirementFailure>,handoff:&mut NativeReceivingHandoff<OriginalRetirementFailure>,consumer_ack:&NativeReceivingResetAck,consumer_proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,arm_proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,arm:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,arm_ack:&mut Option<NativeReceivingResetAck>,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
    slot.reset_linked_owned_armed(proof,preceding,child,handoff,consumer_ack,consumer_proof,arm_proof,arm,arm_ack,ack,effect,reply)
}
fn stock_text_unique_arm<'reply>(owner:&mut OriginalSourceOwner<String,String>,rows:&semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvRows,old_child:&mut NativeReceivingChild<OriginalRetirementFailure>,old_recovery:&NativeReceivingRecoverySlot<OriginalRetirementFailure>,old_handoff:&Option<NativeReceivingHandoff<OriginalRetirementFailure>>,old_authority:&OriginalEffectAuthority<StockTextPrepareProducer>,unique_authority:&OriginalEffectAuthority<StockTextPrepareProducer>,grant:RetainedCloneGrant,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
    if !rows.terminal_is_empty()||!old_child.terminal_is_empty()||!old_recovery.terminal_is_empty()||old_handoff.is_some()||old_authority.has_pending_action(){return Ok(reply.complete(Err(ValueError::invariant("stock unique close requires its settled reader and receiving handback").into())))}
    owner.authenticate_turn(effect)?;
    if owner.requires_original_birth(){return Ok(reply.complete(Err(ValueError::invariant("stock unique close requires its original birth first").into())))}
    if unique_authority.has_pending_action()||!unique_authority.inspect(|producer|producer.mode==OriginalSourceMode::Unique&&producer.body==body&&producer.original_loan==owner.requires_original_control()){return Ok(reply.complete(Err(ValueError::invariant("stock unique close requires its selected original loan route").into())))}
    let Some(demand)=owner.demand(OriginalSourceMode::Unique,body)? else{return Ok(reply.complete(Err(ValueError::invariant("stock source is already unique").into())))};
    let work=owner.work_demand(OriginalSourceMode::Unique,body)?;
    old_child.arm_fresh_request(demand,grant,work,body,maximum,1,effect,reply)
}
fn stock_text_return_unique<'reply>(decoder:&NativeReceivingDecoderBinding,control:&mut NativeRetirementDecodeControl<'_,'_>,owner:&mut OriginalSourceOwner<String,String>,rows:&semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvRows,child:&NativeReceivingChild<OriginalRetirementFailure>,recovery:&NativeReceivingRecoverySlot<OriginalRetirementFailure>,handoff:&Option<NativeReceivingHandoff<OriginalRetirementFailure>>,authority:&OriginalEffectAuthority<StockTextPrepareProducer>,output:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,ValueError>,ValueError>{
    if !decoder.same_retirement(control)?||effect.work_source_turn()!=Some(control.source_witness()?.identity()){return Ok(reply.complete(Err(ValueError::invariant("stock text handback changed its original decoder or Source"))))}
    if !rows.terminal_is_empty()||!child.terminal_is_empty()||!recovery.terminal_is_empty()||handoff.is_some()||authority.has_pending_action()||output.is_some(){return Ok(reply.complete(Err(ValueError::invariant("stock original text handback is not settled"))))}
    if owner.demand(OriginalSourceMode::Unique,0)?.is_some(){return Ok(reply.complete(Err(ValueError::invariant("stock text is not uniquely returned"))))}
    owner.return_into(output,effect,reply)
}
fn stock_text_unique_retirement_receive(proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,decoder:&NativeReceivingDecoderBinding,control:&mut NativeRetirementDecodeControl<'_,'_>,child:&mut NativeReceivingChild<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<StockTextPrepareProducer>,owner:&mut OriginalSourceOwner<String,String>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64)->Result<semio_framework_value::native_decoding::NativeReceivingEffectState,ValueError>{
    if !authority.inspect(|producer|producer.mode==OriginalSourceMode::Unique&&producer.body==body){return Err(ValueError::invariant("stock unique close changed its original producer"))}
    if owner.requires_original_birth(){return Err(ValueError::invariant("stock unique close requires its original birth first"))}
    child.poll_retirement_local_retained_proven(proof,decoder,control,demand,grant,work,body,maximum,authority,|control,effect,authority,action|{
        let source=control.source_witness()?.identity();let with_loan=authority.inspect(|producer|producer.original_loan);
        if with_loan{control.with_original_close(|original|{let mut context=StockTextPrepareContext{source,owner,original:Some(original)};authority.drive(&mut context,effect,action)})}
        else{let mut context=StockTextPrepareContext{source,owner,original:None};authority.drive(&mut context,effect,action)}
    })
}
fn stock_text_unique_retirement_birth(decoder:&NativeReceivingDecoderBinding,control:&mut NativeRetirementDecodeControl<'_,'_>,owner:&mut OriginalSourceOwner<String,String>,grant:RetainedCloneGrant)->Result<semio_framework_value::OriginalRetirementPoll,ValueError>{
    if !decoder.same_retirement(control)?{return Err(ValueError::invariant("stock unique birth changed its original decoder"))}
    if !owner.requires_original_birth(){return Err(ValueError::invariant("stock unique close has no pending original birth"))}
    control.with_original_close(|original|Ok(owner.original_birth_step(original,grant)))
}
fn stock_text_recover(control:&mut NativeRetirementDecodeControl<'_,'_>,child:&mut NativeReceivingChild<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<StockTextPrepareProducer>,owner:&mut OriginalSourceOwner<String,String>)->Result<semio_framework_value::native_decoding::NativeReceivingEffectState,ValueError>{
    child.recover_original_retained(control,authority,|control,effect,authority,action|{
        let source=control.source_witness()?.identity();
        let mut context=StockTextPrepareContext{source,owner,original:None};authority.drive(&mut context,effect,action)
    })
}
"""
a=(ROOT/OWNER).read_text();b=(ROOT/CHILD).read_text()
for term in ('pub fn prepare_into', 'pub fn recover_prepare_into', 'pub fn prepare_original_into', 'pub fn recover_prepare_original_into'):
 if term not in a:raise SystemExit('owner API changed: '+term)
for term in ('pub fn poll_local_retained_proven<', 'pub fn recover_original_retained<', 'pub fn transfer_result<', 'pub fn take_owned_bound<', 'pub fn reset_linked_owned_armed<'):
 if term not in b:raise SystemExit('receiving API changed: '+term)
print('Dry run: owned-source and native receive/recover anchors present; bridge remains staged.')
