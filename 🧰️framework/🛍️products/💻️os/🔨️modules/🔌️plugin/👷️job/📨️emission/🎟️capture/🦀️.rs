//! 📨️ Original emitted values and metadata move under the actual caller before mounted publication owns them.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::{ActionMeta,Emit,OriginalHostConfigurationDeclaration};
use semio_plugin_host_configuration::OriginalHostConfiguration;
use semio_framework_job::{OriginalConstructionAdmission,OriginalCallerSourceLoan,OriginalSourceBinding,OriginalTurnFailure,OriginalConstructionDemand,StepContext};
use semio_framework_value::{RetirementDemand,RetainedCloneProgress,RetainedCloneStep,ValueError,ValueRefusalKind,retained_clone::{NativeAllocationIdentity,RetainedCloneClose}};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_job::OriginalConstructionFailure;
use semio_plugin_job_receiving::original_steps::{born,built,built_with,retired,retired_poll,unbuilt};
/// 📦️ The real producer retains this complete input slot when capture is denied.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct OriginalEmissionInput<A:ArtifactApp>{pub verb:String,pub meta:ActionMeta,pub retain_composed_result:bool,pub emit:Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>}
/// 🧺️ A producer slot lives beside the command route, independently of its mounted consumer.
pub struct OriginalEmissionSource<A:ArtifactApp>{pub input:ManuallyDrop<Option<OriginalEmissionInput<A>>>,pub host:ManuallyDrop<Option<Box<OriginalHostConfiguration<A::ConfigMutation>>>>,host_mutation:ManuallyDrop<Option<A::ConfigMutation>>,pub host_emit:ManuallyDrop<Option<Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>>>,pub host_base:Option<[u8;32]>,host_metadata:Option<(usize,usize,u32)>,host_finished:bool,verb:ManuallyDrop<Option<String>>,offset:usize,verb_source:Option<(usize,usize)>,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,body:Option<usize>,caller:ManuallyDrop<Option<OriginalCallerSourceLoan>>,binding:Option<OriginalSourceBinding>,decoder:Option<(NativeAllocationIdentity,u64)>,frame:OriginalConstructionAdmission,failure:ManuallyDrop<Option<OriginalConstructionFailure>>,bound:bool,bind_slot:Option<()>}
impl<A:ArtifactApp> Default for OriginalEmissionSource<A>{fn default()->Self{Self{input:ManuallyDrop::new(None),host:ManuallyDrop::new(None),host_mutation:ManuallyDrop::new(None),host_emit:ManuallyDrop::new(None),host_base:None,host_metadata:None,host_finished:false,verb:ManuallyDrop::new(None),offset:0,verb_source:None,retirement:Default::default(),construction:Default::default(),body:None,caller:ManuallyDrop::new(None),binding:None,decoder:None,frame:Default::default(),failure:ManuallyDrop::new(None),bound:false,bind_slot:None}}}
impl<A:ArtifactApp> OriginalEmissionSource<A>{
 semio_framework_value::initialization::original_empty_fields!(INITIAL_FIELDS, initial_field_demands, initialize_field_at;
    input = ManuallyDrop::new(None),
    host = ManuallyDrop::new(None),
    host_mutation = ManuallyDrop::new(None),
    host_emit = ManuallyDrop::new(None),
    host_base = None,
    host_metadata = None,
    host_finished = false,
    verb = ManuallyDrop::new(None),
    offset = 0,
    verb_source = None,
    retirement = Default::default(),
    construction = Default::default(),
    body = None,
    caller = ManuallyDrop::new(None),
    binding = None,
    decoder = None,
    frame = Default::default(),
    failure = ManuallyDrop::new(None),
    bound = false,
    bind_slot = None,
 );
 fn bind(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let d=fixed::<Self>();let body=cx.retained_grant().maximum_copy_bytes;let binding=OriginalSourceBinding::borrow(cx);
  let Self{frame,failure,bind_slot,body:body_slot,binding:binding_slot,decoder,..}=self;
  let done=born(cx,bind_slot,frame,failure,d,|native|{*body_slot=Some(body);*binding_slot=Some(binding);*decoder=Some((native.ledger_identity(),native.retirement_recipient_identity().ok_or_else(refusal)?));Ok(())})?;
  if done{self.bind_slot=None;self.bound=true}Ok(done)
 }
 /// 🏛️ Classifies and admits one actual owned host source before its mutation producer executes.
 pub fn admit_host(&mut self,declaration:&'static OriginalHostConfigurationDeclaration<A::ConfigMutation>,verb:&str,args:&mut Option<semio_framework_value::DslValue>,base:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.bound{self.bind(cx)?;return Ok(false)}
  self.validate(cx)?;if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{return Ok(false)}}
  if self.host_base.is_some_and(|original|original!=base){return Err(refusal().into())}
  if !self.prepare_host_verb(verb,cx)?{return Ok(false)}
  if self.host.is_some(){return Ok(true)}OriginalHostConfiguration::admit(declaration,args,cx,&mut self.construction,&mut self.host)
 }
 fn prepare_host_verb(&mut self,verb:&str,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let source=(verb.as_ptr()as usize,verb.len());if self.verb_source.is_some_and(|original|original!=source){return Err(refusal().into())}
  if self.verb.is_none(){let d=RetirementDemand{capacity_bytes:verb.len(),..fixed::<Option<String>>()};built(cx,&mut self.construction,&mut self.verb,original(d),||{self.verb_source=Some(source);Ok((String::with_capacity(verb.len()),progress(d)))})?;return Ok(false)}
  if self.offset<verb.len(){let mut end=(self.offset+64).min(verb.len());while !verb.is_char_boundary(end){end-=1}let d=RetirementDemand{copy_bytes:end-self.offset+2*size_of::<usize>(),depth:1,..Default::default()};let mut done=None;built(cx,&mut self.construction,&mut done,original(d),||{self.verb.as_mut().unwrap().push_str(&verb[self.offset..end]);self.offset=end;Ok(((),progress(d)))})?;return Ok(false)}Ok(true)
 }
 /// 🪪️ Pins the actual originating actor backing and instance while the original metadata owner stays retained.
 pub fn pin_host_metadata(&mut self,meta:&ActionMeta,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;let witness=(meta.actor.as_ptr()as usize,meta.actor.len(),meta.instance_id);if let Some(original)=self.host_metadata{return if original==witness{Ok(true)}else{Err(refusal().into())}}let d=fixed::<Option<(usize,usize,u32)>>();built(cx,&mut self.construction,&mut self.host_metadata,original(d),||Ok((witness,progress(d))))}
 fn validate_host_metadata(&self,meta:&ActionMeta)->Result<(),OriginalTurnFailure>{if self.host_metadata!=Some((meta.actor.as_ptr()as usize,meta.actor.len(),meta.instance_id)){return Err(refusal().into())}Ok(())}
 /// ⚓️ The following verb pins its actual Store frontier only after preceding typing commits have published.
 pub fn pin_host_base(&mut self,base:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if let Some(original)=self.host_base{return if original==base{Ok(true)}else{Err(refusal().into())}}let d=fixed::<Option<[u8;32]>>();built(cx,&mut self.construction,&mut self.host_base,original(d),||Ok((base,progress(d))))}
 pub fn host_active(&self)->bool{self.host.is_some()&&!self.host_finished}
 /// 🧭️ Whether an unfinished source was admitted for another verb source, i.e. a refused press left it behind and the next action must retire it first.
 pub fn abandoned_by(&self,verb:&str)->bool{self.input.is_none()&&self.pending()&&self.verb_source.is_some_and(|source|source!=(verb.as_ptr()as usize,verb.len()))}
 pub fn host_args(&self)->Option<&semio_framework_value::DslValue>{self.host.as_ref().and_then(|host|host.args())}
 /// 🧱️ The accepted native mutation enters a retained emission with its original text allocation.
 pub fn advance_host(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.host_emit.is_some(){return Ok(true)}let host=self.host.as_mut().ok_or_else(refusal)?;
  if self.host_mutation.is_none(){if host.ready(){host.take_into(&mut self.host_mutation,cx)?;}else{host.advance(cx)?;}return Ok(false)}
  let d=RetirementDemand{capacity_bytes:size_of::<A::ConfigMutation>(),..fixed::<(Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>,Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>,Option<A::ConfigMutation>)>()};
  built(cx,&mut self.construction,&mut self.host_emit,original(d),||{let mut values=Vec::with_capacity(1);values.push(self.host_mutation.take().ok_or_else(refusal)?);Ok((Emit::config(values),progress(d)))})
 }
 /// 🈳️ A genuinely settled host control publishes an explicit empty source without invoking its app producer.
 pub fn finish_empty_host(&mut self,verb:&str,meta:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate_host_metadata(meta.as_ref().ok_or_else(refusal)?)?;if self.admit_empty(verb,meta,cx)?{self.host_finished=true;return Ok(true)}Ok(false)}
 /// 📬️ The actual settled emission and original metadata move together into mounted input custody.
 pub fn finish_host(&mut self,settled:Option<bool>,meta:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.host_finished{return Ok(true)}self.validate_host_metadata(meta.as_ref().ok_or_else(refusal)?)?;if settled.is_none()||self.host_emit.is_none()||self.verb.is_none()||meta.is_none(){return Err(refusal().into())}
  let d=fixed::<(OriginalEmissionInput<A>,OriginalEmissionInput<A>)>();if built(cx,&mut self.construction,&mut self.input,original(d),||Ok((OriginalEmissionInput{retain_composed_result:false,verb:self.verb.take().unwrap(),meta:meta.take().unwrap(),emit:self.host_emit.take().unwrap()},progress(d))))?{self.host_finished=true;return Ok(true)}Ok(false)
 }
 /// 🧳️ Receives an already accepted producer input without changing any metadata or emission backing.
 pub fn admit_owned(&mut self,input:&mut Option<OriginalEmissionInput<A>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.bound{self.bind(cx)?;return Ok(false)}
  self.validate(cx)?;if self.verb.is_some()||self.verb_source.is_some(){return Err(refusal().into())}if self.input.is_some(){return if input.is_none(){Ok(true)}else{Err(refusal().into())}}
  if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{return Ok(false)}}
  if input.is_none(){return Err(refusal().into())}let d=fixed::<(OriginalEmissionInput<A>,OriginalEmissionInput<A>)>();built(cx,&mut self.construction,&mut self.input,original(d),||Ok((input.take().unwrap(),progress(d))))
 }
 /// 📥️ An empty gesture moves the original verb and metadata only inside its paid producer action.
 pub fn admit_empty(&mut self,verb:&str,meta:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.bound{self.bind(cx)?;return Ok(false)}self.validate(cx)?;if self.input.is_some(){return Ok(true)}if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{return Ok(false)}}if meta.is_none(){return Err(refusal().into())}let source=(verb.as_ptr()as usize,verb.len());if self.verb_source.is_some_and(|original|original!=source){return Err(refusal().into())}if self.verb.is_none(){let d=RetirementDemand{capacity_bytes:verb.len(),..fixed::<Option<String>>()};built(cx,&mut self.construction,&mut self.verb,original(d),||{self.verb_source=Some(source);Ok((String::with_capacity(verb.len()),progress(d)))})?;return Ok(false)}if self.offset<verb.len(){let mut end=(self.offset+64).min(verb.len());while !verb.is_char_boundary(end){end-=1}let d=RetirementDemand{copy_bytes:end-self.offset+2*size_of::<usize>(),depth:1,..Default::default()};let mut done=None;built(cx,&mut self.construction,&mut done,original(d),||{self.verb.as_mut().unwrap().push_str(&verb[self.offset..end]);self.offset=end;Ok(((),progress(d)))})?;return Ok(false)}let d=fixed::<(OriginalEmissionInput<A>,OriginalEmissionInput<A>)>();built(cx,&mut self.construction,&mut self.input,original(d),||Ok((OriginalEmissionInput{retain_composed_result:false,verb:self.verb.take().unwrap(),meta:meta.take().unwrap(),emit:Emit::default()},progress(d))))}
 fn validate_source(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.is_some_and(|binding|binding.matches(cx))||self.decoder!=cx.native_receiving_identity(){return Err(refusal().into())}Ok(())}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{self.validate_source(cx)?;if let Some(caller)=self.caller.as_ref(){caller.validate_context(cx)?}Ok(())}
 pub fn pending(&self)->bool{self.bound||self.failure.is_some()||!self.frame.terminal_is_empty()||self.body.is_some()||self.input.is_some()||self.verb.is_some()||self.caller.is_some()||self.host.is_some()||self.host_mutation.is_some()||self.host_emit.is_some()||!self.retirement.is_empty()||!self.construction.terminal_is_empty()}
 pub fn close_demands(&self)->Result<RetirementDemand,ValueError>{if let Some(host)=self.host.as_ref(){return if host.terminal_is_empty(){Ok(OriginalHostConfiguration::<A::ConfigMutation>::release_demands())}else{host.close_demands()}}if !self.retirement.is_empty(){return self.retirement.demands(self.body.ok_or_else(refusal)?)}if self.host_mutation.is_some(){return self.retirement.next_owner_demands::<A::ConfigMutation>(true,&None,self.body.ok_or_else(refusal)?)}if self.host_emit.is_some(){return self.retirement.next_owner_demands::<Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>>(true,&None,self.body.ok_or_else(refusal)?)}if self.input.is_some(){return self.retirement.next_owner_demands::<OriginalEmissionInput<A>>(true,&None,self.body.ok_or_else(refusal)?)}if self.verb.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,self.body.ok_or_else(refusal)?)}if self.failure.is_some(){return self.retirement.next_owner_demands::<OriginalConstructionFailure>(true,&None,self.body.ok_or_else(refusal)?)}if !self.construction.terminal_is_empty(){return Ok(self.construction.close_demand())}if let Some(caller)=self.caller.as_ref(){return Ok(caller.retirement_demands())}if !self.frame.terminal_is_empty(){return Ok(self.frame.close_demand())}if self.body.is_some()||self.bound{return Ok(fixed::<Self>())}Ok(Default::default())}
 /// 🪦️ The same original caller closes the retained input before its real loan returns.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.pending(){return Ok(true)}if self.binding.is_some(){self.validate_source(cx)?;}if let Some(host)=self.host.as_mut(){if host.terminal_is_empty(){let d=OriginalHostConfiguration::<A::ConfigMutation>::release_demands();retired(cx,d,|_|{self.host.take();Ok(RetainedCloneStep::Progress(progress(d)))})?;}else{host.close_step(cx)?;}return Ok(false)}if self.input.is_none()&&self.verb.is_none()&&self.host_mutation.is_none()&&self.host_emit.is_none()&&self.failure.is_none()&&self.retirement.is_empty(){if !self.construction.terminal_is_empty(){unbuilt(cx,&mut self.construction)?;return Ok(false)}if let Some(caller)=self.caller.as_mut(){caller.close_step(cx.original_source_parent()?,cx)?;if caller.terminal_is_empty(){self.caller.take();}return Ok(false)}if !self.frame.terminal_is_empty(){self.frame.close_step(cx)?;return Ok(false)}}let d=self.close_demands()?;if !self.retirement.is_empty(){let body=self.body.unwrap();retired_poll(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}retired(cx,d,|effect|{if self.host_mutation.is_some(){return Ok(self.retirement.begin_granted(&mut self.host_mutation,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))}if self.host_emit.is_some(){return Ok(self.retirement.begin_granted(&mut self.host_emit,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))}if self.input.is_some(){return Ok(self.retirement.begin_granted(&mut self.input,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))}if self.verb.is_some(){return Ok(self.retirement.begin_granted(&mut self.verb,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))}if self.failure.is_some(){return Ok(self.retirement.begin_granted(&mut self.failure,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))}self.body=None;self.binding=None;self.decoder=None;self.offset=0;self.verb_source=None;self.host_base=None;self.host_metadata=None;self.host_finished=false;self.bound=false;self.bind_slot=None;Ok(RetainedCloneStep::Complete(progress(d)))})?;Ok(!self.pending())}
}
impl<A:ArtifactApp> Drop for OriginalEmissionSource<A>{fn drop(&mut self){assert!(std::thread::panicking()||!self.pending(),"original emission producer requires paid physical closure")}}
/// 🪪️ The incoming caller loan stays beside its original metadata and emitted bodies until their paid handoff or close.
pub struct OriginalEmissionCapture<A:ArtifactApp>{body:usize,binding:Option<OriginalSourceBinding>,decoder:(NativeAllocationIdentity,u64),caller:ManuallyDrop<Option<OriginalCallerSourceLoan>>,input:ManuallyDrop<Option<OriginalEmissionInput<A>>>,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,closing:bool}
fn refusal()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original emission changed its actual source caller or lifecycle")}
fn fixed<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn original(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
impl<A:ArtifactApp> OriginalEmissionCapture<A>{
 /// 📏️ Seats only the fixed empty source cursor before any original body moves.
 pub fn birth_demands()->RetirementDemand{fixed::<(Self,Self)>()}
 /// 🎟️ A denied cursor birth leaves every input owner with its actual producer.
 pub fn admit(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<Self>)->Result<bool,OriginalTurnFailure>{if output.is_some(){return Err(refusal().into())}let binding=OriginalSourceBinding::borrow(cx);let body=cx.retained_grant().maximum_copy_bytes;let d=Self::birth_demands();let settled=built_with(cx,admission,output,original(d),|control|{let recipient=control.retirement_recipient_identity().ok_or_else(refusal)?;Ok((Self{body,binding:Some(binding),decoder:(control.ledger_identity(),recipient),caller:ManuallyDrop::new(None),input:ManuallyDrop::new(None),retirement:Default::default(),construction:Default::default(),closing:false},progress(d)))})?;if settled&&!admission.terminal_is_empty(){if let Some(owner)=output.as_mut(){std::mem::swap(&mut owner.construction,admission)}}Ok(settled)}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.is_some_and(|binding|binding.matches(cx))||cx.native_receiving_identity()!=Some(self.decoder){return Err(refusal().into())}if let Some(caller)=self.caller.as_ref(){if self.closing{caller.validate_retirement_context(cx)?}else{caller.validate_context(cx)?}}Ok(())}
 /// 📐️ Moves only original field headers; payload and ViewModel allocations retain their exact backing.
 pub fn input_demands()->RetirementDemand{fixed::<(OriginalEmissionInput<A>,OriginalEmissionInput<A>)>()}
 /// 📥️ Receives the actual producer slot only after its original caller loan has been funded.
 pub fn receive(&mut self,input:&mut Option<OriginalEmissionInput<A>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.closing{return Err(refusal().into())}if self.input.is_some(){return if input.is_none(){Ok(true)}else{Err(refusal().into())}}if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{return Ok(false)}}if input.is_none(){return Err(refusal().into())}let d=Self::input_demands();built(cx,&mut self.construction,&mut self.input,original(d),||Ok((input.take().unwrap(),progress(d))))}
 /// 👁️ Reads the exact retained original without cloning a ViewModel, operation or text field.
 pub fn borrow(&self)->Option<&OriginalEmissionInput<A>>{self.input.as_ref()}
 /// 🎯️ The original funded capture fixes its body policy before any close selection.
 pub fn original_body(&self)->usize{self.body}
 /// 📤️ The mounted constructor takes the original bodies and caller loan. The capture keeps its binding for paid construction retirement.
 pub fn handoff_into<T>(&mut self,cx:&mut StepContext<'_>,output:&mut Option<T>,demand:RetirementDemand,build:impl FnOnce(OriginalEmissionInput<A>,OriginalCallerSourceLoan,OriginalSourceBinding)->(T,RetainedCloneProgress))->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.closing||self.input.is_none()||self.caller.is_none()||output.is_some(){return Err(refusal().into())}let minimum=2*size_of::<OriginalEmissionInput<A>>()+size_of::<OriginalCallerSourceLoan>()+size_of::<OriginalSourceBinding>();if demand.copy_bytes<minimum||demand.depth==0{return Err(refusal().into())}built(cx,&mut self.construction,output,original(demand),||{let input=self.input.take().unwrap();let caller=self.caller.take().unwrap();let binding=self.binding.unwrap();Ok(build(input,caller,binding))})}
 /// 📏️ Quotes the actual input retirement or original caller return without mutating its selection.
 pub fn close_demands(&self,_body:usize)->Result<RetirementDemand,ValueError>{let body=self.body;if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.input.is_some(){return self.retirement.next_owner_demands::<OriginalEmissionInput<A>>(true,&None,body)}if !self.construction.terminal_is_empty(){return Ok(self.construction.close_demand())}if let Some(caller)=self.caller.as_ref(){return Ok(caller.retirement_demands())}if self.binding.is_some(){return Ok(fixed::<Option<OriginalSourceBinding>>())}Ok(Default::default())}
 /// ♻️ Cancellation closes the original metadata and emission before returning the same caller loan.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.terminal_is_empty(){return Ok(true)}self.validate(cx)?;self.closing=true;if !self.retirement.is_empty(){let d=self.retirement.demands(self.body)?;let body=self.body;retired_poll(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}if self.input.is_some(){let d=self.retirement.next_owner_demands::<OriginalEmissionInput<A>>(true,&None,self.body)?;retired(cx,d,|effect|Ok(self.retirement.begin_granted(&mut self.input,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))))?;return Ok(false)}if !self.construction.terminal_is_empty(){unbuilt(cx,&mut self.construction)?;return Ok(false)}if let Some(caller)=self.caller.as_mut(){caller.close_step(cx.original_source_parent()?,cx)?;if caller.terminal_is_empty(){self.caller.take();}return Ok(false)}let d=fixed::<Option<OriginalSourceBinding>>();retired(cx,d,|_|{self.binding=None;Ok(RetainedCloneStep::Complete(progress(d)))})?;Ok(self.terminal_is_empty())}
 /// 🈳️ Both the original payload and its actual caller authority have returned.
 pub fn terminal_is_empty(&self)->bool{self.binding.is_none()&&self.caller.is_none()&&self.input.is_none()&&self.retirement.is_empty()&&self.construction.terminal_is_empty()}
}
impl<A:ArtifactApp> Drop for OriginalEmissionCapture<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original emission capture retains source bodies or caller custody");}}

