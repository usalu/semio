//! 🌱️ Original authored defaults, canonical Pack bytes and native Store initialization share one retained caller.
use semio_os_kernel as store;
use semio_os_kernel as protocol;
use semio_os_kernel as pack;
use semio_framework_value::{RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
/// 🏠️ One caller-owned construction frame, its causes and their retirement survive every interrupted birth.
#[derive(Default)]
pub struct OriginalStoreBirth{admission:semio_framework_job::OriginalConstructionAdmission,failure:Option<semio_framework_job::OriginalConstructionFailure>,active:Option<Box<dyn store::ErasedSnapshotRetirement>>,clone:Option<(semio_framework_value::SharedUtf8,RetainedCloneProgress)>}
impl OriginalStoreBirth{
 pub fn terminal_is_empty(&self)->bool{self.admission.terminal_is_empty()&&self.failure.is_none()&&self.active.is_none()&&self.clone.is_none()}
 /// 🎭️ Leases the actor text once under the caller's own effect and stashes it for the next construction; `false` while the turn cannot fund it.
 pub fn lease_actor(&mut self,actor:&protocol::ActorId,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.clone.is_some(){return Ok(true)}let grant=cx.retained_grant();match cx.with_original_effect(grant,|_,effect|actor.0.admit_clone(effect))?{Some((turn,performed))=>{cx.consume_work(performed);self.clone=Some(turn.result?);Ok(true)},None=>Ok(false)}}
 /// 🎭️ Hands the stashed actor lease to one construction.
 pub fn take_actor(&mut self)->Option<(semio_framework_value::SharedUtf8,RetainedCloneProgress)>{self.clone.take()}
 /// 🎭️ Returns an actor lease a refused construction did not consume.
 pub fn restore_actor(&mut self,lease:Option<(semio_framework_value::SharedUtf8,RetainedCloneProgress)>){if lease.is_some(){self.clone=lease}}
 fn status(&mut self,cx:&mut StepContext<'_>,status:semio_framework_job::OriginalConstructionStatus)->Result<bool,OriginalTurnFailure>{
  match status{
   semio_framework_job::OriginalConstructionStatus::Pending=>Ok(false),
   semio_framework_job::OriginalConstructionStatus::Ready=>self.admission.reset_step(cx),
   semio_framework_job::OriginalConstructionStatus::Failed=>{self.admission.take_failure_into_step(&mut self.failure,cx)?;Err(invalid("original Store construction failed; its complete causes are retained").into())}
  }
 }
 /// 🏛️ The resident admission a settled construction of the same owner continues over across turns.
 pub fn resident(&mut self)->&mut semio_framework_job::OriginalConstructionAdmission{&mut self.admission}
 /// 🏗️ Admits one construction; `true` only once its candidate is ready and the frame is reset.
 pub fn built<O>(&mut self,cx:&mut StepContext<'_>,output:&mut Option<O>,demand:OriginalConstructionDemand,construct:impl FnOnce()->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{
  let status=admit_original_construction(cx,output,&mut self.admission,demand,1,|_,_|semio_framework_value::RetainedWorkOutcome{result:construct(),work:1})?;self.status(cx,status)
 }
 /// 🏗️ [`Self::built`] for a constructor that reads the original receiving identities.
 pub fn built_with<O>(&mut self,cx:&mut StepContext<'_>,output:&mut Option<O>,demand:OriginalConstructionDemand,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_,'_>)->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{
  let status=admit_original_construction(cx,output,&mut self.admission,demand,1,|scope,_|semio_framework_value::RetainedWorkOutcome{result:construct(scope),work:1})?;self.status(cx,status)
 }
 /// 🧬️ Admits the actor lease alias once under its own funded effect so a later construction consumes it; `false` while unfunded.
 pub fn stash_actor(&mut self,actor:&protocol::ActorId,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.clone.is_some(){return Ok(true)}
  let grant=cx.retained_grant();
  match cx.with_original_effect(grant,|_,effect|actor.0.admit_clone(effect))?{Some((turn,performed))=>{cx.consume_work(performed);self.clone=Some(turn.result?);Ok(true)},None=>Ok(false)}
 }
 /// 🏗️ [`Self::built`] for a constructor that consumes the stashed actor lease alias; an unconsumed alias stays stashed.
 pub fn built_actor<O>(&mut self,cx:&mut StepContext<'_>,output:&mut Option<O>,demand:OriginalConstructionDemand,construct:impl FnOnce(semio_framework_value::SharedUtf8)->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{
  let mut stashed=self.clone.take();
  let ready=self.built(cx,output,demand,||{let(actor,_)=stashed.take().ok_or_else(||invalid("original construction lost its stashed actor"))?;construct(actor)});
  if stashed.is_some(){self.clone=stashed}
  ready
 }
 /// ♻️ Retires the frame, then its retained causes, one funded step per call.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.admission.failure_untaken()&&self.admission.take_failure_into_step(&mut self.failure,cx)?{return Ok(false)}
  if let Some(active)=self.active.as_ref(){let d=store::os_store::snapshot_read::artifact_retirement_box_demands(active,cx.retained_grant().maximum_copy_bytes)?;retired_effect(cx,d,|effect|store::os_store::snapshot_read::settle_close_poll(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.active,effect.grant().maximum_copy_bytes,effect)))?;return Ok(false)}
  if self.failure.is_some(){let d=store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.failure)?;retired_effect(cx,d,|effect|store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.failure,&mut self.active,effect).result)?;return Ok(false)}
  if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(self.terminal_is_empty())}
  if let Some((actor,progress))=self.take_actor(){
   let mut lease=Some(actor);
   let step=store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&lease).map_err(OriginalTurnFailure::from).and_then(|d|{
    retired_effect(cx,d,|effect|store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut lease,&mut self.active,effect).result)
   });
   self.restore_actor(lease.map(|actor|(actor,progress)));
   step?;
  }
  Ok(self.terminal_is_empty())
 }
}
fn retired_effect(cx:&mut semio_framework_job::StepContext<'_>,demand:semio_framework_value::RetirementDemand,advance:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneStep,semio_framework_value::ValueError>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=advance(effect);let work=effect.performed_work().max(u128::from(result.as_ref().is_ok_and(|step|step.progress()!=Default::default())));semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:result.map_err(semio_framework_value::OriginalRetirementFailure::from),work})})}
fn retired(cx:&mut semio_framework_job::StepContext<'_>,demand:semio_framework_value::RetirementDemand,advance:impl FnOnce(semio_framework_value::RetainedCloneGrant)->Result<semio_framework_value::RetainedCloneStep,semio_framework_value::ValueError>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{semio_framework_job::close_original_retained_step(cx,demand,|grant|semio_framework_value::RetainedWorkOutcome{result:advance(grant),work:1})}
/// 🏭️ A concrete lane declares its initial state, exact native Pack source and installed Store catalog.
pub trait OriginalStoreGenesisOwner:'static{
 type State:semio_framework_value::retirement::RetireOwned+store::StoreState;
 type Mutation:semio_framework_value::retirement::RetireOwned+store::ArtifactCanonicalJsonTree+store::StoreMutationFor<Self::State>;
 type Catalog:store::os_store::document_store_owners::DocumentStoreOwnerProducer<Self::State,Self::Mutation>;
 type Initial:OriginalStoreInitialSource<Self::State>;
 const SCHEMA:&'static str;
 const MAXIMUM_INITIAL_PACK_BYTES:usize;
 fn pack_envelope_id()->Option<&'static str>{None}
 fn artifact_dialect()->Option<semio_framework_artifact_reference::Dialect>{None}
 fn identity_parts<'a>(label:&'a str)->[&'a str;4];
 fn history_shape()->protocol::HistoryShape{protocol::HistoryShape::Document}
 fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),ValueError>;
}
/// 🧳️ A concrete initial State producer retains its real receiver, fields and source authority until handoff and original closure.
pub trait OriginalStoreInitialSource<P>:Send+'static{
 fn admit(cx:&mut StepContext<'_>,birth:&mut OriginalStoreBirth,output:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure> where Self:Sized;
 fn advance(&mut self,cx:&mut StepContext<'_>,output:&mut Option<P>)->Result<bool,OriginalTurnFailure>;
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<RetainedCloneStep,OriginalTurnFailure>;
 fn terminal_is_empty(&self)->bool;
 fn boxed_release_demands()->RetirementDemand where Self:Sized;
}
/// 📐️ Only a genuinely fixed authored source opts into this finite single-birth vocabulary.
pub trait OriginalFixedStoreInitial:Send+'static{
 type State;
 fn initial_state_demands()->Result<RetirementDemand,ValueError>;
 fn initial_state(grant:RetainedCloneGrant)->Result<(Self::State,RetainedCloneProgress),ValueError>;
}
/// 🌱️ A fixed producer still owns its original frame, binding and handoff through cancellation.
pub struct FixedStoreInitial<S:OriginalFixedStoreInitial>{binding:OriginalSourceBinding,decoder:(semio_framework_value_native_owned::NativeAllocationIdentity,u64),ready:bool,closing:bool,birth:OriginalStoreBirth,source:std::marker::PhantomData<fn()->S>}
impl<S:OriginalFixedStoreInitial> OriginalStoreInitialSource<S::State> for FixedStoreInitial<S>{
 fn admit(cx:&mut StepContext<'_>,birth:&mut OriginalStoreBirth,output:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{let d=RetirementDemand{copy_bytes:2*size_of::<Self>(),capacity_bytes:size_of::<Self>(),depth:1,..Default::default()};let binding=OriginalSourceBinding::borrow(cx);let ready=birth.built_with(cx,output,construction(d),|control|{let decoder=(control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(||invalid("fixed initial source requires its original receiving owner"))?);Ok((Box::new(Self{binding,decoder,ready:false,closing:false,birth:Default::default(),source:std::marker::PhantomData}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()}))})?;Ok(ready&&output.is_some())}
 fn advance(&mut self,cx:&mut StepContext<'_>,output:&mut Option<S::State>)->Result<bool,OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder)||self.closing||output.is_some(){return Err(invalid("fixed initial State source changed its original caller or destination").into())}if self.ready{return Ok(true)}let mut d=S::initial_state_demands()?;d.copy_bytes=d.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(||invalid("fixed State handoff extent overflow"))?;let grant=cx.retained_grant();let ready=self.birth.built(cx,output,construction(d),||{let(value,mut progress)=S::initial_state(grant)?;self.ready=true;progress.copied_bytes+=size_of::<bool>();Ok((value,progress))})?;Ok(ready&&output.is_some())}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(if self.closing{Default::default()}else{fixed(size_of::<bool>())})}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<RetainedCloneStep,OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid("fixed initial State closure changed its original caller").into())}if !self.birth.terminal_is_empty(){let before=cx.retained_progress();self.birth.close_step(cx)?;return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}let d=self.close_demands(0)?;let step=retired(cx,d,|_|{if self.closing{return Ok(RetainedCloneStep::Complete(Default::default()))}self.closing=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})}
 fn terminal_is_empty(&self)->bool{self.closing&&self.birth.terminal_is_empty()}
 fn boxed_release_demands()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Box<Self>>>(),release_bytes:size_of::<Self>(),depth:1,..Default::default()}}
}
impl<S:OriginalFixedStoreInitial> Drop for FixedStoreInitial<S>{fn drop(&mut self){assert!(std::thread::panicking()||self.closing&&self.birth.terminal_is_empty(),"fixed initial State source requires original closure before its frame release")}}

