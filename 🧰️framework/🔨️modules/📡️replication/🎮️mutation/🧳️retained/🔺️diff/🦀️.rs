//! 🔺️ The required central retained diff owner separates immutable preflight from authorized unpublished commit.
use semio_framework_replication_retained_field::{retained_routed,conclude,retained_mutation_demand_fits,binding_demand,settle_value};
use semio_framework_replication_retained_field::field::{Done,Flight,Reply};
use semio_framework_mutation_diff::{ApplyCapability,MutationDiff};
use semio_framework_replication_mutation::MutationMessage;
use semio_framework_replication_mutation::Severity;
use semio_framework_replication_mutation_messages::MutationMessageLedgerRetirement;
use semio_framework_value::{OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneBinding,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,admit_retained_clone_progress,admit_retained_clone_close}};
use std::mem::{size_of,ManuallyDrop};
use semio_framework_value_native_owned::native_decoding::OriginalConstructionPostProof;

/// 🧬️ A typed technology diff supplies its mandatory retained central apply cursor.
pub trait RetainedDiff<P>:MutationDiff<P>+semio_framework_value::retirement::RetireOwned+Send+Sync+'static{
 type Apply:RetainedDiffApply<P,Self>;
}
/// 🪡️ Native ordered fragments carry application ownership without claiming an independent root algebra.
pub trait RetainedDiffFragment<P>:semio_framework_value::retirement::RetireOwned+Send+Sync+Sized+'static{
 type FragmentApply:RetainedDiffApply<P,Self>;
}
impl<P,D:RetainedDiff<P>> RetainedDiffFragment<P> for D{type FragmentApply=D::Apply;}
/// 🚦️ Original preflight diagnostics remain in the cursor until their physical receipt is admitted.
pub enum RetainedDiffPreflightAdvance{Progress(RetainedCloneProgress),Ready(RetainedCloneProgress,bool)}
impl RetainedDiffPreflightAdvance{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(value)|Self::Ready(value,_)=>*value}}}
/// 🧾️ The original admitted or refused preflight rows transfer once before inversion and commit.
pub enum RetainedDiffPreflightStep{Progress(RetainedCloneProgress),Admitted(RetainedCloneProgress,Vec<MutationMessage>),Refused(RetainedCloneProgress,Vec<MutationMessage>)}
impl RetainedDiffPreflightStep{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(value)|Self::Admitted(value,_)|Self::Refused(value,_)=>*value}}}

/// 🆚️ Required typed diff plan keeps original D immutable and stages only its authored fragments.
/// Preflight borrows post read-only and resolves every fallible reference before completion.
/// Commit starts only after explicit central preflight admission and consumes staged fields.
/// Semantic refusal occurs before writes; resource failure after commit poisons unpublished post.
/// Every frontier remains closeable without altering or destroying the original diff source.
pub trait RetainedDiffApply<P,D:RetainedDiffFragment<P>>:Send+'static{
 fn new()->Self;
 fn preflight_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>;
 fn preflight_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>;
 fn preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>;
 /// 🎛️ Quotes a preflight turn that owns its own original native Work action.
 fn preflight_control_demand(&self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:usize,_:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{Ok(None)}
 /// 🧭 Advances the selected native action after the enclosing effect has settled.
 fn advance_preflight_control(&mut self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:usize,_:u64,_:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<(),ValueError>{Err(ValueError::invariant("typed diff has no native preflight turn"))}
 /// 📩️ Quotes an opened native preflight action that must settle before retirement.
 fn pending_preflight_close_demand(&self)->Option<RetirementDemand>{None}
 /// 🛟 Recovers the already-owned preflight action through its original control.
 fn recover_preflight_close(&mut self,_:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<'_, '_>)->Result<RetainedCloneProgress,ValueError>{Err(ValueError::invariant("typed diff has no resident native preflight action"))}
 fn take_messages(&mut self)->Vec<MutationMessage>;
 fn commit_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&P,body:usize)->Result<RetirementDemand,ValueError>;
 fn commit_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&P,body:usize)->Result<u64,ValueError>;
 fn commit(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability)->OriginalRetirementOutcome;
 /// 🧾️ Quotes the separately funded receipt acknowledgement for the selected commit step.
 fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{None}
 /// ⏳️ Reports whether a physical edit actually recorded a Post that still needs acknowledgement.
 fn commit_post_pending(&self)->bool{false}
 /// ✅️ Records the exact original Post once before the next commit step or publication. On recovery, return the recorded progress for the same Post without applying it again. Default progress leaves the same Post pending and all acknowledgement state untouched.
 fn acknowledge_commit_post(&mut self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:&mut P,_:&OriginalConstructionPostProof<'_>,_:&mut RetainedAllocationEffect<'_>,_:bool)->Result<RetainedCloneProgress,ValueError>{
  Err(ValueError::invariant("typed diff commit has no Post acknowledgement"))
 }
 fn commit_requires_reply(&self)->bool{false}
 fn commit_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{if recover{return Err(ValueError::invariant("synchronous typed diff commit cannot recover"))}Ok(reply.complete(self.commit(diff,original,post,effect,capability).result))}
 fn commit_requires_original_birth(&self)->bool{false}
 fn commit_requires_original_control(&self)->bool{false}
 fn commit_original_birth_step(&mut self,_:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("typed diff commit has no original Birth").into()),work:0})}
 fn commit_original_reply<'r>(&mut self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:&mut P,_:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability,reply:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{Ok(reply.complete(Err(ValueError::invariant("typed diff commit has no original control").into())))}
 fn begin_close(&mut self);
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>;
 fn requires_original_birth(&self)->bool{false}
 fn requires_original_control(&self)->bool{false}
 fn close_original_birth_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"typed diff plan has no original Birth quote"))}
 fn close_original_birth_step(&mut self,_:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("typed diff plan has no original Birth").into()),work:0})}
 fn close_reply<'r>(&mut self,original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>;
 fn terminal_is_empty(&self)->bool;
}

