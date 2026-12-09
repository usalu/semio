//! 🧵️ Preserves the selected original request handback through native receipt recovery.
use crate::request_custody::{MutationAuthority,PublicationInputCustody,Read};
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectPoll,NativeSeedTemplate},retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity,retained_clone_grant_admits}};
use semio_framework_value_snapshot_read::{ResidentOriginalSource,ResidentOriginalSourcePair};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use std::mem::{ManuallyDrop,MaybeUninit,size_of};
type First=ResidentOriginalSource<XlsxSnapshot,Read>;
type Second=ResidentOriginalSource<XlsxMutation,MutationAuthority>;
/// 🧭 Identifies the selected original authority, including independent cancellation.
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum HandbackSide{PairedSnapshot,PairedMutation,SingleSnapshot,SingleMutation}
#[derive(Clone,Copy)]
struct Flight{side:HandbackSide,first:Option<usize>,second:Option<usize>,pair:Option<usize>,body:usize,demand:RetirementDemand,work:u64}
struct HandbackProducer;
struct HandbackCall<'a>{custody:&'a mut PublicationInputCustody,first:Option<&'a mut First>,second:Option<&'a mut Second>,pair:Option<&'a mut ResidentOriginalSourcePair>,flight:Flight,source:Option<OriginalSourceTurnIdentity>}
impl OriginalEffectProducer for HandbackProducer{
 type Output=RetainedCloneStep;
 type Failure=OriginalRetirementFailure;
 type Context<'a,'b>=HandbackCall<'a> where 'b:'a;
 fn validate_context<'a,'b>(&self,context:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{validate(context.flight,context.first.as_deref(),context.second.as_deref(),context.pair.as_deref())}
 fn source_turn<'a,'b>(&self,context:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{context.source}
 fn receive<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{run(context,effect,reply,false)}
 fn recover<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{run(context,effect,reply,true)}
}
fn validate(flight:Flight,first:Option<&First>,second:Option<&Second>,pair:Option<&ResidentOriginalSourcePair>)->Result<(),ValueError>{if flight.first!=first.map(|p|p as *const _ as usize)||flight.second!=second.map(|p|p as *const _ as usize)||flight.pair!=pair.map(|p|p as *const _ as usize){return Err(fault())}Ok(())}
fn run<'r>(context:&mut HandbackCall<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{match context.flight.side{
 HandbackSide::PairedSnapshot=>context.custody.handback_snapshot_into(context.pair.as_deref_mut().ok_or_else(fault)?,context.first.as_deref_mut().ok_or_else(fault)?,context.second.as_deref().ok_or_else(fault)?,context.flight.body,effect,reply,recover),
 HandbackSide::PairedMutation=>context.custody.handback_mutation_into(context.pair.as_deref_mut().ok_or_else(fault)?,context.first.as_deref().ok_or_else(fault)?,context.second.as_deref_mut().ok_or_else(fault)?,context.flight.body,effect,reply,recover),
 HandbackSide::SingleSnapshot=>context.custody.cancel_snapshot_handback_into(context.first.as_deref_mut().ok_or_else(fault)?,context.flight.body,effect,reply,recover),
 HandbackSide::SingleMutation=>context.custody.cancel_mutation_handback_into(context.second.as_deref_mut().ok_or_else(fault)?,context.flight.body,effect,reply,recover),
}}
/// 🪑️ Retains the exact handback selection and its native receipt until paid release.
pub struct NativeHandbackDrive{frame:NativeReceivingEffect<OriginalRetirementFailure>,authority:Option<OriginalEffectAuthority<HandbackProducer>>,issuer:Option<OriginalSourceTurnIssuerIdentity>,flight:Option<Flight>}
impl NativeHandbackDrive{
 const VACANT:ManuallyDrop<Self>=ManuallyDrop::new(Self{frame:NativeReceivingEffect::empty(),authority:None,issuer:None,flight:None});
 unsafe fn seed(target:*mut MaybeUninit<Self>,offset:usize,count:usize){unsafe{std::ptr::copy_nonoverlapping((&Self::VACANT as *const ManuallyDrop<Self>).cast::<MaybeUninit<u8>>().add(offset),target.cast::<MaybeUninit<u8>>().add(offset),count)}}
 pub fn seed_template()->NativeSeedTemplate<Self>{unsafe{NativeSeedTemplate::new("xlsx.handback-native",Self::seed)}}
 pub fn authority_demand()->RetirementDemand{fixed(size_of::<OriginalEffectAuthority<HandbackProducer>>()+size_of::<Option<OriginalEffectAuthority<HandbackProducer>>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>())}
 pub fn begin(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.authority.is_some()||self.issuer.is_some()||self.flight.is_some()||!self.frame.has_no_retained_custody(){return Err(fault())}let issuer=effect.work_source_turn().ok_or_else(fault)?.issuer();let d=Self::authority_demand();if !pay(effect,d)?{return Ok(None)}self.authority=Some(OriginalEffectAuthority::new(HandbackProducer));self.issuer=Some(issuer);Ok(Some(progress(d.copy_bytes)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 fn check(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.issuer.is_none()||effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(fault())}Ok(())}
 pub fn select_demand()->RetirementDemand{fixed(size_of::<Option<Flight>>())}
 /// 📍 Freezes the exact action, source allocations and its original demand before native work.
 pub fn select(&mut self,side:HandbackSide,first:Option<&First>,second:Option<&Second>,pair:Option<&ResidentOriginalSourcePair>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{self.check(effect)?;if self.flight.is_some()||self.frame.has_pending_recovery()||self.authority.as_ref().is_none_or(OriginalEffectAuthority::has_pending_action){return Err(fault())}let(demand,work)=match side{HandbackSide::PairedSnapshot if first.is_some()&&second.is_some()&&pair.is_some()=>first.ok_or_else(fault)?.handback_quote(body)?,HandbackSide::PairedMutation if first.is_some()&&second.is_some()&&pair.is_some()=>second.ok_or_else(fault)?.handback_quote(body)?,HandbackSide::SingleSnapshot if first.is_some()&&second.is_none()&&pair.is_none()=>first.ok_or_else(fault)?.handback_quote(body)?,HandbackSide::SingleMutation if first.is_none()&&second.is_some()&&pair.is_none()=>second.ok_or_else(fault)?.handback_quote(body)?,_=>return Err(fault())};if work==0{return Err(fault())}let d=Self::select_demand();if !pay(effect,d)?{return Ok(None)}self.flight=Some(Flight{side,first:first.map(|p|p as *const _ as usize),second:second.map(|p|p as *const _ as usize),pair:pair.map(|p|p as *const _ as usize),body,demand,work});Ok(Some(progress(d.copy_bytes)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn pending(&self)->bool{self.frame.has_pending_recovery()}
 pub fn pending_demand(&self)->Option<RetirementDemand>{self.frame.pending_demand()}
 pub fn pending_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{self.frame.pending_recovery().map(semio_framework_value::native_decoding::construction::NativeRecoveryLoan::Retirement)}
 /// ⏭ Drives or recovers the exact selected action and its native Post.
 pub fn advance(&mut self,custody:&mut PublicationInputCustody,mut first:Option<&mut First>,mut second:Option<&mut Second>,mut pair:Option<&mut ResidentOriginalSourcePair>,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{let flight=self.flight.ok_or_else(fault)?;validate(flight,first.as_deref(),second.as_deref(),pair.as_deref())?;let authority=self.authority.as_mut().ok_or_else(fault)?;control.receive_original_effect(flight.demand,flight.work,&mut self.frame,authority,|_,effect,authority,action|{let source=effect.work_source_turn();authority.drive(&mut HandbackCall{custody,first:first.take(),second:second.take(),pair:pair.take(),flight,source},effect,action)})}
 /// ♻️ Clears the selected action only after the actual native frame and producer settle.
 pub fn clear_selection(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{self.check(effect)?;if self.frame.has_pending_recovery()||self.authority.as_ref().is_none_or(OriginalEffectAuthority::has_pending_action){return Err(fault())}if self.flight.is_none(){return Ok(None)}let d=Self::select_demand();if !pay(effect,d)?{return Ok(None)}self.flight=None;Ok(Some(progress(d.copy_bytes)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ♻️ Retires the idle producer before its native backing is released.
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let before=effect.performed_work();let result=(||{if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}self.check(effect)?;if self.flight.is_some()||self.frame.has_pending_recovery()||self.authority.as_ref().is_none_or(OriginalEffectAuthority::has_pending_action){return Err(fault())}let d=Self::authority_demand();if !pay(effect,d)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let authority=self.authority.take().ok_or_else(fault)?;match authority.into_producer(){Ok(_)=>{self.issuer=None;Ok(RetainedCloneStep::Complete(progress(d.copy_bytes)))},Err(authority)=>{self.authority=Some(authority);Err(fault())}}})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn terminal_is_empty(&self)->bool{self.authority.is_none()&&self.issuer.is_none()&&self.flight.is_none()&&self.frame.has_no_retained_custody()}
}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn pay(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=1&&effect.performed(1)?)}
impl Drop for NativeHandbackDrive{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native publication handback retains its original action")}}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn fault()->ValueError{ValueError::invariant("native publication handback changed its selected original action")}