type Initialization<O>=store::ArtifactStoreReplayInitializer<<O as OriginalStoreGenesisOwner>::State,<O as OriginalStoreGenesisOwner>::Mutation,<O as OriginalStoreGenesisOwner>::Catalog>;
type NativeStore<O>=store::ArtifactStore<<O as OriginalStoreGenesisOwner>::State,<O as OriginalStoreGenesisOwner>::Mutation>;
use semio_framework_job::{StepContext,OriginalTurnFailure,OriginalSourceBinding,OriginalConstructionDemand,admit_original_construction,JobOutcomeDescriptorSlot,JobOutcomeKind,close_original_retained_step};
use semio_framework_value::retirement::RetireOwned;
use std::mem::{size_of,ManuallyDrop};
use store::ArtifactStoreInitializationAuthority;
use pack::record::BorrowedPackDocumentCursor;
#[derive(semio_framework_value::RetireOwned)]
struct Sources<P:RetireOwned+Send+Sync+'static>{window:Option<String>,schema:Option<String>,id:Option<String>,initial:Option<P>,pack:Option<Vec<u8>>,actor:Option<protocol::ActorId>,dialect:Option<semio_framework_artifact_reference::ArtifactDialect>}
impl<P: RetireOwned + store::StoreState> Sources<P>{fn empty()->Self{Self{window:None,schema:None,id:None,initial:None,pack:None,actor:None,dialect:None}}fn is_empty(&self)->bool{self.window.is_none()&&self.schema.is_none()&&self.id.is_none()&&self.initial.is_none()&&self.pack.is_none()&&self.actor.is_none()&&self.dialect.is_none()}}
/// 📏️ Funded Pack cursor units one genesis turn may spend (a page-sized batch, never more than the context's own grant and fuel allow).
const GENESIS_CURSOR_UNITS_PER_TURN:usize=512;