/// 🧳️ Immutable original diff/base aliases and a fixed typed plan precede every central write.
pub struct RetainedDiffOwner<P,D:RetainedDiffFragment<P>>{
 apply:ManuallyDrop<Option<Box<D::FragmentApply>>>,
 diff:Option<RetainedCloneBinding>,
 original:Option<RetainedCloneBinding>,
 post_identity:Option<(u64,usize,usize,usize)>,
 admitted:bool,
 refused:bool,
 finished:bool,
 closing:bool,
 flight:Flight,
 pending_preflight:Option<bool>,
 messages:ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
 message_index:usize,
 message_refusal:bool,
 projected:std::marker::PhantomData<fn()->P>,
}
/// 🪪️ A borrowed preflight witness ties inversion to the exact admitted D and original base.
pub struct RetainedDiffAdmission<'a,P,D:RetainedDiffFragment<P>>{diff:RetainedCloneRef<'a,D>,original:RetainedCloneRef<'a,P>}
impl<'a,P,D:RetainedDiffFragment<P>> RetainedDiffAdmission<'a,P,D>{
 pub fn diff(&self)->RetainedCloneRef<'a,D>{self.diff}
 pub fn original(&self)->RetainedCloneRef<'a,P>{self.original}
}
impl<P,D:RetainedDiffFragment<P>> RetainedDiffOwner<P,D>{
 /// 🛡️ Only an admitted live central preflight can lend these exact inverse sources.
 pub fn inverse_admission<'a>(&self,diff:RetainedCloneRef<'a,D>,original:RetainedCloneRef<'a,P>)->Result<RetainedDiffAdmission<'a,P,D>,ValueError>{
  if !self.admitted||self.refused||self.finished||self.closing||!diff.check_binding(&self.diff)?||!original.check_binding(&self.original)?{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"inverse preparation lacks the exact live central preflight"));}
  Ok(RetainedDiffAdmission{diff,original})
 }
}
/// 📦️ Quotes the fixed required plan before any diff content or projection is inspected.
pub fn retained_diff_birth_demand<P,D:RetainedDiffFragment<P>>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<D::FragmentApply>()+2*size_of::<RetainedDiffOwner<P,D>>(),capacity_bytes:size_of::<D::FragmentApply>(),depth:1,..Default::default()}}
/// 🌱️ An unfunded constructor creates no plan, child alias or payload copy.
pub fn begin_retained_diff<P,D:RetainedDiffFragment<P>>(grant:RetainedCloneGrant,actual:&mut Option<usize>)->Result<Option<(RetainedDiffOwner<P,D>,RetainedCloneProgress)>,ValueError>{let demand=retained_diff_birth_demand::<P,D>();if !retained_mutation_demand_fits(demand,grant){return Ok(None)}if actual.is_some(){return Err(ValueError::invariant("diff plan allocation marker occupied"))}let layout=std::alloc::Layout::new::<D::FragmentApply>();let pointer=if layout.size()==0{std::ptr::NonNull::<D::FragmentApply>::dangling().as_ptr()}else{*actual=Some(0);unsafe{std::alloc::alloc(layout)}.cast::<D::FragmentApply>()};if pointer.is_null(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"diff plan allocation refused"))}if layout.size()!=0{*actual=Some(layout.size())}unsafe{pointer.write(D::FragmentApply::new())}let apply=unsafe{Box::from_raw(pointer)};Ok(Some((RetainedDiffOwner{apply:ManuallyDrop::new(Some(apply)),diff:None,original:None,post_identity:None,admitted:false,refused:false,finished:false,closing:false,flight:Default::default(),pending_preflight:None,messages:ManuallyDrop::new(None),message_index:0,message_refusal:false,projected:std::marker::PhantomData},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()})))}

