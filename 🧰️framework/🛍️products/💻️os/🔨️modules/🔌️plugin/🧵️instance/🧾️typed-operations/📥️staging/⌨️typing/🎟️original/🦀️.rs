//! 🧶️ Original typing rows move once into retained transaction publication before a verb may proceed.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::{ActionMeta,Emit};
use semio_plugin_job::original_emission::OriginalEmissionInput;
use semio_framework_job::{StepContext,OriginalSourceBinding,OriginalTurnFailure,OriginalConstructionDemand};
use semio_plugin_job::original_steps::{begun,funded,retired,retired_poll};
use semio_plugin_ownership::bounded_ownership::plugin_settle_value;
use semio_plugin_store_lifecycle::original_store_genesis::OriginalStoreBirth;
use semio_framework_value::{SharedUtf8,RetirementDemand,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,ValueRefusalKind,retirement::RetireOwned,retained_clone::RetainedCloneClose};
use semio_framework_tool_machine::{TypingLedger,TypingState,TypingCommit,OriginalToolLedgerSource};
use semio_framework_value_native_owned::NativeAllocationIdentity;
use std::mem::{ManuallyDrop,size_of};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original typing continuation changed its source or receiving custody")}
fn fixed<T>()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<T>(),depth:1,..Default::default()}}
fn construction(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
fn receipt(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
/// 🧭️ The native dispatch classifies a typed host commit independently from the following application verb.
pub fn classify_typing_dispatch(typing:bool,commit:Option<&str>,view:bool)->(bool,bool){(typing&&commit.and_then(TypingCommit::parse).is_some(),!typing&&!view)}
/// 🪟️ Established commit causes take priority; an actual roster answer otherwise decides retirement.
pub fn original_typing_commit_required(all:bool,explicit:bool,deadline:u64,now:Option<u64>,lapse:bool,roster:Option<bool>)->Option<bool>{if all||explicit||lapse&&now.is_some_and(|now|deadline<=now){Some(true)}else{roster.map(|present|!present)}}
#[derive(semio_framework_value::RetireOwned)]
struct RowMetadata{states:Vec<String>,tool:String,actor:protocol::ActorId,buffer:String}
#[derive(semio_framework_value::RetireOwned)]
struct CommitOwners<M:RetireOwned+Send+Sync+'static>{window:Option<SharedUtf8>,row:Option<TypingState<M>>,values:Option<Vec<M>>,metadata:Option<RowMetadata>}
/// 🧵️ A sealed resident typing row donates its original leaves one admitted header at a time.
pub struct OriginalTypingCommit<M:RetireOwned+Send+Sync+'static>{birth:OriginalStoreBirth,unit:Option<()>,binding:OriginalSourceBinding,decoder:(NativeAllocationIdentity,u64),ledger:usize,revision:u64,key:semio_framework_value::retained_clone::original_slot::RetainedOriginalSlotKey,body:usize,phase:u8,closing:bool,owners:ManuallyDrop<Option<CommitOwners<M>>>,retirement:RetainedCloneClose}
impl<M:RetireOwned+Send+Sync+'static> OriginalTypingCommit<M>{
 pub fn admit(ledger:&TypingLedger<M>,window:&SharedUtf8,key:semio_framework_value::retained_clone::original_slot::RetainedOriginalSlotKey,cx:&mut StepContext<'_>,birth:&mut OriginalStoreBirth,output:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{
  if !<CommitOwners<M> as RetireOwned>::controlled_retirement_supported(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original typing fields have no controlled retirement").into())}
  if ledger.resident_key(window)!=Some(key)||!ledger.original_live(window,key)?{return Err(invalid().into())}if ledger.original_write_pending()||ledger.retained_read_pending(window){return Ok(false)}
  let header=RetirementDemand{capacity_bytes:size_of::<Self>(),..fixed::<Self>()};let binding=OriginalSourceBinding::borrow(cx);let body=cx.retained_grant().maximum_copy_bytes;
  birth.built_with(cx,output,construction(header),|control|{let decoder=(control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(invalid)?);Ok((Box::new(Self{birth:OriginalStoreBirth::default(),unit:None,binding,decoder,ledger:ledger as*const _ as usize,revision:ledger.source_revision(),key,body,phase:0,closing:false,owners:ManuallyDrop::new(Some(CommitOwners{window:None,row:None,values:None,metadata:None})),retirement:Default::default()}),receipt(header)))})
 }
 fn validate(&self,ledger:&TypingLedger<M>,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.ledger!=ledger as*const _ as usize||self.revision!=ledger.source_revision()||!self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid().into())}Ok(())}
 pub fn ready(&self)->bool{self.phase==5&&!self.closing}
 /// ⏳️ Whether the commit has not yet moved its row out of the resident slot, so a retained read of that slot holds it back.
 pub fn awaits_source(&self)->bool{self.phase==0&&self.unit.is_none()&&!self.closing}
 pub fn advance(&mut self,ledger:&mut TypingLedger<M>,source:&SharedUtf8,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(ledger,cx)?;if self.closing{return Err(invalid().into())}if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"original typing commit was cancelled").into())}if self.ready(){return Ok(true)}
  if !self.retirement.is_empty(){let d=self.retirement.demands(self.body)?;let body=self.body;retired_poll(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}
  let owners=self.owners.as_mut().ok_or_else(invalid)?;
  match self.phase{
   0=>{if owners.window.is_none(){let mut cloned=None;funded(cx,SharedUtf8::lease_demand(),|effect|{let turn=source.admit_clone(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|(alias,progress)|{cloned=Some(alias);RetainedCloneStep::Progress(progress)}),work:turn.work})})?;owners.window=cloned;return Ok(false)}let window=owners.window.as_ref().ok_or_else(invalid)?;if self.unit.is_none()&&ledger.retained_read_pending(window){return Ok(false)}let mut d=TypingLedger::<M>::original_transfer_demands();d.copy_bytes+=size_of::<u8>()+size_of::<u64>();let g=cx.retained_grant();let key=self.key;let ready=self.birth.built(cx,&mut self.unit,construction(d),||{let mut p=ledger.withdraw_original(window,key,&mut owners.row,g)?.ok_or_else(invalid)?;p.copied_bytes+=size_of::<u8>()+size_of::<u64>();Ok(((),p))})?;if ready{self.unit=None;self.revision=ledger.source_revision();self.phase=1;}},
   1=>{let row=owners.row.as_ref().ok_or_else(||ValueError::invariant("row absent"))?;if row.states.len()!=2||row.states[0]!="root"||row.states[1]!="typing"||row.transaction.tool!=row.tool{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original typing row is not a restorable open transaction").into())}let d=fixed::<(Vec<M>,Option<Vec<M>>,u8)>();let ready=self.birth.built(cx,&mut owners.values,construction(d),||{let net=std::mem::take(&mut owners.row.as_mut().ok_or_else(||ValueError::invariant("row absent"))?.net);Ok((net,receipt(d)))})?;if ready{self.phase=5;}},
   _=>return Err(invalid().into())
  }Ok(self.ready())
 }
 pub fn take_into(&mut self,ledger:&TypingLedger<M>,transaction:&mut Option<protocol::TransactionRef>,values:&mut Option<Vec<M>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(ledger,cx)?;if !self.ready()||transaction.is_some()||values.is_some()||self.owners.as_ref().and_then(|owners|owners.row.as_ref()).is_none_or(|row|!row.net.is_empty()){return Err(invalid().into())}
  let d=fixed::<(TypingState<M>,RowMetadata,protocol::TransactionRef,Option<Vec<M>>)>();
  let ready=self.birth.built(cx,&mut self.unit,construction(d),||Ok(((),receipt(d))))?;if !ready{return Ok(false)}self.unit=None;
  let owners=self.owners.as_mut().ok_or_else(||ValueError::invariant("owners absent"))?;let TypingState{states,tool,actor,buffer,deadline_ms:_,transaction:original,net:_}=owners.row.take().ok_or_else(||ValueError::invariant("row absent"))?;*transaction=Some(original);*values=owners.values.take();owners.metadata=Some(RowMetadata{states,tool,actor,buffer});self.phase=6;Ok(true)
 }
 pub fn close_demands(&self)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){return self.retirement.demands(self.body)}if self.owners.is_some(){return self.retirement.next_owner_demands::<CommitOwners<M>>(true,&None,self.body)}Ok(Default::default())}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid().into())}self.closing=true;if self.terminal_is_empty(){return Ok(true)}if self.owners.is_none()&&self.retirement.is_empty(){self.birth.close_step(cx)?;return Ok(self.terminal_is_empty())}let d=self.close_demands()?;let body=self.body;retired(cx,d,|effect|{if self.retirement.is_empty(){Ok(self.retirement.begin_granted(&mut self.owners,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}else{plugin_settle_value(self.retirement.step_granted(body,effect))}})?;Ok(self.terminal_is_empty())}
 pub fn terminal_is_empty(&self)->bool{self.owners.is_none()&&self.retirement.is_empty()&&self.birth.terminal_is_empty()&&self.unit.is_none()}
 pub fn release_demands()->RetirementDemand{RetirementDemand{release_bytes:size_of::<Self>(),..fixed::<Option<Box<Self>>>()}}
}
impl<M:RetireOwned+Send+Sync+'static> Drop for OriginalTypingCommit<M>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original typing commit requires paid physical closure")}}
/// 🪡️ A whole dispatch retains typing commits, actual metadata and mounted input outside the publication registry.
pub struct OriginalTypingDispatch<A:ArtifactApp>{pub(crate) birth:OriginalStoreBirth,unit:Option<()>,pub(crate) fault:Option<semio_framework::Fault>,captured:ManuallyDrop<Option<SharedUtf8>>,ledger:usize,binding:Option<OriginalSourceBinding>,decoder:Option<(NativeAllocationIdentity,u64)>,body:usize,pub(crate) phase:u8,pub(crate) suppress:bool,pub(crate) all:bool,pub(crate) now:Option<u64>,pub(crate) control:bool,pub(crate) retire_windows:bool,pub(crate) published:bool,pub(crate) expect_artifact:bool,pub(crate) after:ManuallyDrop<Option<SharedUtf8>>,previous:ManuallyDrop<Option<SharedUtf8>>,pub(crate) key:Option<semio_framework_value::retained_clone::original_slot::RetainedOriginalSlotKey>,pub(crate) roster:usize,pub(crate) compared:usize,pub(crate) row:ManuallyDrop<Option<Box<OriginalTypingCommit<A::Mutation>>>>,pub(crate) metadata:ManuallyDrop<Option<ActionMeta>>,pub(crate) transaction:ManuallyDrop<Option<protocol::TransactionRef>>,pub(crate) values:ManuallyDrop<Option<Vec<A::Mutation>>>,pub(crate) verb:ManuallyDrop<Option<String>>,pub(crate) input:ManuallyDrop<Option<OriginalEmissionInput<A>>>,pub(crate) receipt:ManuallyDrop<Option<semio_framework::kernel::InvocationResult>>,caller:ManuallyDrop<Option<semio_framework_job::OriginalCallerSourceLoan>>,pub(crate) original_metadata:ManuallyDrop<Option<ActionMeta>>,retirement:RetainedCloneClose,offset:usize}
impl<A:ArtifactApp> Default for OriginalTypingDispatch<A>{fn default()->Self{Self{birth:OriginalStoreBirth::default(),unit:None,fault:None,captured:ManuallyDrop::new(None),ledger:0,binding:None,decoder:None,body:0,phase:0,suppress:false,all:false,now:None,control:false,retire_windows:false,published:false,expect_artifact:false,after:ManuallyDrop::new(None),previous:ManuallyDrop::new(None),key:None,roster:0,compared:0,row:ManuallyDrop::new(None),metadata:ManuallyDrop::new(None),transaction:ManuallyDrop::new(None),values:ManuallyDrop::new(None),verb:ManuallyDrop::new(None),input:ManuallyDrop::new(None),receipt:ManuallyDrop::new(None),caller:ManuallyDrop::new(None),original_metadata:ManuallyDrop::new(None),retirement:Default::default(),offset:0}}}
impl<A:ArtifactApp> OriginalTypingDispatch<A>{
 semio_framework_value::initialization::original_empty_fields!(INITIAL_FIELDS, initial_field_demands, initialize_field_at;
    birth = OriginalStoreBirth::default(),
    unit = None,
    fault = None,
    captured = ManuallyDrop::new(None),
    ledger = 0,
    binding = None,
    decoder = None,
    body = 0,
    phase = 0,
    suppress = false,
    all = false,
    now = None,
    control = false,
    retire_windows = false,
    published = false,
    expect_artifact = false,
    after = ManuallyDrop::new(None),
    previous = ManuallyDrop::new(None),
    key = None,
    roster = 0,
    compared = 0,
    row = ManuallyDrop::new(None),
    metadata = ManuallyDrop::new(None),
    transaction = ManuallyDrop::new(None),
    values = ManuallyDrop::new(None),
    verb = ManuallyDrop::new(None),
    input = ManuallyDrop::new(None),
    receipt = ManuallyDrop::new(None),
    caller = ManuallyDrop::new(None),
    original_metadata = ManuallyDrop::new(None),
    retirement = Default::default(),
    offset = 0,
 );
 pub fn pending(&self)->bool{self.binding.is_some()}
 pub fn started(&self)->bool{self.binding.is_some()||!self.birth.terminal_is_empty()||self.unit.is_some()}
 pub fn complete(&self)->bool{self.phase==9}
 pub fn admit(&mut self,ledger:&TypingLedger<A::Mutation>,suppress:bool,all:bool,metadata:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.admit_policy(ledger,suppress,all,true,true,metadata,cx)}
 pub fn control_pass(&self)->bool{self.control}
 pub(crate) fn admit_policy(&mut self,ledger:&TypingLedger<A::Mutation>,suppress:bool,all:bool,control:bool,retire_windows:bool,metadata:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.pending(){self.validate_ledger(ledger,cx)?;if metadata.is_some()||self.control!=control||self.retire_windows!=retire_windows{return Err(invalid().into())}return Ok(true)}if metadata.is_none(){return Err(invalid().into())}if !self.unit(cx,fixed::<Self>())?{return Ok(false)}let binding=OriginalSourceBinding::borrow(cx);let body=cx.retained_grant().maximum_copy_bytes;self.decoder=Some(cx.native_receiving_identity().ok_or_else(invalid)?);self.ledger=ledger as*const _ as usize;self.binding=Some(binding);self.body=body;*self.original_metadata=metadata.take();self.suppress=suppress;self.all=all;self.control=control;self.retire_windows=retire_windows;self.phase=11;Ok(true)}
 pub(crate) fn unit(&mut self,cx:&mut StepContext<'_>,d:RetirementDemand)->Result<bool,OriginalTurnFailure>{let ready=self.birth.built(cx,&mut self.unit,construction(d),||Ok(((),receipt(d))))?;if ready{self.unit=None;}Ok(ready)}
 pub fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.is_some_and(|b|b.matches(cx))||self.decoder!=cx.native_receiving_identity(){return Err(invalid().into())}Ok(())}
 pub(crate) fn validate_ledger(&self,ledger:&TypingLedger<A::Mutation>,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{self.validate(cx)?;if self.ledger!=ledger as*const _ as usize{return Err(invalid().into())}Ok(())}
 /// 🫙️ The actual bound ledger's empty frontier completes selection without inventing a typing row.
 pub fn complete_empty_ledger(&mut self,ledger:&TypingLedger<A::Mutation>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate_ledger(ledger,cx)?;if self.phase!=1||!ledger.is_empty()||self.row.is_some()||self.input.is_some()||self.transaction.is_some()||self.values.is_some()||self.receipt.is_some(){return Err(invalid().into())}self.transition(9,cx)}
 pub(crate) fn skip_unused_clock(&mut self,ledger:&TypingLedger<A::Mutation>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate_ledger(ledger,cx)?;if self.phase!=11||!self.control&&!ledger.is_empty(){return Err(invalid().into())}self.transition(10,cx)}
 pub fn capture_clock(&mut self,now:impl FnOnce()->u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.phase!=11{return Err(invalid().into())}if !self.unit(cx,fixed::<(u64,u64,u8)>())?{return Ok(false)}self.now=Some(now());self.phase=10;Ok(true)}
 #[cfg(any(test,feature="artifact-app-testing"))]
 pub fn original_metadata_for_testing(&self)->Option<&ActionMeta>{self.original_metadata.as_ref()}
 pub(crate) fn transition(&mut self,phase:u8,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.unit(cx,fixed::<u8>())?{return Ok(false)}self.phase=phase;Ok(true)}
 pub fn admit_parent(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.caller.is_none(){cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?;return Ok(false)}self.transition(1,cx)}
 pub(crate) fn close_row(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;let Some(row)=self.row.as_mut()else{return Ok(true)};if row.terminal_is_empty(){let d=OriginalTypingCommit::<A::Mutation>::release_demands();retired(cx,d,|_|{drop(self.row.take());Ok(RetainedCloneStep::Progress(receipt(d)))})?;}else{row.close_step(cx)?;}Ok(self.row.is_none())}
 pub(crate) fn close_receipt(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.retirement.is_empty(){let d=self.retirement.demands(self.body)?;let body=self.body;retired_poll(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}if self.receipt.is_some(){let d=self.retirement.next_owner_demands::<semio_framework::kernel::InvocationResult>(true,&None,self.body)?;begun(cx,d,|effect|self.retirement.begin_granted(&mut self.receipt,effect))?;return Ok(false)}Ok(true)}
 pub(crate) fn capture_window(&mut self,window:&SharedUtf8,key:semio_framework_value::retained_clone::original_slot::RetainedOriginalSlotKey,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.previous.is_some(){return Ok(false)}if self.captured.is_none(){let mut cloned=None;funded(cx,SharedUtf8::lease_demand(),|effect|{let turn=window.admit_clone(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|(alias,progress)|{cloned=Some(alias);RetainedCloneStep::Progress(progress)}),work:turn.work})})?;*self.captured=cloned;return Ok(false)}if !self.unit(cx,fixed::<(SharedUtf8,SharedUtf8,Option<SharedUtf8>,usize,u8)>())?{return Ok(false)}*self.previous=self.after.take();*self.after=self.captured.take();self.key=Some(key);self.roster=0;self.compared=0;self.phase=2;Ok(true)}
 pub(crate) fn retire_previous(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.retirement.is_empty(){let d=self.retirement.demands(self.body)?;let body=self.body;retired_poll(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}if self.previous.is_some(){let d=self.retirement.next_owner_demands::<SharedUtf8>(true,&None,self.body)?;begun(cx,d,|effect|self.retirement.begin_granted(&mut self.previous,effect))?;return Ok(false)}Ok(true)}
 pub(crate) fn roster_step(&mut self,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{self.validate(cx)?;let Self{original_metadata,after,roster,compared,phase,birth,unit,..}=self;let view=original_metadata.as_ref().and_then(|meta|meta.view_state.as_deref()).ok_or_else(invalid)?;let window=after.as_ref().ok_or_else(invalid)?.as_str();if *roster>view.window_instances.len(){return Err(invalid().into())}if *roster==view.window_instances.len(){return Ok(Some(false))}let candidate=view.window_instances[*roster].id.as_str();if *compared>window.len().min(candidate.len()){return Err(invalid().into())}let d=RetirementDemand{copy_bytes:64+3*size_of::<usize>(),depth:1,..Default::default()};if !birth.built(cx,unit,construction(d),||Ok(((),receipt(d))))?{return Ok(None)}*unit=None;let mut result=None;let end=(*compared+64).min(window.len().min(candidate.len()));let same=window.as_bytes()[*compared..end]==candidate.as_bytes()[*compared..end];if !same||end==window.len().min(candidate.len()){if same&&window.len()==candidate.len(){result=Some(true);*phase=1}else{*roster+=1;*compared=0}}else{*compared=end}Ok(result)}
 pub(crate) fn observe_publication(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.unit(cx,fixed::<bool>())?{return Ok(false)}self.published=true;Ok(true)}
 pub(crate) fn prepare_verb(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;let tool=&self.transaction.as_ref().ok_or_else(invalid)?.tool;let text=tool.rsplit_once('#').map_or(tool.as_str(),|(_,verb)|verb);if self.verb.is_none(){let d=RetirementDemand{capacity_bytes:text.len(),..fixed::<String>()};self.birth.built(cx,&mut self.verb,construction(d),||Ok((String::with_capacity(text.len()),receipt(d))))?;return Ok(false)}if self.offset<text.len(){let mut end=(self.offset+64).min(text.len());while !text.is_char_boundary(end){end-=1}let d=RetirementDemand{copy_bytes:end-self.offset+2*size_of::<usize>(),depth:1,..Default::default()};let ready=self.birth.built(cx,&mut self.unit,construction(d),||Ok(((),receipt(d))))?;if ready{self.unit=None;self.verb.as_mut().ok_or_else(invalid)?.push_str(&text[self.offset..end]);self.offset=end;}return Ok(false)}Ok(true)}
 pub(crate) fn make_input(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;let d=fixed::<(OriginalEmissionInput<A>,Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>)>();let ready=self.birth.built(cx,&mut self.input,construction(d),||{self.expect_artifact=self.values.as_ref().is_some_and(|values|!values.is_empty());Ok((OriginalEmissionInput{retain_composed_result:false,verb:self.verb.take().ok_or_else(invalid)?,meta:self.metadata.take().ok_or_else(invalid)?,emit:Emit::commit_transaction(self.transaction.take().ok_or_else(invalid)?,self.values.take().ok_or_else(invalid)?)},receipt(d)))})?;if ready{self.phase=6;self.offset=0;self.published=false;}Ok(ready)}
 pub fn close_demands(&self)->Result<RetirementDemand,ValueError>{self.close_demands_for(false)}
 fn close_demands_for(&self,handoff:bool)->Result<RetirementDemand,ValueError>{
  if let Some(row)=self.row.as_ref(){return if row.terminal_is_empty(){Ok(OriginalTypingCommit::<A::Mutation>::release_demands())}else{row.close_demands()}}
  if !self.retirement.is_empty(){return self.retirement.demands(self.body)}
  macro_rules! quote{($field:ident,$ty:ty)=>{if self.$field.is_some(){return self.retirement.next_owner_demands::<$ty>(true,&None,self.body)}}}
  quote!(receipt,semio_framework::kernel::InvocationResult);quote!(previous,SharedUtf8);if !handoff{quote!(original_metadata,ActionMeta);}quote!(input,OriginalEmissionInput<A>);quote!(metadata,ActionMeta);quote!(transaction,protocol::TransactionRef);quote!(values,Vec<A::Mutation>);quote!(verb,String);quote!(captured,SharedUtf8);quote!(after,SharedUtf8);if let Some(caller)=self.caller.as_ref(){return Ok(caller.retirement_demands())}Ok(fixed::<Self>())
 }
 pub fn finish_into(&mut self,ready:&mut bool,decision:&mut Option<bool>,metadata:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.complete()||metadata.is_some(){return Err(invalid().into())}self.close_received(cx,Some((ready,decision,metadata)))}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_received(cx,None)}
 fn close_received(&mut self,cx:&mut StepContext<'_>,completion:Option<(&mut bool,&mut Option<bool>,&mut Option<ActionMeta>)>)->Result<bool,OriginalTurnFailure>{
  if !self.pending(){self.unit=None;if self.birth.terminal_is_empty()&&self.captured.is_none(){return Ok(true)}if self.captured.is_none(){self.birth.close_step(cx)?;}else{let d=self.close_demands_for(false)?;begun(cx,d,|effect|self.retirement.begin_granted(&mut self.captured,effect))?;}return Ok(false)}self.validate(cx)?;
  if let Some(row)=self.row.as_mut(){if row.terminal_is_empty(){let d=OriginalTypingCommit::<A::Mutation>::release_demands();retired(cx,d,|_|{drop(self.row.take());Ok(RetainedCloneStep::Progress(receipt(d)))})?;}else{row.close_step(cx)?;}return Ok(false)}
  if self.row.is_none()&&self.retirement.is_empty()&&self.after.is_none()&&self.previous.is_none()&&self.input.is_none()&&self.receipt.is_none()&&self.metadata.is_none()&&self.transaction.is_none()&&self.values.is_none()&&self.verb.is_none()&&self.captured.is_none()&&(completion.is_some()||self.original_metadata.is_none()){if let Some(caller)=self.caller.as_mut(){caller.close_step(cx.original_source_parent()?,cx)?;if caller.terminal_is_empty(){self.caller.take();}return Ok(false)}if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(false)}}
  let d=self.close_demands_for(completion.is_some())?;let body=self.body;retired(cx,d,|effect|{
   if !self.retirement.is_empty(){return plugin_settle_value(self.retirement.step_granted(body,effect))}
   macro_rules! close{($field:ident)=>{if self.$field.is_some(){return Ok(self.retirement.begin_granted(&mut self.$field,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}}}
   close!(receipt);close!(previous);if completion.is_none(){close!(original_metadata);}close!(input);close!(metadata);close!(transaction);close!(values);close!(verb);close!(captured);close!(after);if let Some((ready,decision,metadata))=completion{*metadata=self.original_metadata.take();*ready=true;if self.suppress{*decision=Some(true)}}self.ledger=0;self.binding=None;self.decoder=None;self.body=0;self.phase=0;self.suppress=false;self.all=false;self.now=None;self.control=false;self.retire_windows=false;self.published=false;self.expect_artifact=false;self.offset=0;self.unit=None;self.key=None;self.roster=0;self.compared=0;Ok(RetainedCloneStep::Complete(receipt(d)))
  })?;Ok(self.terminal_is_empty())
 }
 pub fn terminal_is_empty(&self)->bool{!self.pending()&&self.birth.terminal_is_empty()&&self.unit.is_none()&&self.captured.is_none()}
}
impl<A:ArtifactApp> Drop for OriginalTypingDispatch<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original typing dispatch requires paid physical closure")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