fn decimal_bytes(value:u64,bytes:&mut [u8;20])->&str{let mut value=value;let mut offset=20;loop{offset-=1;bytes[offset]=b'0'+(value%10)as u8;value/=10;if value==0{break}}std::str::from_utf8(&bytes[offset..]).unwrap()}
/// 🧾️ The admission receipt identifies the actual mounted operation whose original outbox owns mutation delivery.
pub fn admit_original_emission_receipt(
 operation: semio_framework_job::Operation,
 cx: &mut StepContext<'_>,
 admission: &mut OriginalConstructionAdmission,
 output: &mut Option<semio_framework::kernel::InvocationResult>,
)->Result<bool,OriginalTurnFailure>{
 use semio_framework::kernel::{InvocationId,InvocationResult,UiDirtyScope,UndoGroup};
 use semio_framework_value::{DslValue,RetainedWorkOutcome};

 let mut id_bytes=[0;20];
 let mut generation_bytes=[0;20];
 let id=decimal_bytes(operation.operation.0,&mut id_bytes);
 let generation=decimal_bytes(operation.generation.0,&mut generation_bytes);
 let invocation_len="operation::".len()+id.len()+generation.len();
 let text_bytes="operationId".len()+"generation".len()+id.len()+generation.len()+invocation_len;
 let fields_bytes=2*size_of::<(String,DslValue)>();
 let demand=RetirementDemand{
  copy_bytes:2*size_of::<InvocationResult>()+text_bytes+fields_bytes,
  capacity_bytes:fields_bytes+text_bytes,
  depth:1,
  ..Default::default()
 };
 semio_framework_job::admit_original_construction_resumable(cx,admission,output,original(demand),1,|_,_|{
  let mut invocation=String::with_capacity(invocation_len);
  invocation.push_str("operation:");
  invocation.push_str(id);
  invocation.push(':');
  invocation.push_str(generation);
  let fields=vec![
   ("operationId".to_owned(),DslValue::String(id.to_owned())),
   ("generation".to_owned(),DslValue::String(generation.to_owned())),
  ];
  let result=InvocationResult{
   output:DslValue::Object(fields),
   mutations:Vec::new(),
   inverse_group:UndoGroup{
    invocation_id:InvocationId(invocation),
    mutations:Vec::new(),
    inverse_mutations:Vec::new(),
    member_edits:Vec::new(),
   },
   diagnostics:Vec::new(),
   requested_effects:Vec::new(),
   events:Vec::new(),
   ui_scope:UiDirtyScope::None,
   history_patch:None,
  };
  RetainedWorkOutcome{result:Ok((result,progress(demand))),work:1}
 })
}

/// 🪪️ A fixed admission receipt retains the same original source and receiving recipient until handoff.
#[derive(Clone,Copy)]
pub struct OriginalEmissionReceipt{operation:semio_framework_job::Operation,binding:semio_framework_job::OriginalSourceBinding,decoder:(NativeAllocationIdentity,u64)}
impl OriginalEmissionReceipt{
 pub fn capture(operation:semio_framework_job::Operation,cx:&semio_framework_job::StepContext<'_>)->Result<Self,semio_framework_job::OriginalTurnFailure>{let decoder=cx.native_receiving_identity().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original emission receipt has no receiving recipient"))?;Ok(Self{operation,binding:semio_framework_job::OriginalSourceBinding::borrow(cx),decoder})}
 pub fn operation(self,cx:&semio_framework_job::StepContext<'_>)->Result<semio_framework_job::Operation,semio_framework_job::OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original emission receipt changed its source or receiving recipient").into())}Ok(self.operation)}
}