impl<P,D:RetainedDiffFragment<P>> RetainedDiffOwner<P,D>{
 /// 📏️ Quotes original source capture or the next read-only typed preflight fragment.
 pub fn preflight_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  if self.closing||self.admitted||self.refused{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff preflight is already settled"));}
  if self.post_identity.is_some_and(|identity|identity!=post.reference_identity()){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff live post source or projection changed"));}
  if maximum_work_units==0{return Ok(Default::default())}
  if self.diff.is_none(){return Ok(RetirementDemand{copy_bytes:diff.binding_copy_bytes(),depth:1,..Default::default()});}
  if self.original.is_none(){return Ok(RetirementDemand{copy_bytes:original.binding_copy_bytes(),depth:1,..Default::default()});}
  if self.post_identity.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<(u64,usize,usize,usize)>>(),depth:1,..Default::default()});}
  if self.pending_preflight.is_some(){
   if let Some(messages)=self.messages.as_ref(){
    return Ok(RetirementDemand{copy_bytes:if self.message_index<messages.retained_messages().len(){size_of::<Severity>()+size_of::<usize>()+size_of::<bool>()}else{size_of::<Vec<MutationMessage>>()+size_of::<bool>()*2},depth:1,..Default::default()});
   }
   return Ok(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>()*2+size_of::<MutationMessageLedgerRetirement>(),depth:1,..Default::default()});
  }
  let mut demand=self.apply.as_ref().expect("required typed diff plan").preflight_demand(diff,original,post,body,maximum_work_units)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<bool>>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"central diff preflight parent extent overflow"))?;demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"central diff preflight parent depth overflow"))?;Ok(demand)
 }
 /// ⛽️ Quotes the exact selected original binding, diagnostic or preflight child action.
 pub fn preflight_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.preflight_demand(diff,original,post,body,maximum_work_units)?;if self.diff.is_some()&&!diff.check_binding(&self.diff)?||self.original.is_some()&&!original.check_binding(&self.original)?{return Err(ValueError::invariant("central diff preflight original source changed"))}if maximum_work_units==0{return Ok(0)}if self.diff.is_none(){let work=diff.binding_work_demand(&self.diff)?;return Ok(if work<=maximum_work_units{work}else{0})}if self.original.is_none(){let work=original.binding_work_demand(&self.original)?;return Ok(if work<=maximum_work_units{work}else{0})}if self.post_identity.is_none()||self.pending_preflight.is_some(){return Ok(1)}self.apply.as_ref().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?.preflight_work_demand(diff,original,post,body,maximum_work_units)}
 /// 🎚️ Drives an independent native preflight turn only after the actual central bindings have settled.
 pub fn advance_preflight_control(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum:u64,grant:RetainedCloneGrant,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<bool,ValueError>{
  if self.closing||self.admitted||self.refused||self.pending_preflight.is_some()||self.post_identity.is_none()||!self.flight.idle(){return Ok(false)}
  let apply=self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?;
  let Some((demand,work))=apply.preflight_control_demand(diff,original,body,maximum)? else{return Ok(false)};
  if !diff.check_binding(&self.diff)?||!original.check_binding(&self.original)?||self.post_identity!=Some(post.reference_identity()){
   return Err(ValueError::invariant("central diff native preflight source changed"))
  }
  if work<=maximum&&retained_mutation_demand_fits(demand,grant){apply.advance_preflight_control(diff,original,body,maximum,control)?;}
  Ok(true)
 }
  /// 📏 Reads the body of the original preflight callback before closure begins.
  pub fn pending_original_preflight_body(&self)->Option<usize>{if !self.closing&&self.flight.route()==Some(1){self.flight.body()}else{None}}
 /// 📩️ Quotes the selected original preflight receipt before releasing any owner.
 pub fn pending_preflight_close_demand(&self)->Option<RetirementDemand>{self.apply.as_ref()?.pending_preflight_close_demand()}
 /// 🛟 Settles the typed preflight owner while keeping the original Work delta visible to Store.
 pub fn recover_preflight_close(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>{
  let before=control.actual_work();
  let result=self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff plan is absent")).and_then(|apply|apply.recover_preflight_close(control));
  let work=control.actual_work().checked_sub(before).expect("native preflight Work cannot regress");
  RetainedWorkOutcome{result:result.map_err(Into::into),work}
 }
 /// 🔏️ Commit requires the original admitted preflight and its still-live sources.
 pub fn commit_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&P,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.admitted||self.refused||self.finished||self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff commit lacks live admitted preflight"));}
  let mut demand=self.apply.as_ref().expect("required typed diff plan").commit_demand(diff,original,post,body.saturating_sub(size_of::<bool>()))?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"central diff commit parent extent overflow"))?;demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"central diff commit parent depth overflow"))?;Ok(demand)
 }
 /// ⛽️ Quotes the selected admitted typed commit without changing its original sources.
 pub fn commit_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&P,body:usize)->Result<u64,ValueError>{self.commit_demand(diff,original,post,body)?;if !diff.check_binding(&self.diff)?||!original.check_binding(&self.original)?{return Err(ValueError::invariant("central diff commit lost original preflight bindings"))}self.apply.as_ref().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?.commit_work_demand(diff,original,post,body.saturating_sub(size_of::<bool>()))}
 /// 👶️ Reports the selected commit's original-controller Birth.
 pub fn commit_requires_original_birth(&self)->bool{!self.closing&&self.admitted&&!self.finished&&self.flight.idle()&&self.apply.as_ref().is_some_and(|a|a.commit_requires_original_birth())}
 /// 🪪️ Reports the selected or pending commit's original-controller requirement.
 pub fn commit_requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return self.flight.route()==Some(3)&&loaned} !self.closing&&self.admitted&&!self.finished&&self.apply.as_ref().is_some_and(|a|a.commit_requires_original_control())}
 /// 🛰️ Reports a commit that requires a retained reply without an original loan.
 pub fn commit_requires_reply(&self)->bool{if self.flight.route()==Some(3){return true} !self.closing&&self.admitted&&!self.finished&&self.apply.as_ref().is_some_and(|a|a.commit_requires_reply())}
 /// 📋️ Quotes the typed receipt handoff before Store opens the physical commit turn.
 pub fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{
  if self.closing||!self.admitted||self.finished||!self.flight.idle(){return None}
  self.apply.as_ref()?.commit_post_demand()
 }
 /// ⏳️ Observes the typed effect's Post frontier after native commit has run.
 pub fn commit_post_pending(&self)->bool{self.apply.as_ref().is_some_and(|apply|apply.commit_post_pending())}
 /// 🧷️ Acknowledges the settled Post on the same admitted original diff and snapshot.
 pub fn acknowledge_commit_post(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,recover:bool)->Result<RetainedCloneProgress,ValueError>{
  if self.closing||!self.admitted||!self.flight.idle()||!diff.check_binding(&self.diff)?||!original.check_binding(&self.original)?{
   return Err(ValueError::invariant("central diff Post lost its admitted commit bindings"))
  }
  self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?.acknowledge_commit_post(diff,original,post,proof,effect,recover)
 }
 /// 📏️ Borrows the body retained by an unresolved original commit.
 pub fn pending_original_commit_body(&self)->Option<usize>{if self.flight.route()==Some(3){self.flight.body()}else{None}}
 /// 🌱️ Continues commit Birth on the exact original controller.
 pub fn commit_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if !self.commit_requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("central diff commit Birth is not selected").into()),work:0})}self.apply.as_mut().expect("selected typed diff plan").commit_original_birth_step(original,grant)}
 /// ▶️ Starts the selected original-controller commit under its original effect.
 pub fn commit_original_into<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,loan:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.commit_reply(diff,original,post,None,Some(loan),body,maximum_work_units,effect,reply,false)}
 /// 🔁️ Recovers the exact pending original-controller commit.
 pub fn recover_commit_original_into<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,loan:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.commit_reply(diff,original,post,None,Some(loan),body,maximum_work_units,effect,reply,true)}
 /// ▶️ Starts a reply-driven commit without an original loan.
 pub fn commit_into<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.commit_reply(diff,original,post,None,None,body,maximum_work_units,effect,reply,false)}
 /// 🔁️ Recovers the exact pending commit without an original loan.
 pub fn recover_commit_into<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.commit_reply(diff,original,post,None,None,body,maximum_work_units,effect,reply,true)}
 /// 🪪 Starts or recovers a commit with the exact source-owner handback.
 pub fn commit_handback_into<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,handback:Option<semio_framework_value_snapshot_projection::snapshot_projection::post::OriginalPostHandback<'_>>,loan:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_reply(diff,original,post,handback,loan,body,maximum_work_units,effect,reply,recover)}
 fn commit_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,handback:Option<semio_framework_value_snapshot_projection::snapshot_projection::post::OriginalPostHandback<'_>>,loan:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if !diff.check_binding(&self.diff)?||!original.check_binding(&self.original)?{return Err(ValueError::invariant("central diff commit lost original preflight bindings").into())}
   if !self.post_identity.is_some_and(|identity|identity.2==post as *mut P as usize||handback.is_some_and(|witness|witness.matches(identity,post))){return Err(ValueError::invariant("central diff commit changed the preflight post").into())}
   if !recover{if !self.flight.idle()||(loan.is_some()&&!self.commit_requires_original_control())||(loan.is_none()&&(!self.commit_requires_reply()||self.commit_requires_original_control()))||self.commit_requires_original_birth(){return Err(ValueError::invariant("central diff original commit is not selected").into())}let demand=self.commit_demand(diff,original,post,body)?;let required=self.commit_work_demand(diff,original,post,body)?;if !retained_mutation_demand_fits(demand,grant)||required>maximum_work_units{return Ok(RetainedCloneStep::Progress(Default::default()))}}
   if grant.maximum_depth==0||grant.maximum_copy_bytes<size_of::<bool>(){return Err(ValueError::invariant("central diff commit recovery grant changed").into())}
   let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<bool>(),maximum_depth:grant.maximum_depth-1,..grant};let child_body=body.saturating_sub(size_of::<bool>());
   let step=if let Some(loan)=loan{retained_routed!(self.flight,effect,recover,3,body,maximum_work_units,Some(&mut *loan),work,|r| semio_framework_mutation_diff::diff::with_retained_apply_capability::<D,_>(diff,grant,|capability|self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff apply is absent"))?.commit_original_reply(diff,original,post,loan,child_body,maximum_work_units,&mut effect.nested(child),capability,r,false)),semio_framework_mutation_diff::diff::with_retained_apply_capability::<D,_>(diff,grant,|capability|self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff apply is absent"))?.commit_original_reply(diff,original,post,loan,child_body,maximum_work_units,&mut effect.nested(child),capability,r,true)))}else{retained_routed!(self.flight,effect,recover,3,body,maximum_work_units,None,work,|r| semio_framework_mutation_diff::diff::with_retained_apply_capability::<D,_>(diff,grant,|capability|self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff apply is absent"))?.commit_reply(diff,original,post,child_body,maximum_work_units,&mut effect.nested(child),capability,r,false)),semio_framework_mutation_diff::diff::with_retained_apply_capability::<D,_>(diff,grant,|capability|self.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff apply is absent"))?.commit_reply(diff,original,post,child_body,maximum_work_units,&mut effect.nested(child),capability,r,true)))}.map_err(|error|if work==0{error}else{let mut progress=error.retained_progress();progress.copied_bytes=progress.copied_bytes.saturating_add(size_of::<bool>());error.with_retained_progress(progress)})?;
   let mut receipt=step.progress();receipt.copied_bytes=receipt.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"central diff commit receipt overflow"))?;let receipt=admit_retained_clone_progress(grant,receipt,"retained central diff commit")?;if matches!(step,RetainedCloneStep::Complete(_)){self.finished=true;Ok(RetainedCloneStep::Complete(receipt))}else{Ok(RetainedCloneStep::Progress(receipt))}
  })();if self.closing&&self.flight.idle(){if let Some(apply)=self.apply.as_mut(){apply.begin_close()}}conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 /// 🛑️ Closure never destroys original D or P; their source issuers retain that authority.
 pub fn begin_close(&mut self){self.closing=true;if self.flight.route()!=Some(3){if let Some(apply)=self.apply.as_mut(){apply.begin_close();}}}
 /// ♻️ Staged/displaced fragments close before original aliases and the separately paid plan body.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.flight.route()==Some(3){return Err(ValueError::invariant("central diff pending commit must recover before close"))}
  let Some(apply)=self.apply.as_ref()else{return Ok(Default::default());};
  if !apply.terminal_is_empty(){return apply.close_demand(body);}
  if let Some(messages)=self.messages.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_demand(messages,body);}
  if self.original.is_some(){return binding_demand(&self.original,body);}
  if self.diff.is_some(){return binding_demand(&self.diff,body);}
  Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<D::FragmentApply>>>(),release_bytes:size_of::<D::FragmentApply>(),depth:1,..Default::default()})
 }
 /// 🪜️ Settles only funded original plan ownership and validates each child receipt before terminal release.
 /// ⛽️ Quotes the exact selected child, diagnostic, binding or body release work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff closure not started"))}let Some(apply)=self.apply.as_ref()else{return Ok(0)};if !apply.terminal_is_empty(){return apply.close_work_demand(body)}if self.messages.is_some(){return Ok(1)}if self.original.is_some(){return RetainedCloneBinding::close_work_demand(&self.original,body)}if self.diff.is_some(){return RetainedCloneBinding::close_work_demand(&self.diff,body)}Ok(1)}
 /// 👶️ Reports that the selected child Birth must run on the original controller first.
 pub fn requires_original_birth(&self)->bool{if !self.closing||!self.flight.idle(){return false}self.apply.as_ref().is_some_and(|a|!a.terminal_is_empty()&&a.requires_original_birth())}
 /// 🪪️ Reports that the selected child close needs the original controller loan.
 pub fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}self.apply.as_ref().is_some_and(|a|!a.terminal_is_empty()&&a.requires_original_control())}
 /// 📏️ Quotes the selected original-controller Birth separately from ordinary close.
 pub fn close_original_birth_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.requires_original_birth(){return Err(ValueError::invariant("central diff close Birth is not selected"))}self.apply.as_ref().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?.close_original_birth_demand(body)}
 /// 👶️ Continues the selected child Birth on the original controller.
 pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.apply.as_mut(){Some(a)=>a.close_original_birth_step(original,grant),None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("central diff Birth is not selected").into()),work:0})}}
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(None,body,effect,reply,false)}
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(None,body,effect,reply,true)}
 pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(Some(original),body,effect,reply,false)}
 pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(Some(original),body,effect,reply,true)}
 fn close_reply<'r>(&mut self,mut original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
  if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff closure not started").into())}
  if !recover{
   if !self.flight.idle(){return Err(ValueError::invariant("central diff close requires recovery").into())}
   let demand=self.close_demand(body)?;if self.apply.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
   if self.requires_original_birth(){return Err(ValueError::invariant("central diff Birth must settle before effect").into())}
   if self.requires_original_control()&&original.is_none(){return Err(ValueError::invariant("central diff close requires original controller").into())}
   let apply=self.apply.as_ref().ok_or_else(||ValueError::invariant("original required diff plan is absent"))?;
   if apply.terminal_is_empty(){
    if let Some(messages)=self.messages.as_mut(){let turn=messages.close_step(grant);work+=u128::from(messages.last_turn_work());let step=turn?;if messages.terminal_is_empty(){*self.messages=None}return Ok(RetainedCloneStep::Progress(step.progress()))}
    if self.original.is_some(){let turn=RetirementPollExit::settled(RetainedCloneBinding::close_one(&mut self.original,body,effect))?;work+=turn.work;return Ok(RetainedCloneStep::Progress(turn.result?.progress()))}if self.diff.is_some(){let turn=RetirementPollExit::settled(RetainedCloneBinding::close_one(&mut self.diff,body,effect))?;work+=turn.work;return Ok(RetainedCloneStep::Progress(turn.result?.progress()))}
    work+=1;drop(self.apply.take());return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
   }
  }
  let looped=match self.flight.loaned(){Some(loaned)=>loaned,None=>self.apply.as_ref().is_some_and(|a|a.requires_original_control())};
  let loan=if looped{original.as_deref_mut()}else{None};
  let missing=||ValueError::invariant("central diff original controller missing");
  let step=retained_routed!(self.flight,effect,recover,1,body,0,loan,work,|r| self.apply.as_mut().ok_or_else(missing)?.close_reply(if looped{original.as_deref_mut()}else{None},body,effect,r,false),self.apply.as_mut().ok_or_else(missing)?.close_reply(if looped{original.as_deref_mut()}else{None},body,effect,r,true))?;
  let apply=self.apply.as_ref().ok_or_else(missing)?;let step=admit_retained_clone_close(grant,step,apply.terminal_is_empty(),"retained central diff child closure")?;Ok(RetainedCloneStep::Progress(step.progress()))
 })();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 🫙️ Original aliases and the typed plan body have all settled.
 pub fn terminal_is_empty(&self)->bool{self.apply.is_none()&&self.diff.is_none()&&self.original.is_none()&&self.messages.is_none()&&self.flight.idle()}
}

