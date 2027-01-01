//! 🎟️ The original typed command, admitted wire and metadata remain in one source across denied turns.
#[path="📨️wire/🦀️.rs"]
pub mod original_wire;
pub use original_wire::ArtifactOriginalCommandWire;
#[path="🎟️proof/🦀️.rs"]pub mod original_qualification;
pub use original_qualification::OriginalToolQualification;
#[path="📥️admission/🦀️.rs"]pub mod original_admission;
#[path="🏃️runtime/🦀️.rs"]mod runtime;
pub use runtime::RUNTIME_COMMAND_WIRE_MAXIMUM;
#[path="🔁️resumes/🦀️.rs"]mod task_resumes;
pub use task_resumes::{TASK_RESUME_QUEUE_SLOTS,TaskResumeStep,TaskResumes};
pub use original_admission::OriginalCommandAdmission;
use super::{AdmittedToolCommand,PendingLatestWinsCommand,PreviewAdmissionMetadata};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ActionMeta;
use semio_framework_job::{OriginalCallerSourceLoan,OriginalConstructionAdmission,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,RetainedCloneStep,ValueError,ValueRefusalKind,retained_clone::{NativeAllocationIdentity,RetainedCloneClose}};
use semio_plugin_ownership::bounded_ownership::plugin_settle_value;
use crate::command_admission::{built,built_with,construction,fixed,paid,receipt,retired,stepped,unbuilt};
use std::mem::{ManuallyDrop,size_of};
/// 🧺️ The route retains every original input until its exact pending command receives custody.
pub struct OriginalTypedCommandSource<A:ArtifactApp>{
 abandoned:bool,
 held_by_intent:bool,
 qualification:ManuallyDrop<Option<Box<OriginalToolQualification>>>,registration:ManuallyDrop<Option<semio_plugin_job::original_declared_tools::DeclaredToolRegistrationAlias>>,admitting:ManuallyDrop<Option<Box<OriginalCommandAdmission>>>,
 producer:ManuallyDrop<Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactOriginalCommandProducer<A::Command>>>>,pub wire:ManuallyDrop<Option<semio_framework::action_bus::RetainedToolWireInput>>,action:Option<(usize,usize,usize)>,argument:Option<u8>,catalog:Option<usize>,qualified_action:Option<(usize,usize)>,
 pub runtime_input:ManuallyDrop<Option<Box<A::Command>>>,pub runtime_ignored:bool,pub host_event:bool,pub command:ManuallyDrop<Option<Box<A::Command>>>,pub admission:ManuallyDrop<Option<AdmittedToolCommand>>,preview_admission:ManuallyDrop<Option<PreviewAdmissionMetadata>>,
 pub preview_context: ManuallyDrop<Option<semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobContext<A>>>,
 pub preview_sealed_context: ManuallyDrop<Option<semio_plugin_decl_app::ArtifactOwnedContextHandle<A>>>,
 pub preview_frontier: Option<[u64; 4]>,
 pub metadata:ManuallyDrop<Option<ActionMeta>>,pub caller:ManuallyDrop<Option<OriginalCallerSourceLoan>>,pub operation:Option<semio_framework_job::Operation>,pub parent_run_authority:Option<semio_plugin_decl_app::ChildPublicationFence>,pub outbound_binding:Option<Option<[u8;32]>>,pub mounted_origin:Option<Option<semio_framework::kernel::MountedUiActionOrigin>>,pub picker_custody:Option<bool>,pub window_selection:Option<bool>,pub original_typing_ready:bool,pub tool_tag_ready:bool,pub tool_tag_dispatch:Option<bool>,pub receipt:Option<semio_plugin_job::original_emission::OriginalEmissionReceipt>,result:ManuallyDrop<Option<semio_framework::kernel::InvocationResult>>,refusal:ManuallyDrop<Option<semio_framework::Fault>>,
 body:Option<usize>,binding:Option<OriginalSourceBinding>,decoder:Option<(NativeAllocationIdentity,u64)>,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,
}
impl<A:ArtifactApp> Default for OriginalTypedCommandSource<A>{fn default()->Self{Self{abandoned:false,held_by_intent:false,qualification:ManuallyDrop::new(None),registration:ManuallyDrop::new(None),admitting:ManuallyDrop::new(None),producer:ManuallyDrop::new(None),wire:ManuallyDrop::new(None),action:None,argument:None,catalog:None,qualified_action:None,runtime_input:ManuallyDrop::new(None),runtime_ignored:false,host_event:false,command:ManuallyDrop::new(None),admission:ManuallyDrop::new(None),preview_admission:ManuallyDrop::new(None),preview_context:ManuallyDrop::new(None),preview_sealed_context:ManuallyDrop::new(None),preview_frontier:None,metadata:ManuallyDrop::new(None),caller:ManuallyDrop::new(None),operation:None,parent_run_authority:None,outbound_binding:None,mounted_origin:None,picker_custody:None,window_selection:None,original_typing_ready:false,tool_tag_ready:false,tool_tag_dispatch:None,receipt:None,result:ManuallyDrop::new(None),refusal:ManuallyDrop::new(None),body:None,binding:None,decoder:None,retirement:Default::default(),construction:Default::default()}}}
fn refused()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"typed command requires its complete original source and receiving recipient")}
impl<A:ArtifactApp> OriginalTypedCommandSource<A>{
 pub fn pending(&self)->bool{self.has_command_custody()||!self.construction.terminal_is_empty()}
 fn has_command_custody(&self)->bool{
    self.qualification.is_some()||self.registration.is_some()||self.admitting.is_some()
        ||self.producer.is_some()||self.wire.is_some()||self.body.is_some()
        ||self.runtime_input.is_some()||self.command.is_some()||self.admission.is_some()||self.preview_admission.is_some()||self.preview_context.is_some()||self.preview_sealed_context.is_some()
        ||self.metadata.is_some()||self.caller.is_some()||self.receipt.is_some()
        ||self.result.is_some()||!self.retirement.is_empty()
 }
 /// 🚷️ Gives up a command that ended without its receipt: everything it holds is returned before the next command is
 /// admitted, which would otherwise continue on its action, producer and arguments. A command that finds another's
 /// action in the source gives that one up the same way, whatever ended it.
 pub fn abandon(&mut self){self.abandoned=self.has_command_custody();}
 pub fn abandoned(&self)->bool{self.abandoned}
 /// 🚦️ Marks the command in admission as an intent's or a response's: an action waits for it, as they wait for an
 /// action's, so both take effect in the order they came.
 pub fn hold_by_intent(&mut self){self.held_by_intent=true;}
 pub fn held_by_intent(&self)->bool{self.held_by_intent}
 pub fn production_pending(&self)->bool{self.action.is_some()||self.argument.is_some()}
 pub fn argument_kind(&self)->Option<u8>{self.argument}
 pub fn select_argument(&mut self,assembled:bool,prepared:bool,cx:&mut StepContext<'_>)->Result<Option<u8>,OriginalTurnFailure>{self.validate(cx)?;if self.argument.is_some(){return Ok(self.argument)}let d=fixed::<Option<u8>>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.argument=Some(if assembled{0}else if prepared{1}else{2});Ok(receipt(d))})?;if self.argument.is_none(){cx.note_silent_gate("typed-source#select-argument-unpaid",None);}Ok(None)}
 /// 🪪️ Retains the validated host action origin under the same source loan as this command.
 pub fn bind_mounted_origin(&mut self,origin:Option<semio_framework::kernel::MountedUiActionOrigin>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if let Some(bound)=self.mounted_origin{return if bound==origin{Ok(true)}else{Err(refused().into())}}let d=fixed::<Option<Option<semio_framework::kernel::MountedUiActionOrigin>>>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.mounted_origin=Some(origin);Ok(receipt(d))})?;Ok(self.mounted_origin.is_some())}
 /// 🎟️ Retains whether this command carries a picker custody under the same source loan as this command.
 pub fn bind_picker_custody(&mut self,value:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if let Some(bound)=self.picker_custody{return if bound==value{Ok(true)}else{Err(refused().into())}}let d=fixed::<Option<bool>>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.picker_custody=Some(value);Ok(receipt(d))})?;Ok(self.picker_custody.is_some())}
 /// 🪟️ Retains whether this command carries a window selection under the same source loan as this command.
 pub fn bind_window_selection(&mut self,value:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if let Some(bound)=self.window_selection{return if bound==value{Ok(true)}else{Err(refused().into())}}let d=fixed::<Option<bool>>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.window_selection=Some(value);Ok(receipt(d))})?;Ok(self.window_selection.is_some())}
 pub fn command_ready(&self)->bool{self.command.is_some()&&self.producer.is_none()}
 pub fn input_ready(&self)->bool{self.command_ready()&&self.admission.is_some()&&self.qualification.is_none()&&self.registration.is_none()&&self.admitting.is_none()&&self.wire.is_none()}
 /// 📐️ Quotes the command, metadata and context slots moved to the preview request.
 pub fn preview_handoff_copy_bytes(&self) -> usize {
     size_of::<Option<Box<A::Command>>>()
         + size_of::<Option<AdmittedToolCommand>>()
         + size_of::<Option<PreviewAdmissionMetadata>>()
         + size_of::<Option<semio_plugin_decl_app::ArtifactOwnedContextHandle<A>>>()
 }

 /// 📨️ Moves the original command and raw wire while the typed source retains their admitted metadata.
 pub fn take_preview_input(&mut self) -> (Box<A::Command>, semio_framework::action_bus::RetainedToolWireInput) {
     assert!(self.input_ready() && self.preview_admission.is_none(), "preview handoff requires the complete original typed source");
     let command = self.command.take().unwrap();
     let (wire, metadata) = self.admission.take().unwrap().into_preview_parts();
     *self.preview_admission = Some(metadata);
     (command, wire)
 }
 pub fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.is_some_and(|source|source.matches(cx))||self.decoder!=cx.native_receiving_identity(){return Err(refused().into())}if let Some(caller)=self.caller.as_ref(){caller.validate_context(cx)?}Ok(())}
 /// 📥️ The fixed source is funded before its producer attaches any command or wire owner.
 pub fn admit(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.abandoned{if self.close_step(cx)?{self.abandoned=false;}cx.note_silent_gate("typed-source#refused-command-closing",None);return Ok(false)}
  if self.body.is_some(){self.validate(cx)?;return Ok(true)}
  let body=cx.retained_grant().maximum_copy_bytes;let binding=OriginalSourceBinding::borrow(cx);let d=fixed::<Self>();let mut admission=std::mem::take(&mut self.construction);let mut done=None;
  let settled=built_with(cx,&mut admission,&mut done,construction(d),|control|{self.body=Some(body);self.binding=Some(binding);self.decoder=Some((control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(refused)?));Ok(((),receipt(d)))});
  self.construction=admission;settled?;if self.body.is_none(){cx.note_silent_gate("typed-source#admit-construction-unpaid",None);}Ok(false)
 }
 /// 🪪️ Original metadata waits in its caller slot until the same actual strong source loan is admitted.
 pub fn capture_metadata(&mut self,metadata:&mut Option<ActionMeta>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.metadata.is_some(){return Ok(true)}if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{cx.note_silent_gate("typed-source#metadata-caller-loan-pending",None);return Ok(false)}}if metadata.is_none(){return Err(refused().into())}let d=fixed::<(ActionMeta,ActionMeta)>();let built=built(cx,&mut self.construction,&mut self.metadata,construction(d),||Ok((metadata.take().unwrap(),receipt(d))))?;if !built{cx.note_silent_gate("typed-source#metadata-construction-unpaid",None);}Ok(built)}
 /// 🫳️ A genuine typed receiver donates its original command and sealed wire together under the same source loan.
 pub fn capture_command(&mut self,command:&mut Option<Box<A::Command>>,wire:&mut Option<semio_framework::action_bus::RetainedToolWireInput>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.command.is_some()||self.wire.is_some()||command.is_none()||!wire.as_ref().is_some_and(semio_framework::action_bus::RetainedToolWireInput::original_is_sealed){return Err(refused().into())}if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{cx.note_silent_gate("typed-source#command-caller-loan-pending",None);return Ok(false)}}let d=fixed::<(Option<Box<A::Command>>,Option<Box<A::Command>>,Option<semio_framework::action_bus::RetainedToolWireInput>,Option<semio_framework::action_bus::RetainedToolWireInput>)>();stepped(cx,self,|s|&mut s.construction,d,|s|{*s.command=command.take();*s.wire=wire.take();Ok(receipt(d))})}
 /// 🎯️ A declared producer consumes the actual retained arguments once and returns the original typed command and wire.
 pub fn produce_action(&mut self,factory:&'static dyn semio_plugin_decl_app::tool_contract::ArtifactOriginalCommandProducerFactory<A::Command>,action:&str,args:&mut Option<semio_framework_value::DslValue>,fault:&mut Option<semio_framework::Fault>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;let identity=(action.as_ptr()as usize,action.len(),factory as*const _ as*const() as usize);if self.action.is_some_and(|old|old!=identity){self.abandon();cx.note_silent_gate("typed-source#left-behind-command-closing",None);return Ok(false)}if self.action.is_none(){let d=fixed::<Option<(usize,usize,usize)>>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.action=Some(identity);Ok(receipt(d))})?;cx.note_silent_gate("typed-source#produce-record-pending",None);return Ok(false)}if self.caller.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.caller,cx)?{cx.note_silent_gate("typed-source#produce-caller-loan-pending",None);return Ok(false)}}if self.command.is_some()||self.wire.is_some(){if self.command.is_none()||self.wire.is_none(){return Err(refused().into())}if self.producer.is_some(){self.close_producer(cx)?;cx.note_silent_gate("typed-source#producer-closing",None);return Ok(false)}return Ok(true)}if self.producer.is_none(){if factory.admit(cx,&mut self.construction,&mut self.producer)?&&self.producer.is_none(){return Err(refused().into())}cx.note_silent_gate("typed-source#producer-admit-pending",None);return Ok(false)}let producer=self.producer.as_mut().unwrap();if !producer.ready(){producer.advance(action,args,fault,cx)?;cx.note_silent_gate("typed-source#producer-advance-pending",None);return Ok(false)}producer.take_into(&mut self.command,&mut self.wire,cx)?;cx.note_silent_gate("typed-source#producer-take-pending",None);Ok(false)}
 fn close_producer(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(producer)=self.producer.as_mut()else{return Ok(true)};if !producer.terminal_is_empty(){cx.with_original_retirement(|cx|producer.close_step(cx))?;return Ok(false)}let d=RetirementDemand{copy_bytes:size_of::<Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactOriginalCommandProducer<A::Command>>>>(),release_bytes:std::mem::size_of_val(&**producer),depth:1,..Default::default()};retired(cx,d,|effect|{self.producer.take();paid(effect,||RetainedCloneStep::Progress(receipt(d)))})?;Ok(self.producer.is_none())}

 /// 🚧️ Incoming control signals require the actual action's retained catalog lease before any producer or typing effect.
 pub fn qualify_action(&mut self,catalog:semio_plugin_job::original_declared_tools::DeclaredToolCatalogSource<'_>,action:&str,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;let identity=&*catalog as*const _ as usize;let verb=(action.as_ptr()as usize,action.len());
  if self.catalog.is_some_and(|old|old!=identity)||self.qualified_action.is_some_and(|old|old!=verb){return Err(refused().into())}
  if self.qualified_action.is_none(){if self.qualification.is_some()||self.registration.is_some()||self.admitting.is_some()||self.admission.is_some(){return Err(refused().into())}let d=fixed::<(Option<usize>,Option<(usize,usize)>)>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.catalog=Some(identity);s.qualified_action=Some(verb);Ok(receipt(d))})?;cx.note_silent_gate("typed-source#qualify-record-pending",None);return Ok(false)}
  if let Some(qualification)=self.qualification.as_mut(){if qualification.terminal_is_empty()||qualification.taken(){self.close_qualification(cx)?;}else if qualification.ready(){qualification.take_into(&mut self.registration,cx)?;}else{qualification.advance(action,cx)?;}cx.note_silent_gate("typed-source#qualify-in-flight",None);return Ok(false)}
  if let Some(row)=self.registration.as_ref(){if row.owner!=semio_plugin_decl_app::tool_contract::ToolOwnerWitness::of::<A>()||row.key.tool_id!=action{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"direct action differs from its original registered tool").into())}return Ok(true)}
  if let Some(admission)=self.admission.as_ref(){if admission.verb!=action{return Err(refused().into())}return Ok(true)}
  if let Some(admitting)=self.admitting.as_ref(){if !admitting.matches_registered_action(action){return Err(refused().into())}return Ok(true)}
  OriginalToolQualification::admit(catalog,action,cx,&mut self.construction,&mut self.qualification)?;cx.note_silent_gate("typed-source#qualify-admit-pending",None);Ok(false)
 }
 /// 🏛️ Qualification, canonical metadata copying and final wire admission retain the same original catalog lease across turns.
 pub fn admit_wire(&mut self,catalog:semio_plugin_job::original_declared_tools::DeclaredToolCatalogSource<'_>,verb:&str,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;let identity=&*catalog as*const _ as usize;if self.catalog.is_some_and(|original|original!=identity){return Err(refused().into())}if self.catalog.is_none(){let d=fixed::<Option<usize>>();stepped(cx,self,|s|&mut s.construction,d,|s|{s.catalog=Some(identity);Ok(receipt(d))})?;cx.note_silent_gate("typed-source#wire-catalog-record-pending",None);return Ok(false)}if let Some(admitting)=self.admitting.as_mut(){if admitting.terminal_is_empty()||admitting.taken(){self.close_admitting(cx)?;}else if admitting.ready(){admitting.take_into(&mut self.admission,cx)?;}else{admitting.advance(verb,cx)?;}cx.note_silent_gate("typed-source#wire-admitting-in-flight",None);return Ok(false)}if self.admission.is_some(){return Ok(true)}if let Some(qualification)=self.qualification.as_mut(){if qualification.terminal_is_empty()||qualification.taken(){self.close_qualification(cx)?;}else if qualification.ready(){qualification.take_into(&mut self.registration,cx)?;}else{qualification.advance(verb,cx)?;}cx.note_silent_gate("typed-source#wire-qualification-in-flight",None);return Ok(false)}if self.registration.is_some(){OriginalCommandAdmission::admit::<A>(&mut self.registration,&mut self.wire,verb,cx,&mut self.construction,&mut self.admitting)?;cx.note_silent_gate("typed-source#wire-command-admission-pending",None);return Ok(false)}OriginalToolQualification::admit(catalog,verb,cx,&mut self.construction,&mut self.qualification)?;cx.note_silent_gate("typed-source#wire-qualification-admit-pending",None);Ok(false)}
 fn close_qualification(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(owner)=self.qualification.as_mut()else{return Ok(true)};if !owner.terminal_is_empty(){cx.with_original_retirement(|cx|owner.close_step(cx))?;return Ok(false)}let mut d=OriginalToolQualification::release_demands();d.copy_bytes=size_of::<Option<Box<OriginalToolQualification>>>();retired(cx,d,|effect|{self.qualification.take();paid(effect,||RetainedCloneStep::Progress(receipt(d)))})?;Ok(self.qualification.is_none())}
 fn close_admitting(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(owner)=self.admitting.as_mut()else{return Ok(true)};if !owner.terminal_is_empty(){cx.with_original_retirement(|cx|owner.close_step(cx))?;return Ok(false)}let mut d=OriginalCommandAdmission::release_demands();d.copy_bytes=size_of::<Option<Box<OriginalCommandAdmission>>>();retired(cx,d,|effect|{self.admitting.take();paid(effect,||RetainedCloneStep::Progress(receipt(d)))})?;Ok(self.admitting.is_none())}
 pub fn metadata(&self)->Result<&ActionMeta,ValueError>{self.metadata.as_ref().ok_or_else(refused)}
 pub fn original_body(&self)->Result<usize,ValueError>{self.body.ok_or_else(refused)}
 pub fn original_decoder(&self)->Result<(NativeAllocationIdentity,u64),ValueError>{self.decoder.ok_or_else(refused)}
 pub fn original_binding(&self)->Result<OriginalSourceBinding,ValueError>{self.binding.ok_or_else(refused)}
 /// 📤️ The original pending frame is written once into its preadmitted fixed registry slot.
 pub fn handoff(&mut self,cx:&mut StepContext<'_>,output:&mut Option<PendingLatestWinsCommand<A>>,machines:&mut semio_plugin_scrub_host::ToolMachineRuntime<A::Snapshot,A::Mutation,A::Config,A::ConfigMutation>,tag:&mut Option<semio_plugin_scrub_host::ToolTag>,build:impl FnOnce(&mut Self)->PendingLatestWinsCommand<A>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.input_ready()||self.metadata.is_none()||self.caller.is_none()||output.is_some(){return Err(refused().into())}let d=fixed::<(PendingLatestWinsCommand<A>,PendingLatestWinsCommand<A>)>();semio_plugin_scrub_host::admit_original_tagged(machines,self.operation.ok_or_else(refused)?.operation.0,tag,output,d,cx,||build(self))}
 /// 🧾️ Receipt construction and final source handoff occupy separate original funded turns.
 pub fn advance_receipt(&mut self,cx:&mut StepContext<'_>)->Result<Option<semio_framework::kernel::InvocationResult>,OriginalTurnFailure>{
  self.validate(cx)?;
  let stamp=self.receipt.ok_or_else(refused)?;
  let operation=stamp.operation(cx)?;
  if self.result.is_none(){
   semio_plugin_job::original_emission::admit_original_emission_receipt(operation,cx,&mut self.construction,&mut self.result)?;
   cx.note_silent_gate("typed-source#receipt-emission-admit-pending",None);
   return Ok(None)
  }
  if self.qualification.is_some()||self.registration.is_some()||self.admitting.is_some()||self.producer.is_some()
   ||self.wire.is_some()||self.runtime_input.is_some()||self.command.is_some()||self.admission.is_some()||self.preview_admission.is_some()||self.preview_context.is_some()||self.preview_sealed_context.is_some()
   ||self.metadata.is_some()||self.caller.is_some()||!self.retirement.is_empty(){
   return Err(refused().into())
  }
  if !self.construction.terminal_is_empty(){
   cx.with_original_retirement(|cx|unbuilt(cx,&mut self.construction))?;
   cx.note_silent_gate("typed-source#receipt-construction-closing",None);
   return Ok(None)
  }
  let demand=fixed::<(semio_framework::kernel::InvocationResult,semio_framework::kernel::InvocationResult,Self)>();
  let mut output=None;
  crate::command_admission::forwarded(cx,demand,|effect|paid(effect,||{
   output=self.result.take();
   self.body=None;
   self.binding=None;
   self.decoder=None;
   self.operation=None;self.parent_run_authority=None;self.outbound_binding=None;self.mounted_origin=None;self.picker_custody=None;self.window_selection=None;
   self.original_typing_ready=false;
   self.tool_tag_ready=false;
   self.tool_tag_dispatch=None;
   self.receipt=None;
   self.action=None;self.held_by_intent=false;
   self.argument=None;
   self.catalog=None;
   self.qualified_action=None;
   RetainedCloneStep::Complete(receipt(demand))
  }))?;
  if output.is_none(){cx.note_silent_gate("typed-source#receipt-forward-unpaid",None);}
  Ok(output)
 }
 /// 🚫️ A refusal the program survives ([`semio_framework_job::contained_fault`]) is held until the command in custody has returned, so the next command finds an empty source; only a failure that ends the turn passes through.
 pub fn settle_refusal<T>(&mut self,outcome:Result<Option<T>,OriginalTurnFailure>)->Result<Option<T>,OriginalTurnFailure>{let failure=match outcome{Ok(value)=>return Ok(value),Err(failure)=>failure};if self.refusal.is_some()||!self.has_command_custody(){return Err(failure)}let Some(mut fault)=semio_framework_job::contained_fault(&failure)else{return Err(failure)};if failure.primary_value().is_some_and(|error|error.kind==ValueRefusalKind::InvalidValue){fault.code=semio_framework::FaultCode::new("command.refused");}*self.refusal=Some(fault);Ok(None)}
 /// ♻️ One turn of returning a refused command's custody: `None` while no refusal is held, `Ok(None)` while custody remains, then the refusal itself.
 pub fn refused_turn<T>(&mut self,cx:&mut StepContext<'_>)->Option<Result<Option<T>,OriginalTurnFailure>>{if self.refusal.is_none(){return None}while self.pending()&&!cx.retirement_should_yield(){let before=(cx.retained_progress(),cx.original_work_units_spent());if let Err(failure)=cx.with_original_retirement(|cx|self.close_step(cx)){return Some(Err(failure))}if (cx.retained_progress(),cx.original_work_units_spent())==before{break}}if self.pending(){cx.note_silent_gate("typed-source#refused-custody-closing",None);return Some(Ok(None))}self.refusal.take().map(|fault|Err(fault.into()))}
 /// 🧮️ Quotes the items the next close step posts: the live producer's, else one.
 pub fn close_items(&self)->usize{if !self.has_command_custody(){return self.construction.close_items()}if self.qualification.is_none()&&self.admitting.is_none(){self.producer.as_ref().filter(|producer|!producer.terminal_is_empty()).map_or(1,|producer|producer.close_items())}else{1}}
 pub fn close_demands(&self)->Result<RetirementDemand,ValueError>{if !self.has_command_custody(){return Ok(self.construction.close_demand())}let body=self.body.unwrap_or(0);if let Some(owner)=self.qualification.as_ref(){return if owner.terminal_is_empty(){let mut d=OriginalToolQualification::release_demands();d.copy_bytes=size_of::<Option<Box<OriginalToolQualification>>>();Ok(d)}else{owner.close_demands()}}if let Some(owner)=self.admitting.as_ref(){return if owner.terminal_is_empty(){let mut d=OriginalCommandAdmission::release_demands();d.copy_bytes=size_of::<Option<Box<OriginalCommandAdmission>>>();Ok(d)}else{owner.close_demands()}}if let Some(producer)=self.producer.as_ref(){return if producer.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactOriginalCommandProducer<A::Command>>>>(),release_bytes:std::mem::size_of_val(&**producer),depth:1,..Default::default()})}else{producer.close_demands(body)}}if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.result.is_some(){return self.retirement.next_owner_demands::<semio_framework::kernel::InvocationResult>(true,&None,body)}if self.metadata.is_some(){return self.retirement.next_owner_demands::<ActionMeta>(true,&None,body)}if self.runtime_input.is_some(){return self.retirement.next_owner_demands::<Box<A::Command>>(true,&None,body)}if self.command.is_some(){return self.retirement.next_owner_demands::<Box<A::Command>>(true,&None,body)}if self.admission.is_some(){return self.retirement.next_owner_demands::<AdmittedToolCommand>(true,&None,body)}if self.preview_context.is_some(){return self.retirement.next_owner_demands::<semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobContext<A>>(true,&None,body)}if self.preview_sealed_context.is_some(){return self.retirement.next_owner_demands::<semio_plugin_decl_app::ArtifactOwnedContextHandle<A>>(true,&None,body)}if self.preview_admission.is_some(){return self.retirement.next_owner_demands::<PreviewAdmissionMetadata>(true,&None,body)}if self.wire.is_some(){return self.retirement.next_owner_demands::<semio_framework::action_bus::RetainedToolWireInput>(true,&None,body)}if self.registration.is_some(){return self.retirement.next_owner_demands::<semio_plugin_job::original_declared_tools::DeclaredToolRegistrationAlias>(true,&None,body)}if let Some(caller)=self.caller.as_ref(){return Ok(caller.retirement_demands())}if self.body.is_some(){return Ok(fixed::<Self>())}Ok(Default::default())}
 /// 🪦️ Cancellation keeps the original command and decoder-bound wire until each defining owner returns.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.has_command_custody(){return unbuilt(cx,&mut self.construction)}if !self.binding.is_some_and(|source|source.matches(cx))||self.decoder!=cx.native_receiving_identity(){return Err(refused().into())}if let Some(caller)=self.caller.as_ref(){caller.validate_retirement_context(cx)?;}if self.qualification.is_some(){self.close_qualification(cx)?;return Ok(false)}if self.admitting.is_some(){self.close_admitting(cx)?;return Ok(false)}if self.producer.is_some(){self.close_producer(cx)?;return Ok(false)}if self.registration.is_none()&&self.wire.is_none()&&self.runtime_input.is_none()&&self.command.is_none()&&self.admission.is_none()&&self.preview_admission.is_none()&&self.preview_context.is_none()&&self.preview_sealed_context.is_none()&&self.metadata.is_none()&&self.result.is_none()&&self.retirement.is_empty(){if let Some(caller)=self.caller.as_mut(){caller.close_step(cx.original_source_parent()?,cx)?;if caller.terminal_is_empty(){self.caller.take();}return Ok(false)}if !unbuilt(cx,&mut self.construction)?{return Ok(false)}}
  let d=self.close_demands()?;let body=self.body.unwrap_or(0);
  retired(cx,d,|effect|{
   if !self.retirement.is_empty(){return plugin_settle_value(self.retirement.step_granted(body,effect))}
   let idle=RetainedCloneStep::Progress(Default::default());
   if self.result.is_some(){return Ok(self.retirement.begin_granted(&mut self.result,effect).result?.unwrap_or(idle))}
   if self.metadata.is_some(){return Ok(self.retirement.begin_granted(&mut self.metadata,effect).result?.unwrap_or(idle))}
   if self.runtime_input.is_some(){return Ok(self.retirement.begin_granted(&mut self.runtime_input,effect).result?.unwrap_or(idle))}
   if self.command.is_some(){return Ok(self.retirement.begin_granted(&mut self.command,effect).result?.unwrap_or(idle))}
   if self.admission.is_some(){return Ok(self.retirement.begin_granted(&mut self.admission,effect).result?.unwrap_or(idle))}
   if self.preview_context.is_some(){return Ok(self.retirement.begin_granted(&mut self.preview_context,effect).result?.unwrap_or(idle))}
   if self.preview_sealed_context.is_some(){return Ok(self.retirement.begin_granted(&mut self.preview_sealed_context,effect).result?.unwrap_or(idle))}
   if self.preview_admission.is_some(){return Ok(self.retirement.begin_granted(&mut self.preview_admission,effect).result?.unwrap_or(idle))}
    if self.wire.is_some(){return Ok(self.retirement.begin_granted(&mut self.wire,effect).result?.unwrap_or(idle))}
   if self.registration.is_some(){return Ok(self.retirement.begin_granted(&mut self.registration,effect).result?.unwrap_or(idle))}
   paid(effect,||{self.runtime_ignored=false;self.host_event=false;self.operation=None;self.parent_run_authority=None;self.outbound_binding=None;self.mounted_origin=None;self.picker_custody=None;self.window_selection=None;self.original_typing_ready=false;self.tool_tag_ready=false;self.tool_tag_dispatch=None;self.receipt=None;self.action=None;self.held_by_intent=false;self.argument=None;self.catalog=None;self.qualified_action=None;self.preview_frontier=None;self.body=None;self.binding=None;self.decoder=None;RetainedCloneStep::Complete(receipt(d))})
  })?;Ok(!self.pending())}
}
impl<A:ArtifactApp> Drop for OriginalTypedCommandSource<A>{fn drop(&mut self){assert!(std::thread::panicking()||!self.pending(),"typed command source reached Drop before original custody returned")}}
