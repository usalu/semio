//! 🧵️ Original native receiving action for the paid SetCell selector.
use crate::shared_route::SharedCellSelection;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectPoll,NativeSeedTemplate},retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use std::mem::{ManuallyDrop,MaybeUninit,size_of};

struct SelectionProducer;
struct SelectionCall<'a,'b>{owner:&'a mut SharedCellSelection,snapshot:RetainedCloneRef<'b,XlsxSnapshot>,mutation:RetainedCloneRef<'b,XlsxMutation>,maximum:usize,source:Option<OriginalSourceTurnIdentity>}
impl OriginalEffectProducer for SelectionProducer{
 type Output=RetainedCloneStep;
 type Failure=ValueError;
 type Context<'a,'b>=SelectionCall<'a,'b> where 'b:'a;
 fn validate_context<'a,'b>(&self,context:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{if context.owner.matches_sources(context.snapshot,context.mutation){Ok(())}else{Err(fault())}}
 fn source_turn<'a,'b>(&self,context:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{context.source}
 fn receive<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{context.owner.advance_into(context.snapshot,context.mutation,context.maximum,effect,reply,false)}
 fn recover<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{context.owner.advance_into(context.snapshot,context.mutation,context.maximum,effect,reply,true)}
}
/// 🪑️ Holds the native receipt until its original selector action is settled.
pub struct NativeSelectionDrive{frame:NativeReceivingEffect<ValueError>,authority:Option<OriginalEffectAuthority<SelectionProducer>>,issuer:Option<OriginalSourceTurnIssuerIdentity>}
impl NativeSelectionDrive{
 const VACANT:ManuallyDrop<Self>=ManuallyDrop::new(Self{frame:NativeReceivingEffect::empty(),authority:None,issuer:None});
 unsafe fn seed(target:*mut MaybeUninit<Self>,offset:usize,count:usize){unsafe{std::ptr::copy_nonoverlapping((&Self::VACANT as *const ManuallyDrop<Self>).cast::<MaybeUninit<u8>>().add(offset),target.cast::<MaybeUninit<u8>>().add(offset),count)}}
 /// 🌱️ Describes bounded vacant initialization without issuing an authority.
 pub fn seed_template()->NativeSeedTemplate<Self>{unsafe{NativeSeedTemplate::new("xlsx.selection-native",Self::seed)}}
 /// 📏 Quotes the actual idle producer authority slot.
 pub fn authority_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<OriginalEffectAuthority<SelectionProducer>>()+size_of::<Option<OriginalEffectAuthority<SelectionProducer>>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>(),depth:1,..Default::default()}}
 /// 🏭️ Admits the producer only under a genuine paid Source turn.
 pub fn begin(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.authority.is_some()||self.issuer.is_some()||!self.frame.has_no_retained_custody(){return Err(fault())}let issuer=effect.work_source_turn().ok_or_else(fault)?.issuer();let d=Self::authority_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.authority=Some(OriginalEffectAuthority::new(SelectionProducer));self.issuer=Some(issuer);Ok(Some(progress(d.copy_bytes)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ⏳ Reports the actual native frame requiring continuation or settlement.
 pub fn pending(&self)->bool{self.frame.has_pending_recovery()}
 pub fn pending_demand(&self)->Option<RetirementDemand>{self.frame.pending_demand()}
 pub fn pending_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{self.frame.pending_recovery().map(semio_framework_value::native_decoding::construction::NativeRecoveryLoan::Value)}
 /// ⏭ Drives or recovers the same original selection action and its native receipt.
 pub fn advance(&mut self,owner:&mut SharedCellSelection,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,mutation:RetainedCloneRef<'_,XlsxMutation>,maximum:usize,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectPoll<ValueError>,ValueError>{
  if self.authority.is_none()||!owner.matches_sources(snapshot,mutation){return Err(fault())}
  let (d,w)=match self.frame.pending_request(){Some(request)=>request,None=>owner.advance_quote::<XlsxMutation>(maximum)?};
  if w==0{return Ok(NativeReceivingEffectPoll::Pending{work:0})}
  let authority=self.authority.as_mut().ok_or_else(fault)?;
  control.receive_original_effect(d,w,&mut self.frame,authority,|_,effect,authority,action|{
   let source=effect.work_source_turn();let maximum=usize::try_from(w).unwrap_or(usize::MAX);
   authority.drive(&mut SelectionCall{owner,snapshot,mutation,maximum,source},effect,action)
  })
 }
 /// 📏 Quotes return of the idle original producer authority.
 pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{if self.pending()||self.authority.as_ref().is_some_and(OriginalEffectAuthority::has_pending_action){return Err(fault())}Ok(Self::authority_demand())}
 /// ♻️ Returns the idle producer before the enclosing resident allocation is released.
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let before=effect.performed_work();let result=(||{if self.authority.is_none(){return if self.terminal_is_empty(){Ok(RetainedCloneStep::Complete(Default::default()))}else{Err(fault())}}let d=self.close_demand()?;if effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(fault())}if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let authority=self.authority.take().ok_or_else(fault)?;match authority.into_producer(){Ok(_)=>{self.issuer=None;Ok(RetainedCloneStep::Complete(progress(d.copy_bytes)))},Err(authority)=>{self.authority=Some(authority);Err(fault())}}})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn terminal_is_empty(&self)->bool{self.authority.is_none()&&self.issuer.is_none()&&self.frame.has_no_retained_custody()}
}
impl Drop for NativeSelectionDrive{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native SetCell selector retains its original action")}}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn fault()->ValueError{ValueError::invariant("native SetCell selection changed its original source or receipt")}