/// 📖️ Central read-only preflight admits receipts before transferring original diagnostics or authorizing inversion.
pub fn preflight_retained_diff_into<'r,P,D:RetainedDiffFragment<P>>(owner:&mut RetainedDiffOwner<P,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightStep>)->Result<Done<'r,RetainedDiffPreflightStep>,ValueError>{preflight_reply(owner,diff,original,post,body,maximum_work_units,effect,receiving,reply,false)}
/// 🔁️ Recovers the same pending typed plan preflight action.
pub fn recover_preflight_retained_diff_into<'r,P,D:RetainedDiffFragment<P>>(owner:&mut RetainedDiffOwner<P,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightStep>)->Result<Done<'r,RetainedDiffPreflightStep>,ValueError>{preflight_reply(owner,diff,original,post,body,maximum_work_units,effect,receiving,reply,true)}
fn preflight_reply<'r,P,D:RetainedDiffFragment<P>>(owner:&mut RetainedDiffOwner<P,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:RetainedCloneRef<'_,P>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightStep>,recover:bool)->Result<Done<'r,RetainedDiffPreflightStep>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedDiffPreflightStep,RetirementPollExit>=(||{
 if !recover{
  if !owner.flight.idle(){return Err(ValueError::invariant("central diff preflight requires recovery").into())}
  let selected=owner.preflight_work_demand(diff,original,post,body,maximum_work_units)?;if selected==0{return Ok(RetainedDiffPreflightStep::Progress(Default::default()))}let demand=owner.preflight_demand(diff,original,post,body,maximum_work_units)?;if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedDiffPreflightStep::Progress(Default::default()));}
  let turn=diff.bind(&mut owner.diff,effect);work+=turn.work;if let Some(progress)=turn.result?{return Ok(RetainedDiffPreflightStep::Progress(progress));}
  let turn=original.bind(&mut owner.original,effect);work+=turn.work;if let Some(progress)=turn.result?{return Ok(RetainedDiffPreflightStep::Progress(progress));}
  if owner.post_identity.is_none(){work+=1;owner.post_identity=Some(post.reference_identity());return Ok(RetainedDiffPreflightStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
  if let Some(requested)=owner.pending_preflight{work+=1;
   let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
   if owner.messages.is_none(){let messages=owner.apply.as_mut().expect("original typed diff plan").take_messages();*owner.messages=Some(MutationMessageLedgerRetirement::new(String::new(),messages));return Ok(RetainedDiffPreflightStep::Progress(receipt));}
   let messages=owner.messages.as_mut().expect("original preflight diagnostic ledger");
   if let Some(message)=messages.retained_messages().get(owner.message_index){owner.message_refusal|=matches!(message.level,Severity::Error|Severity::Fatal);owner.message_index+=1;return Ok(RetainedDiffPreflightStep::Progress(receipt));}
   owner.admitted=requested&&!owner.message_refusal;owner.refused=!owner.admitted;
   let remaining=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<bool>()*2,..grant};let(rows,_)=messages.take_messages_controlled(remaining)?.expect("admitted original preflight message transfer");
   return Ok(if owner.admitted{RetainedDiffPreflightStep::Admitted(receipt,rows)}else{RetainedDiffPreflightStep::Refused(receipt,rows)});
  }
 }
 let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<Option<bool>>(),maximum_depth:grant.maximum_depth-1,..grant};let before=work;
 let result=retained_routed!(owner.flight,effect,recover,1,body,maximum_work_units,None,work,|r| owner.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?.preflight_reply(diff,original,post,body,maximum_work_units,&mut effect.nested(child),receiving,r,false),owner.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff plan is absent"))?.preflight_reply(diff,original,post,body,maximum_work_units,&mut effect.nested(child),receiving,r,true));
 let step=result.map_err(|error|{if work==before{return error}let mut receipt=error.retained_progress();receipt.copied_bytes=receipt.copied_bytes.saturating_add(size_of::<Option<bool>>());error.with_retained_progress(receipt)})?;let mut receipt=step.progress();receipt.copied_bytes=receipt.copied_bytes.checked_add(size_of::<Option<bool>>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"central diff preflight receipt overflow"))?;let receipt=admit_retained_clone_progress(grant,receipt,"retained central diff preflight")?;
 Ok(match step{RetainedDiffPreflightAdvance::Progress(_)=>RetainedDiffPreflightStep::Progress(receipt),RetainedDiffPreflightAdvance::Ready(_,admitted)=>{owner.pending_preflight=Some(admitted);RetainedDiffPreflightStep::Progress(receipt)}})
})();conclude(effect,base,result,work,RetainedDiffPreflightStep::progress,reply)
}
/// 🔑️ Only the shared central applier issues capability after original preflight and inverse preparation.
pub fn commit_retained_diff<P,D:RetainedDiffFragment<P>>(owner:&mut RetainedDiffOwner<P,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,P>,post:&mut P,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementOutcome{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,OriginalRetirementFailure>=(||{
 if !owner.flight.idle()||owner.commit_requires_original_birth()||owner.commit_requires_original_control()||owner.commit_requires_reply(){return Err(ValueError::invariant("central diff commit requires original controller or recovery").into())}
 let demand=owner.commit_demand(diff,original,post,grant.maximum_copy_bytes)?;if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
 let turn=diff.bind(&mut owner.diff,effect);work+=turn.work;if turn.result?.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff commit lost original preflight bindings").into())}let turn=original.bind(&mut owner.original,effect);work+=turn.work;if turn.result?.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"central diff commit lost original preflight bindings").into())}
 let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<bool>(),maximum_depth:grant.maximum_depth-1,..grant};let turn=semio_framework_mutation_diff::diff::with_retained_apply_capability::<D,_>(diff,grant,|capability|{let apply=owner.apply.as_mut().ok_or_else(||ValueError::invariant("original typed diff apply is absent"))?;Ok(apply.commit(diff,original,post,&mut effect.nested(child),capability))})?;work+=turn.work;let step=turn.result.map_err(|error|if turn.work==0{error}else{let mut progress=error.retained_progress();progress.copied_bytes=progress.copied_bytes.saturating_add(size_of::<bool>());error.with_retained_progress(progress)})?;let mut receipt=step.progress();receipt.copied_bytes=receipt.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"central diff commit receipt overflow"))?;let receipt=admit_retained_clone_progress(grant,receipt,"retained central diff commit")?;if matches!(step,RetainedCloneStep::Complete(_)){owner.finished=true;Ok(RetainedCloneStep::Complete(receipt))}else{Ok(RetainedCloneStep::Progress(receipt))}
})();settle_value(effect,base,result,work,|step|step.progress())}
impl<P,D:RetainedDiffFragment<P>> Drop for RetainedDiffOwner<P,D>{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"retained central diff requires complete typed plan and original alias closure");if empty{unsafe{ManuallyDrop::drop(&mut self.apply);ManuallyDrop::drop(&mut self.messages);}}}}

#[path="🪢️sequence/🦀️.rs"]
mod sequence;
pub use sequence::RetainedDiffSequence;