/// 🌱️ One mounted operation retains the exact original sources across every birth, Pack byte, replay and cancellation.
pub struct OriginalStoreGenesis<O:OriginalStoreGenesisOwner>{sources:ManuallyDrop<Sources<O::State>>,sources_close:Option<ControlledRetirement<Sources<O::State>>>,initial_source:Option<Box<O::Initial>>,cursor:Option<Box<BorrowedPackDocumentCursor>>,initializer:Option<Box<Initialization<O>>>,candidate:Option<Box<NativeStore<O>>>,outcome:JobOutcomeDescriptorSlot,binding:OriginalSourceBinding,decoder:(semio_framework_value_native_owned::NativeAllocationIdentity,u64),digest:semio_framework_hash::Hasher,prefix:usize,phase:u8,ready:bool,closing:bool,birth:OriginalStoreBirth,unit:[Option<()>;2]}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn construction(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
impl<O:OriginalStoreGenesisOwner> OriginalStoreGenesis<O>{
 /// 📏️ Quotes original identifier bytes, source metadata and the actual enclosing frame before any allocation.
 pub fn birth_demands(window:&str)->Result<RetirementDemand,ValueError>{let id=O::identity_parts(window).iter().try_fold(0usize,|bytes,part|bytes.checked_add(part.len()).ok_or_else(||invalid("Store genesis identity extent overflow")))?;let dialect=O::artifact_dialect().map_or(Some(0),|d|d.artifact_kind.len().checked_add(d.standard.0.len()).and_then(|n|n.checked_add(d.subset.0.len()))).ok_or_else(||invalid("Store genesis declared dialect extent overflow"))?;let text=window.len().checked_add(dialect).and_then(|n|n.checked_add(O::SCHEMA.len())).and_then(|n|n.checked_add(id)).ok_or_else(||invalid("Store genesis source extent overflow"))?;Ok(RetirementDemand{copy_bytes:2*size_of::<Self>()+text,capacity_bytes:size_of::<Self>()+text,depth:1,..Default::default()})}
 /// 📥️ The original mounted caller births this same state; actor text remains an admitted immutable lease.
 pub fn admit(window:&str,actor:&protocol::ActorId,cx:&mut StepContext<'_>,birth:&mut OriginalStoreBirth,result:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{if window.is_empty()||O::SCHEMA.is_empty()||O::MAXIMUM_INITIAL_PACK_BYTES==0{return Err(invalid("Store genesis requires declared nonempty identities and Pack policy").into())}let d=Self::birth_demands(window)?;
  if result.is_none(){
   if birth.clone.is_none()&&(cx.is_cancelled()||cx.should_yield()||!cx.retained_work_can_enter(d)){return Ok(false)}
   if !birth.lease_actor(actor,cx)?{return Ok(false)}
  }
  let binding=OriginalSourceBinding::borrow(cx);
  let mut stashed=birth.take_actor();
  let ready=birth.built_with(cx,result,construction(d),|control|{let decoder=(control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(||invalid("Store genesis requires its original receiving owner"))?);let(actor,mut receipt)=stashed.take().ok_or_else(||invalid("Store genesis lost its cloned actor"))?;let parts=O::identity_parts(window);let mut id=String::with_capacity(parts.iter().map(|part|part.len()).sum());for part in parts{id.push_str(part);}let owner=Self{sources:ManuallyDrop::new(Sources{window:Some(window.to_owned()),schema:Some(O::SCHEMA.to_owned()),id:Some(id),initial:None,pack:None,actor:Some(protocol::ActorId(actor)),dialect:O::artifact_dialect().map(Into::into)}),sources_close:None,initial_source:None,cursor:None,initializer:None,candidate:None,outcome:JobOutcomeDescriptorSlot::empty(),binding,decoder,digest:semio_framework_hash::Hasher::new(),prefix:0,phase:0,ready:false,closing:false,birth:Default::default(),unit:[None;2]};receipt.copied_bytes=d.copy_bytes;receipt.retained_capacity_bytes=d.capacity_bytes;Ok((Box::new(owner),receipt))});
  birth.restore_actor(stashed);
  Ok(ready?&&result.is_some())
 }
 pub fn boxed_release_demands()->RetirementDemand{RetirementDemand{release_bytes:size_of::<Self>(),..fixed(size_of::<Option<Box<Self>>>())}}
 /// 📏️ Quotes original verified genesis and its envelope separately from the already admitted initializer header.
 pub fn genesis_envelope_demands()->Result<RetirementDemand,ValueError>{let birth=store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis::<O::State>::verified_pack_birth_demand()?;Ok(RetirementDemand{copy_bytes:4*size_of::<store::os_store::store_schema::ArtifactEnvelopeOwners<O::State,O::Mutation>>()+2*size_of::<semio_framework_hash::Hasher>()+32,capacity_bytes:birth.capacity_bytes,depth:2,..Default::default()})}
 /// 📍️ Borrows the exact native birth stage and readiness without allocating another observer.
 pub fn progress(&self)->(u8,bool,bool){(self.phase,self.ready,self.closing)}
 /// 🧷️ Borrows whether the same original initializer header awaits its envelope.
 pub fn initializer_is_awaiting_envelope(&self)->bool{self.initializer.as_ref().is_some_and(|owner|owner.is_awaiting_envelope())}
 pub fn window_id(&self)->&str{self.sources.window.as_deref().unwrap_or("")}
 /// 📦️ Spends up to one page of individually funded cursor units in this turn; stops on yield, completion, the measured length, or a unit that posted nothing.
 fn cursor_batch(&mut self,cx:&mut StepContext<'_>,output:bool)->Result<(),OriginalTurnFailure>{
  for _ in 0..GENESIS_CURSOR_UNITS_PER_TURN{
   let before=cx.retained_progress();self.cursor_step(cx,output)?;
   let cursor=self.cursor.as_ref().ok_or_else(||invalid("Store genesis cursor is absent"))?;
   if cx.should_yield()||cursor.is_complete()||(!output&&cursor.output_len().is_some())||cx.retained_progress()==before{break}
  }
  Ok(())
 }
 /// 📨️ Writes one bounded authored envelope prefix under its original exact construction quote.
 fn prefix_batch(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some(id)=O::pack_envelope_id()else{return Ok(false)};let length=store::os_store::semio_format::declared_envelope_prefix_len(id,store::os_store::semio_format::Component::Pack,1)?;if self.prefix==length&&self.unit[0].is_none(){return Ok(false)}let count=(length-self.prefix).min(128);let d=fixed(count*(3+size_of::<usize>()));let ready=self.birth.built(cx,&mut self.unit[0],construction(d),||{for _ in 0..count{let byte=store::os_store::semio_format::declared_binary_prefix_byte(id,store::os_store::semio_format::Component::Pack,1,self.prefix)?.ok_or_else(||invalid("Store genesis authored prefix ended before its measured extent"))?;let pack=self.sources.pack.as_mut().ok_or_else(||invalid("Store genesis prefix destination is absent"))?;if pack.len()==pack.capacity(){return Err(invalid("Store genesis measured prefix capacity exhausted"))}pack.push(byte);self.digest.update(&[byte]);self.prefix+=1;}Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})?;if ready{self.unit[0]=None;}Ok(true)
 }
 fn cursor_step(&mut self,cx:&mut StepContext<'_>,output:bool)->Result<(),OriginalTurnFailure>{
  let cursor=self.cursor.as_mut().ok_or_else(||invalid("Store genesis cursor is absent"))?;
  let d=RetirementDemand{copy_bytes:cursor.next_copy_byte_demand()?.checked_add(3).ok_or_else(||invalid("Store genesis byte quote overflow"))?,capacity_bytes:cursor.next_capacity_byte_demand()?,depth:cursor.next_depth_demand()?+1,..Default::default()};
  if cx.should_yield()||!cx.retained_work_can_enter(d){return Ok(())}
  let grant=cx.retained_grant();
  let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-3,maximum_depth:grant.maximum_depth-1,..grant};
  let (source,spec)=O::initial_state_pack_source(self.sources.initial.as_ref().ok_or_else(||invalid("Store genesis initial source is absent"))?)?;
  let mut byte=[0];
  let target=if output{byte.as_mut_slice()}else{&mut[]};
  let Some((result,work))=cx.with_original_effect(child,|_,effect|cursor.advance(source,spec,target,effect))? else{return Ok(())};
  let result=result.map_err(|failure|failure.reason).and_then(|step|{
   let mut receipt=step.progress;
   if step.written_bytes!=0{
    if !output||step.written_bytes!=1{return Err(invalid("Store genesis cursor returned an invalid original byte prefix").with_retained_progress(receipt))}
    let pack=self.sources.pack.as_mut().ok_or_else(||invalid("Store genesis byte has no admitted final destination").with_retained_progress(receipt))?;
    if pack.len()==pack.capacity(){return Err(invalid("Store genesis measured capacity exhausted").with_retained_progress(receipt))}
    pack.push(byte[0]);
    self.digest.update(&byte);
    receipt.copied_bytes+=3;
   }
   Ok(RetainedCloneStep::Progress(receipt))
  });
  semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result,work})?;
  Ok(())
 }
 /// 🔁️ Advances one original initializer event, retaining each outcome until its funded closure.
 fn initializer_step(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.outcome.is_empty(){if self.outcome.original().ok_or_else(||invalid("Store native initializer outcome is absent"))?.kind()==JobOutcomeKind::Complete{self.ready=true;}let d=self.outcome.retirement_demands();retired(cx,d,|grant|self.outcome.close_step(grant).result)?;return Ok(())}let initializer=self.initializer.as_mut().ok_or_else(||invalid("Store native initializer is absent"))?;if self.ready{let bytes=2*size_of::<Box<NativeStore<O>>>();let ready=self.birth.built(cx,&mut self.candidate,construction(fixed(bytes)),||{let candidate=initializer.take_boxed_candidate().ok_or_else(||invalid("Store native initializer completed without its original candidate"))?;Ok((candidate,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))})?;if ready&&self.candidate.is_some(){initializer.begin_close();self.phase=7;}}else if let Some(loan)=initializer.step(cx)?{match loan{semio_framework_job::JobOutcomeBorrow::Fault{..}|semio_framework_job::JobOutcomeBorrow::Cancelled{..}=>{self.closing=true;},_=>{}}self.outcome.retain(loan.into_descriptor()).map_err(|_|invalid("Window initializer original outcome slot is occupied"))?;if self.closing{return Err(invalid("Store native initializer refused its original genesis; original diagnostic loan remains retained").into())}}Ok(())}
 /// ▶️ Returns the original address and Store only after native initialization and its original descriptor have closed.
 pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<Option<(String,Box<NativeStore<O>>)>,OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid("Store genesis lost its original mounted caller").into())}if self.phase==9{if !self.terminal_is_empty(){self.close_step(cx)?;}return Ok(None)}if self.closing||cx.is_cancelled(){self.begin_close();return Ok(None)}if cx.should_yield(){return Ok(None)}
  match self.phase{
   0=>{if let Some(source)=self.initial_source.as_mut(){if self.sources.initial.is_none(){source.advance(cx,&mut self.sources.initial)?;}else if !source.terminal_is_empty(){source.close_step(cx)?;}else{let mut d=O::Initial::boxed_release_demands();d.copy_bytes+=size_of::<u8>();retired(cx,d,|_|{self.initial_source=None;self.phase=1;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;}}else{O::Initial::admit(cx,&mut self.birth,&mut self.initial_source)?;}}
   1=>{let bytes=size_of::<BorrowedPackDocumentCursor>();let settled=self.birth.built(cx,&mut self.cursor,construction(RetirementDemand{capacity_bytes:bytes,..fixed(bytes)}),||Ok((Box::new(BorrowedPackDocumentCursor::with_maximum_file_len(O::MAXIMUM_INITIAL_PACK_BYTES)),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()})))?;if settled{self.phase=2;}}
   2=>{if let Some(length)=self.cursor.as_ref().ok_or_else(||invalid("Store genesis cursor is absent"))?.output_len(){let prefix=O::pack_envelope_id().map(|id|store::os_store::semio_format::declared_envelope_prefix_len(id,store::os_store::semio_format::Component::Pack,1)).transpose()?.unwrap_or(0);let bytes=prefix.checked_add(length).ok_or_else(||invalid("Store genesis final Pack extent overflow"))?;if bytes>O::MAXIMUM_INITIAL_PACK_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Store genesis exceeds its declared original Pack bound").into())}let settled=self.birth.built(cx,&mut self.sources.pack,construction(RetirementDemand{capacity_bytes:bytes,..fixed(size_of::<Vec<u8>>())}),||{let mut pack=Vec::new();pack.try_reserve_exact(bytes).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Store genesis final Pack backing refused"))?;Ok((pack,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<u8>>(),retained_capacity_bytes:bytes,..Default::default()}))})?;if settled{self.phase=3;}}else{self.cursor_batch(cx,false)?;}}
   3=>{if self.prefix_batch(cx)?{}else if self.cursor.as_ref().unwrap().is_complete(){self.phase=4;}else{self.cursor_batch(cx,true)?;}}
   4=>{let cursor=self.cursor.as_mut().ok_or_else(||invalid("Store genesis cursor is absent"))?;if !cursor.terminal_is_empty(){for _ in 0..GENESIS_CURSOR_UNITS_PER_TURN{let before=cx.retained_progress();let d=cursor.retirement_demands()?;retired_effect(cx,d,|effect|cursor.close(effect).map(|p|RetainedCloneStep::Progress(p.progress)).map_err(|failure|failure.reason))?;if cx.should_yield()||cursor.terminal_is_empty()||cx.retained_progress()==before{break}}}else{let d=RetirementDemand{release_bytes:size_of::<BorrowedPackDocumentCursor>(),..fixed(size_of::<Option<Box<BorrowedPackDocumentCursor>>>())};retired(cx,d,|_|{self.cursor=None;self.phase=5;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;}}
   5=>{if self.initializer.is_none(){Initialization::<O>::admit_awaiting_envelope(&mut self.sources.actor,O::SCHEMA,cx,&mut self.birth.admission,&mut self.birth.failure,&mut self.initializer)?;return Ok(None)}let birth=store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis::<O::State>::verified_pack_birth_demand()?;let d=Self::genesis_envelope_demands()?;let grant=cx.retained_grant();let ready=self.birth.built(cx,&mut self.unit[1],construction(d),||{let initial=self.sources.initial.take().unwrap();let pack=self.sources.pack.take().unwrap();let digest=*self.digest.finalize().as_bytes();let(genesis,mut receipt)=match store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis::admit_verified_pack(initial,pack,digest,grant){Ok(result)=>result,Err((error,initial,pack))=>{self.sources.initial=Some(initial);self.sources.pack=Some(pack);return Err(error)}};let envelope=store::os_store::document_materialize::empty_document_envelope_from_genesis_owners(self.sources.schema.take().unwrap(),self.sources.id.take().unwrap(),genesis,None);let mut owners=envelope.into_owners();owners.history_shape=O::history_shape();owners.dialect=self.sources.dialect.take();let envelope=store::os_store::store_schema::ArtifactEnvelope::from_owners(owners);match self.initializer.as_mut().unwrap().receive_original_envelope(envelope){Ok(())=>{},Err(_)=>unreachable!("original genesis retains its pending initializer exclusively until envelope admission")};receipt.copied_bytes=d.copy_bytes;receipt.retained_capacity_bytes=birth.capacity_bytes;Ok(((),receipt))})?;if ready{self.unit[1]=None;self.phase=6;}}
   6=>{for _ in 0..GENESIS_CURSOR_UNITS_PER_TURN{let before=cx.retained_progress();self.initializer_step(cx)?;if cx.should_yield()||self.phase!=6||cx.retained_progress()==before{break}}}
   7=>{let initializer=self.initializer.as_mut().ok_or_else(||invalid("Store native initializer is absent"))?;if !initializer.terminal_is_empty(){initializer.close_step(cx)?;}else{let d=RetirementDemand{release_bytes:size_of::<Initialization<O>>(),..fixed(size_of::<Option<Box<Initialization<O>>>>())};retired(cx,d,|_|{self.initializer=None;self.phase=8;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;}}
   8=>{let d=RetirementDemand{copy_bytes:2*size_of::<Box<NativeStore<O>>>()+2*size_of::<String>(),depth:1,..Default::default()};if !cx.retained_work_can_enter(d){return Ok(None)}let candidate=self.candidate.take().unwrap();let window=self.sources.window.take().unwrap();self.phase=9;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(Some((window,candidate)))}
   _=>{},
  }Ok(None)
 }
 pub fn begin_close(&mut self){self.closing=true;if let Some(initializer)=self.initializer.as_mut(){initializer.begin_close();}}
 pub fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(source)=self.initial_source.as_ref(){return if source.terminal_is_empty(){Ok(O::Initial::boxed_release_demands())}else{source.close_demands(body)}}if !self.outcome.is_empty(){return Ok(self.outcome.retirement_demands())}if let Some(cursor)=self.cursor.as_ref(){return if cursor.terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of::<BorrowedPackDocumentCursor>(),..fixed(size_of::<Option<Box<BorrowedPackDocumentCursor>>>())})}else{cursor.retirement_demands()}}if let Some(initializer)=self.initializer.as_ref(){return if initializer.terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of::<Initialization<O>>(),..fixed(size_of::<Option<Box<Initialization<O>>>>())})}else{initializer.retirement_demands(body)}}if let Some(candidate)=self.candidate.as_ref(){return if candidate.close_owned_store_terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of::<NativeStore<O>>(),..fixed(size_of::<Option<Box<NativeStore<O>>>>())})}else{candidate.close_owned_demands(body)}}if let Some(close)=self.sources_close.as_ref(){return if close.terminal_is_empty(){Ok(fixed(size_of::<Option<ControlledRetirement<Sources<O::State>>>>()))}else{close.selected_demand(body)}}Ok(if self.sources.is_empty(){Default::default()}else{fixed(2*size_of::<Sources<O::State>>()+size_of::<ControlledRetirement<Sources<O::State>>>())})}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<RetainedCloneStep,OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid("Store genesis closure changed its original mounted caller").into())}self.begin_close();if let Some(source)=self.initial_source.as_mut(){if !source.terminal_is_empty(){return source.close_step(cx)}let d=O::Initial::boxed_release_demands();return retired(cx,d,|_|{self.initial_source=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))}).map(|step|RetainedCloneStep::Progress(step.progress()))}let d=self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;if self.outcome.is_empty()&&self.cursor.is_none(){if let Some(initializer)=self.initializer.as_mut().filter(|initializer|!initializer.terminal_is_empty()){return initializer.close_step(cx)}}if self.outcome.is_empty()&&self.cursor.is_none()&&self.initializer.is_none()&&self.candidate.is_none()&&self.sources_close.is_none()&&self.sources.is_empty()&&!self.birth.terminal_is_empty(){self.unit=[None;2];let before=cx.retained_progress();self.birth.close_step(cx)?;return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}let step=retired_effect(cx,d,|effect|{let grant=effect.grant();if !self.outcome.is_empty(){return self.outcome.close_step(grant).result}if let Some(cursor)=self.cursor.as_mut(){if !cursor.terminal_is_empty(){return cursor.close(effect).map(|p|RetainedCloneStep::Progress(p.progress)).map_err(|failure|failure.reason)}self.cursor=None;}else if self.initializer.is_some(){self.initializer=None;}else if let Some(candidate)=self.candidate.as_mut(){if !candidate.close_owned_store_terminal_is_empty(){return store::os_store::snapshot_read::settle_close_poll(candidate.close_owned_store_step(effect))}self.candidate=None;}else if let Some(close)=self.sources_close.as_mut(){if !close.terminal_is_empty(){return store::os_store::snapshot_read::settle_close_poll(close.step(effect.grant().maximum_copy_bytes,effect))}self.sources_close=None;}else if !self.sources.is_empty(){let original=std::mem::replace(&mut*self.sources,Sources::empty());match ControlledRetirement::new(original){Ok(close)=>self.sources_close=Some(close),Err((error,original))=>{*self.sources=original;return Err(error)}}}else{return Ok(RetainedCloneStep::Complete(Default::default()))}Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})}
 pub fn terminal_is_empty(&self)->bool{self.sources.is_empty()&&self.sources_close.is_none()&&self.initial_source.is_none()&&self.cursor.is_none()&&self.initializer.is_none()&&self.candidate.is_none()&&self.outcome.is_empty()&&self.unit.iter().all(Option::is_none)&&self.birth.terminal_is_empty()}
}
impl<O:OriginalStoreGenesisOwner> Drop for OriginalStoreGenesis<O>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original Store genesis must close every source under original authority");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.sources)}}}}

#[path="📦️store/🦀️.rs"]
mod store_slot;
pub use store_slot::OriginalStoreSlot;
