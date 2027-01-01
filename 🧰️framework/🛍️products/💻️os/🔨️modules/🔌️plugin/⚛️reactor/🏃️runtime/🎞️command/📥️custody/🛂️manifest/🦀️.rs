//! 🛂️ Original manifest source, grammar and moved fields remain retained until paid return.
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_media::{ArtifactMediaExportHandle, ArtifactMediaExportPoll};
use crate::ops_ingress::DOCUMENT_COMMAND_ACTION_IDS;
use semio_framework::{Fault, FaultFrom, ViewModel};
use semio_framework_value::{FromValue, ToValue};
use semio_framework::kernel::InvocationResult;
use semio_framework::manifest::{CommandAddress as ManifestCommandAddress, CommandOwnerAddress as ManifestCommandOwnerAddress};
use semio_plugin_plugin_program::{Plugin, PluginProgram, decode_wire_serialized};
use semio_plugin_reactor_app::{OriginalMediaImport, PluginApp};
use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use serde_json::Value;
use crate::ops_typed_operations::drive_self_waking_ready;
use crate::ops_wire_limits::find_instance;
use semio_plugin_runtime_instances::inst_wire_frames::{instance_actor, with_instances_turn_mut};
use semio_framework_job::{OriginalCallerSourceLoan, OriginalTurnFailure, StepContext};
use store::os_pack::intrinsic::{RetainedIntrinsicBody, RetainedIntrinsicInput};
use semio_framework_value::{DslValue, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::{ManuallyDrop, size_of};

/// 🚪️ The fault that answers one refused command; `None` when the failure spent or retained anything and must fail the turn.
pub fn refusal_answer(failure:&OriginalTurnFailure)->Option<Fault>{failure.plain_refusal().cloned()}

#[path="metadata.rs"]mod metadata;
use metadata::OriginalManifestMetadata;
#[path="window-view.rs"]mod window_view;
use window_view::OriginalWindowViewBinding;
use semio_plugin_plugin_program::surface_context::OriginalSurfaceRefresh;
use crate::retired;
use semio_plugin_job_receiving::original_steps::{begun,fixed,funded,receipt,retired_poll};
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};

pub struct OriginalManifestCommandReceiving{
 construction:semio_framework_job::OriginalConstructionAdmission,
 metadata:ManuallyDrop<Option<Box<OriginalManifestMetadata>>>,projection:ManuallyDrop<Option<Box<OriginalWindowViewBinding>>>,context_ready:bool,action_mode_active:bool,refresh:ManuallyDrop<Option<Box<OriginalSurfaceRefresh>>>,refresh_ready:bool,charged:usize,
 pub identity:(semio_framework_job::OperationId,semio_framework_job::Generation),pub parent:usize,pub recipient:usize,pub clock:fn()->Option<u64>,deadline:u64,source:(usize,usize),
 loan:ManuallyDrop<Option<OriginalCallerSourceLoan>>,returning:bool,bytes:ManuallyDrop<Option<Vec<u8>>>,limits:store::os_pack::PackLimits,maximum:usize,parser:ManuallyDrop<Option<RetainedIntrinsicBody<'static>>>,raw_failure:ManuallyDrop<Option<OriginalCommandPackFailure>>,raw_place:ManuallyDrop<Option<semio_framework_job::OriginalDomainReservation<OriginalCommandPackFailure>>>,
 parsed:ManuallyDrop<Option<DslValue>>,args:ManuallyDrop<Option<DslValue>>,fields:[Option<String>;6],kind:u8,phase:u8,action:ManuallyDrop<Option<semio_framework::manifest::ActionAddress>>,action_close:ManuallyDrop<Option<ControlledRetirement<semio_framework::manifest::ActionAddress>>>,injection_source:ManuallyDrop<Option<DslValue>>,injection:ManuallyDrop<Option<Vec<(String,DslValue)>>>,injection_cursor:usize,injection_key:Option<String>,injection_value:Option<String>,injection_text:ManuallyDrop<Option<Vec<u8>>>,injection_text_close:ManuallyDrop<Option<ControlledRetirement<Vec<u8>>>>,address:ManuallyDrop<Option<ManifestCommandAddress>>,fault:ManuallyDrop<Option<Fault>>,closing:ManuallyDrop<Option<ControlledRetirement<DslValue>>>,fault_close:ManuallyDrop<Option<ControlledRetirement<Fault>>>,address_close:ManuallyDrop<Option<ControlledRetirement<ManifestCommandAddress>>>,result:ManuallyDrop<Option<InvocationResult>>,result_retirement:semio_framework_value::retained_clone::RetainedCloneClose,finished:bool,refusal:ManuallyDrop<Option<Fault>>,begun:bool,
}
/// 🧱️ The Pack limits one command ingress parse runs under: the preparation grant's capacity and depth, narrowed by [`store::os_pack::intrinsic::limits_releasable_within`] to the turn's release share of command ingress, so every backing the parse reserves is retired whole by one funded ingress step and no admitted command can wedge its own close.
fn ingress_pack_limits(grant:RetainedCloneGrant,release_share:usize,input_bytes:Option<usize>)->Result<store::os_pack::PackLimits,OriginalTurnFailure>{
 let mut limits=store::os_pack::PackLimits::default();
 limits.max_total_alloc=grant.maximum_capacity_bytes as u64;
 limits.max_depth=u16::try_from(grant.maximum_depth).map_err(|_|refusal("original ingress depth ceiling exceeds Pack u16"))?;
 if let Some(bytes)=input_bytes{limits.max_file_len=bytes as u64}
 store::os_pack::intrinsic::limits_releasable_within(limits,release_share).map_err(|_|refusal("original ingress release share cannot retire one parse frame stack"))
}
/// 🚪️ The settled answer of one manifest input: its invocation result, or the typed refusal of that single input (an `AppFrame::Error` reply; the turn and the source stay healthy).
pub type ManifestOutcome=Result<InvocationResult,Fault>;
#[doc(hidden)]
pub fn refusal(message:&'static str)->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvalidValue,message).into()}
#[doc(hidden)]
pub fn paid(cx:&mut StepContext<'_>,bytes:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
fn verify_manifest_invocation_fields(value: &DslValue, action: bool) -> Result<(), OriginalTurnFailure> {
    let DslValue::Object(fields) = value else { return Err(refusal("original invocation requires an object")); };
    if value.get("address").is_none() || value.get("arguments").is_none()
        || fields.iter().any(|(name, _)| !matches!(name.as_str(), "address" | "arguments") && !(action && name == "expectedDocumentRevision"))
    {
        return Err(refusal("original invocation has invalid fields"));
    }
    Ok(())
}

fn expected_action_document_revision(value: Option<&DslValue>) -> Result<Option<[u8; 32]>, OriginalTurnFailure> {
    match value.and_then(|value| value.get("expectedDocumentRevision")) {
        None => Ok(None),
        Some(DslValue::String(text)) => Ok(Some(protocol::local_interaction::parse_revision_hex(text)?)),
        Some(_) => Err(refusal("staged expected document revision requires canonical text")),
    }
}

fn field_mut<'a>(value:&'a mut DslValue,path:&[&str])->Result<&'a mut DslValue,OriginalTurnFailure>{let mut value=value;for name in path{let DslValue::Object(entries)=value else{return Err(refusal("original command address requires an object"))};value=&mut entries.iter_mut().find(|(key,_)|key==name).ok_or_else(||refusal("original command address field is missing"))?.1;}Ok(value)}
impl OriginalManifestCommandReceiving{
 pub fn admit(source:&mut Vec<u8>,artifact:bool,limits:store::os_pack::PackLimits,cx:&mut StepContext<'_>)->Result<Option<Self>,OriginalTurnFailure>{
  let parent=cx.original_source_parent()?.source_identity()?;let source_id=(source.as_ptr()as usize,source.len());let maximum=usize::try_from(limits.max_total_alloc).map_err(|_|refusal("original manifest allocation ceiling exceeds target"))?;let stored_limits=limits.clone();
  let d=RetirementDemand{copy_bytes:size_of::<Vec<u8>>(),..fixed::<Option<RetainedIntrinsicBody<'static>>>()};let mut created=None;
  funded(cx,d,|effect|{created=Some(match RetainedIntrinsicBody::new(RetainedIntrinsicInput::OwnedBytes(std::mem::take(source)),limits,maximum,effect){Ok(owner)=>(Some(owner),None),Err((original,RetainedIntrinsicInput::OwnedBytes(bytes)))=>{*source=bytes;(None,Some(OriginalCommandPackFailure{original}))},Err(_)=>unreachable!()});RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(receipt(d))),work:1})})?;
  let Some((parser,raw_failure))=created else{return Ok(None)};
  Ok(Some(Self{charged:0,construction:Default::default(),metadata:ManuallyDrop::new(None),projection:ManuallyDrop::new(None),context_ready:false,action_mode_active:false,refresh:ManuallyDrop::new(None),refresh_ready:false,identity:(cx.operation(),cx.generation()),parent,recipient:cx.original_recipient_identity(),clock:cx.clock_source(),deadline:cx.deadline_us(),source:source_id,loan:ManuallyDrop::new(None),returning:false,bytes:ManuallyDrop::new(None),limits:stored_limits,maximum,parser:ManuallyDrop::new(parser),raw_failure:ManuallyDrop::new(raw_failure),raw_place:ManuallyDrop::new(None),parsed:ManuallyDrop::new(None),args:ManuallyDrop::new(None),fields:Default::default(),kind:if artifact{6}else{0},phase:0,action:ManuallyDrop::new(None),action_close:ManuallyDrop::new(None),injection_source:ManuallyDrop::new(None),injection:ManuallyDrop::new(None),injection_cursor:0,injection_key:None,injection_value:None,injection_text:ManuallyDrop::new(None),injection_text_close:ManuallyDrop::new(None),address:ManuallyDrop::new(None),fault:ManuallyDrop::new(None),closing:ManuallyDrop::new(None),fault_close:ManuallyDrop::new(None),address_close:ManuallyDrop::new(None),result:ManuallyDrop::new(None),result_retirement:Default::default(),finished:false,refusal:ManuallyDrop::new(None),begun:false}))
 }
 pub fn identity(&self)->(semio_framework_job::OperationId,semio_framework_job::Generation){self.identity}
 fn admit_raw_failure(&mut self,cx:&mut StepContext<'_>)->Result<Option<OriginalTurnFailure>,OriginalTurnFailure>{if !self.raw_place.as_ref().is_some_and(|place|place.ready()){if self.raw_place.is_none(){*self.raw_place=Some(Default::default());}self.raw_place.as_mut().ok_or_else(||refusal("original command failure place"))?.prepare(cx)?;return Ok(None)}let place=self.raw_place.as_mut().ok_or_else(||refusal("original command failure place"))?;if !place.pending(){let original=&mut *self.raw_failure;place.with_body(cx,|_,slot|{*slot=original.take();Ok(())})?;}let admitted=semio_framework_job::admit_original_domain_failure(place,cx)?;if self.raw_place.as_ref().is_some_and(|place|place.terminal_is_empty()){*self.raw_place=None;}Ok(admitted)}
 pub fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.identity!=(cx.operation(),cx.generation())||self.parent!=cx.original_source_parent()?.source_identity()?||self.recipient!=cx.original_recipient_identity()||!std::ptr::fn_addr_eq(self.clock,cx.clock_source())||self.deadline!=cx.deadline_us(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original command receiving requires its exact immutable source and caller").into())}if let Some(bytes)=self.parser.as_ref().and_then(|parser|parser.input()){if self.source!=(bytes.as_ptr()as usize,bytes.len()){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original manifest immutable source identity changed").into())}}if !self.returning{if let Some(loan)=self.loan.as_ref(){loan.validate_context(cx)?}}Ok(())}
 pub fn advance_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let mut charged=self.charged;let result=cx.charge_decoder(&mut charged,|cx|self.advance_owned(cx));self.charged=charged;result
 }
 fn advance_owned(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;
if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"original command receiving was cancelled").into())}if self.loan.is_none(){if !cx.original_source_parent()?.admit_loan(&mut *self.loan,cx)?{return Ok(false)}}if cx.should_yield(){return Ok(false)}
  if self.raw_failure.is_some()||self.raw_place.is_some(){return match self.admit_raw_failure(cx)?{Some(failure)=>Err(failure),None=>Ok(false)}}
  if self.phase==0{
   let parser=self.parser.as_mut().unwrap();let d=match parser.original_step_demands(){Ok(d)=>d,Err(original)=>{*self.raw_failure=Some(OriginalCommandPackFailure{original});return Ok(false)}};let cancelled=cx.is_cancelled();let mut call=None;funded(cx,d,|effect|{let turn=parser.advance_original_step(effect,cancelled);let work=effect.performed_work();call=Some(turn.result);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(turn.progress)),work})})?;
   match call{Some(Err(original))=>*self.raw_failure=Some(OriginalCommandPackFailure{original}),Some(Ok(step))if step.complete=>{if !paid(cx,size_of::<DslValue>())?{return Ok(false)}*self.parsed=parser.take_output();self.kind=if self.kind==6{6}else if self.parsed.as_ref().and_then(|value|value.get("address")).and_then(|value|value.get("actionId")).is_some(){5}else{0};self.phase=1},_=>{}}return Ok(false)
  }
  if self.phase==1{
   if self.kind!=6{
    let invocation=self.parsed.as_ref().ok_or_else(||refusal("original invocation is absent"))?;
    verify_manifest_invocation_fields(invocation,self.is_action())?;
   }
   let name=if self.kind==6{"args"}else{"arguments"};let present=self.parsed.as_ref().and_then(|value|value.get(name)).is_some();if self.kind!=6&&!matches!(self.parsed.as_ref().and_then(|value|value.get(name)),Some(DslValue::Object(_))){return Err(refusal("original invocation arguments require a named object"))}if !present&&self.kind!=6{return Err(refusal("original command arguments are missing"))}if !paid(cx,size_of::<DslValue>())?{return Ok(false)}if present{let value=field_mut(self.parsed.as_mut().unwrap(),&[name])?;*self.args=Some(std::mem::replace(value,DslValue::Null));}self.phase=2;return Ok(false)
  }
  if self.kind==6{if self.phase==2{let value=field_mut(self.parsed.as_mut().unwrap(),&["action"])?;if !matches!(value,DslValue::String(_)){return Err(refusal("original artifact command action requires text"))}if !paid(cx,size_of::<String>())?{return Ok(false)}let DslValue::String(text)=std::mem::replace(value,DslValue::Null)else{unreachable!()};self.fields[0]=Some(text);self.phase=3;return Ok(false)}return Ok(true)}
  if self.kind==5{
   if self.phase<8{let index=usize::from(self.phase-2);let names=["pluginId","appId","modeId","windowKindId","windowInstanceId","actionId"];let value=field_mut(self.parsed.as_mut().unwrap(),&["address",names[index]])?;if !matches!(value,DslValue::String(_)){return Err(refusal("original action address requires text"))}if !paid(cx,size_of::<String>())?{return Ok(false)}let DslValue::String(text)=std::mem::replace(value,DslValue::Null)else{unreachable!()};self.fields[index]=Some(text);self.phase+=1;return Ok(false)}
   if self.action.is_none(){if !paid(cx,size_of::<semio_framework::manifest::ActionAddress>())?{return Ok(false)}*self.action=Some(semio_framework::manifest::ActionAddress{plugin_id:self.fields[0].take().unwrap(),app_id:self.fields[1].take().unwrap(),mode_id:self.fields[2].take().unwrap(),window_kind_id:self.fields[3].take().unwrap(),window_instance_id:self.fields[4].take().unwrap(),action_id:self.fields[5].take().unwrap()});return Ok(false)}
   if self.phase==8{let DslValue::Object(entries)=self.args.as_ref().unwrap()else{unreachable!()};let count=entries.len().checked_add(1).ok_or_else(||refusal("original action argument count overflow"))?;let bytes=count.checked_mul(size_of::<(String,DslValue)>()).ok_or_else(||refusal("original action argument capacity overflow"))?;let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_capacity_bytes<bytes||grant.maximum_depth==0{return Ok(false)}let mut output=Vec::new();let result=output.try_reserve_exact(count);let actual=output.capacity()*size_of::<(String,DslValue)>();*self.injection=Some(output);cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:actual,..Default::default()})?;cx.consume_fuel(1);result.map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original action argument allocation failed"))?;self.phase=9;return Ok(false)}
   if self.phase==9{let DslValue::Object(entries)=self.args.as_mut().unwrap()else{unreachable!()};if self.injection_cursor<entries.len(){let entry=&mut entries[self.injection_cursor];let skip=entry.0=="windowId";if !paid(cx,if skip{size_of::<usize>()}else{size_of::<(String,DslValue)>()})?{return Ok(false)}if !skip{self.injection.as_mut().unwrap().push(std::mem::replace(entry,(String::new(),DslValue::Null)))}self.injection_cursor+=1;return Ok(false)}self.phase=10;return Ok(false)}
   if self.phase==10||self.phase==11{
    let bytes=if self.phase==10{b"windowId".as_slice()}else{self.action.as_ref().unwrap().window_instance_id.as_bytes()};let grant=cx.retained_grant();
    if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
    if self.injection_text.is_none(){if grant.maximum_capacity_bytes<bytes.len(){return Ok(false)}let mut output=Vec::new();let result=output.try_reserve_exact(bytes.len());let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:output.capacity(),..Default::default()};*self.injection_text=Some(output);cx.consume_fuel(1);if result.is_err(){return Err(OriginalTurnFailure::debit_original(ValueError::literal(ValueRefusalKind::AllocationFailed,"original window argument byte allocation failed").with_retained_progress(progress),cx))}cx.consume_retained(progress)?;return Ok(false)}
    let output=self.injection_text.as_mut().unwrap();let start=output.len();if start<bytes.len(){let copied=(bytes.len()-start).min(grant.maximum_copy_bytes);if copied==0{return Ok(false)}output.extend_from_slice(&bytes[start..start+copied]);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
    if !paid(cx,0)?{return Ok(false)}let value=unsafe{String::from_utf8_unchecked(self.injection_text.take().unwrap())};if self.phase==10{self.injection_key=Some(value)}else{self.injection_value=Some(value)}self.phase+=1;return Ok(false)
   }
   if self.phase==12{if !paid(cx,size_of::<(String,DslValue)>())?{return Ok(false)}self.injection.as_mut().unwrap().push((self.injection_key.take().unwrap(),DslValue::String(self.injection_value.take().unwrap())));self.phase=13;return Ok(false)}
   if self.phase==13{if !paid(cx,size_of::<DslValue>()*2)?{return Ok(false)}*self.injection_source=self.args.take();*self.args=Some(DslValue::Object(self.injection.take().unwrap()));self.phase=14;return Ok(false)}return Ok(true)
  }
  if self.phase==3{let owner=field_mut(self.parsed.as_mut().unwrap(),&["address","owner"])?;let kind=match owner{DslValue::String(value)if value=="os"=>1,DslValue::Object(entries)if entries.len()==1=>match entries[0].0.as_str(){"plugin"=>2,"app"=>3,"mode"=>4,_=>return Err(refusal("original command owner tag is unknown"))},_=>return Err(refusal("original command owner shape is invalid"))};if !paid(cx,size_of::<u8>())?{return Ok(false)}self.kind=kind;self.phase=4;return Ok(false)}
  if self.phase<7{let index=match self.phase{2=>0,4=>1,5=>2,6=>3,_=>unreachable!()};if self.phase>=4&&(self.kind==1||self.phase==5&&self.kind==2||self.phase==6&&self.kind<4){if !paid(cx,size_of::<u8>())?{return Ok(false)}self.phase+=1;return Ok(false)}let tag=match self.kind{2=>"plugin",3=>"app",4=>"mode",_=>""};let names=["commandId","pluginId","appId","modeId"];let path=if index==0{["address",names[index],"",""]}else{["address","owner",tag,names[index]]};let value=field_mut(self.parsed.as_mut().unwrap(),if index==0{&path[..2]}else{&path})?;if !matches!(value,DslValue::String(_)){return Err(refusal("original command address requires text"))}if !paid(cx,size_of::<String>())?{return Ok(false)}let DslValue::String(text)=std::mem::replace(value,DslValue::Null)else{unreachable!()};self.fields[index]=Some(text);self.phase+=1;return Ok(false)}
  if self.address.is_none(){if !paid(cx,size_of::<ManifestCommandAddress>())?{return Ok(false)}let owner=match self.kind{1=>ManifestCommandOwnerAddress::Os,2=>ManifestCommandOwnerAddress::Plugin{plugin_id:self.fields[1].take().unwrap()},3=>ManifestCommandOwnerAddress::App{plugin_id:self.fields[1].take().unwrap(),app_id:self.fields[2].take().unwrap()},4=>ManifestCommandOwnerAddress::Mode{plugin_id:self.fields[1].take().unwrap(),app_id:self.fields[2].take().unwrap(),mode_id:self.fields[3].take().unwrap()},_=>unreachable!()};*self.address=Some(ManifestCommandAddress{owner,command_id:self.fields[0].take().unwrap()});return Ok(false)}Ok(true)
 }
 pub(crate) fn is_artifact(&self)->bool{self.kind==6}
 pub(crate) fn artifact_parts(&mut self)->(&str,&mut Option<DslValue>,&mut Option<ActionMeta>){(self.fields[0].as_deref().unwrap(),&mut self.args,&mut self.metadata.as_mut().unwrap().meta)}
 pub(crate) fn is_action(&self)->bool{self.kind==5}
 pub(crate) fn action_parts(&mut self)->(&semio_framework::manifest::ActionAddress,&mut Option<DslValue>,&mut Option<Fault>,&mut Option<ActionMeta>){(self.action.as_ref().unwrap(),&mut self.args,&mut self.fault,&mut self.metadata.as_mut().unwrap().meta)}
 pub(crate) fn dispatch_parts(&mut self)->(&ManifestCommandAddress,&mut Option<DslValue>,&mut Option<Fault>,&mut Option<ActionMeta>){(self.address.as_ref().unwrap(),&mut self.args,&mut self.fault,&mut self.metadata.as_mut().unwrap().meta)}
 pub(crate) fn finish_dispatch(&mut self,result:InvocationResult){*self.result=Some(result);self.finished=true}
 pub(crate) fn finish_refusal(&mut self,fault:Fault){*self.refusal=Some(fault);self.finished=true}
 /// 🚪️ Settles a dispatched verb's own refusal as this input's answer, so the caller hears it at once and the instance stays; a failure that also refused a receipt, context or work settlement stays the turn's failure and is handed back.
 pub fn settle_refused_dispatch(&mut self,failure:OriginalTurnFailure)->Option<OriginalTurnFailure>{
  if !self.begun||self.finished||failure.receipt_refusal.is_some()||failure.context_refusal.is_some()||failure.work_refusal().is_some(){return Some(failure)}
  let refused=failure.primary_fault().cloned().or_else(||failure.primary_value().filter(|error|error.kind==ValueRefusalKind::InvalidValue).map(|error|Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("command.refused"),error.message.to_string())));
  match refused{Some(fault)=>{self.finish_refusal(fault);None}None=>Some(failure)}
 }
 /// 🚪️ `true` exactly once per input: the first dispatch pass, the only one the input boundary may still refuse.
 pub(crate) fn begin_dispatch(&mut self)->bool{!std::mem::replace(&mut self.begun,true)}
 pub fn finished(&self)->bool{self.finished}
 pub fn take_result(&mut self,cx:&mut StepContext<'_>)->Result<Option<ManifestOutcome>,OriginalTurnFailure>{if !self.source_terminal()||!paid(cx,size_of::<ManifestOutcome>())?{return Ok(None)}Ok(self.refusal.take().map(Err).or_else(||self.result.take().map(Ok)))}
 /// ♻️ Closes the command and, once it is empty, credits its decoder admission back.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let mut charged=self.charged;let result=cx.charge_decoder(&mut charged,|cx|self.close_owned(cx));self.charged=charged;if result.is_ok()&&self.terminal_is_empty(){cx.release_decoder_ownership(std::mem::take(&mut self.charged))?;}result
 }
 fn close_owned(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;
  if !self.result_retirement.is_empty(){let body=cx.retained_grant().maximum_copy_bytes;let d=self.result_retirement.demands(body)?;retired_poll(cx,d,|effect|self.result_retirement.step_granted(body,effect))?;return Ok(false)}
  if cx.is_cancelled()&&self.result.is_some(){let d=self.result_retirement.next_owner_demands::<InvocationResult>(true,&None,cx.retained_grant().maximum_copy_bytes)?;begun(cx,d,|effect|self.result_retirement.begin_granted(&mut self.result,effect))?;return Ok(false)}
  if let Some(refresh)=self.refresh.as_mut(){if !refresh.close_step(cx)?{return Ok(false)}let d=OriginalSurfaceRefresh::release_demand();retired(cx,d,|_|{self.refresh.take();Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()}))})?;return Ok(false)}
  if let Some(projection)=self.projection.as_mut(){if !projection.close_step(cx)?{return Ok(false)}let d=OriginalWindowViewBinding::release_demand();retired(cx,d,|_|{self.projection.take();Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()}))})?;return Ok(false)}
  if let Some(metadata)=self.metadata.as_mut(){if !metadata.close_step(cx)?{return Ok(false)}let d=OriginalManifestMetadata::release_demand();retired(cx,d,|_|{self.metadata.take();Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()}))})?;return Ok(false)}
  if self.raw_failure.is_some()||self.raw_place.is_some(){return match self.admit_raw_failure(cx)?{Some(failure)=>Err(failure),None=>Ok(false)}}
  if let Some(owner)=self.injection_text_close.as_mut(){if !owner.terminal_is_empty(){{let body=cx.retained_grant().maximum_copy_bytes;retired_poll(cx,owner.selected_demand(body)?,|effect|owner.step(body,effect))?;}return Ok(false)}if !paid(cx,0)?{return Ok(false)}self.injection_text_close.take();return Ok(false)}
  if self.injection_text.is_some(){if !paid(cx,size_of::<Vec<u8>>())?{return Ok(false)}let original=self.injection_text.take().unwrap();match ControlledRetirement::new(original){Ok(owner)=>*self.injection_text_close=Some(owner),Err((cause,original))=>{*self.injection_text=Some(original);return Err(cause.into())}}return Ok(false)}
  if let Some(owner)=self.closing.as_mut(){if !owner.terminal_is_empty(){{let body=cx.retained_grant().maximum_copy_bytes;retired_poll(cx,owner.selected_demand(body)?,|effect|owner.step(body,effect))?;}return Ok(false)}if !paid(cx,size_of::<usize>())?{return Ok(false)}self.closing.take();return Ok(false)}
  let value=if self.args.is_some(){&mut self.args}else if self.injection_source.is_some(){&mut self.injection_source}else{&mut self.parsed};if value.is_some(){if !paid(cx,size_of::<DslValue>())?{return Ok(false)}let original=value.take().unwrap();match ControlledRetirement::new(original){Ok(owner)=>*self.closing=Some(owner),Err((failure,original))=>{**value=Some(original);return Err(failure.into())}}return Ok(false)}
  if self.bytes.is_some(){let release_bytes=self.bytes.as_ref().unwrap().capacity();let d=RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>(),release_bytes,depth:1,..Default::default()};retired(cx,d,|_|{*self.bytes=None;Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:release_bytes,..Default::default()}))})?;return Ok(false)}
  if let Some(parser)=self.parser.as_mut(){
   if !parser.terminal_is_empty(){if cx.should_yield(){return Ok(false)}let d=match parser.original_close_demands(cx.retained_grant().maximum_copy_bytes){Ok(d)=>d,Err(original)=>{*self.raw_failure=Some(OriginalCommandPackFailure{original});return Ok(false)}};let mut call=None;retired_poll(cx,d,|effect|{let turn=parser.close_original_step(effect);let work=effect.performed_work();call=Some(turn.result);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(turn.progress)),work})})?;if let Some(Err(original))=call{*self.raw_failure=Some(OriginalCommandPackFailure{original})}return Ok(false)}if !paid(cx,0)?{return Ok(false)}self.parser.take();return Ok(false)
  }
  if let Some(owner)=self.action_close.as_mut(){if !owner.terminal_is_empty(){{let body=cx.retained_grant().maximum_copy_bytes;retired_poll(cx,owner.selected_demand(body)?,|effect|owner.step(body,effect))?;}return Ok(false)}if !paid(cx,size_of::<usize>())?{return Ok(false)}self.action_close.take();return Ok(false)}
  if self.action.is_some(){if !paid(cx,size_of::<semio_framework::manifest::ActionAddress>())?{return Ok(false)}let original=self.action.take().unwrap();match ControlledRetirement::new(original){Ok(owner)=>*self.action_close=Some(owner),Err((failure,original))=>{*self.action=Some(original);return Err(failure.into())}}return Ok(false)}
  if self.injection_key.is_some()||self.injection_value.is_some(){if !paid(cx,size_of::<DslValue>())?{return Ok(false)}let text=self.injection_key.take().or_else(||self.injection_value.take()).unwrap();let original=DslValue::String(text);match ControlledRetirement::new(original){Ok(owner)=>*self.closing=Some(owner),Err((failure,DslValue::String(original)))=>{self.injection_value=Some(original);return Err(failure.into())},Err(_)=>unreachable!()}return Ok(false)}
  if self.injection.is_some(){if !paid(cx,size_of::<DslValue>())?{return Ok(false)}*self.injection_source=Some(DslValue::Object(self.injection.take().unwrap()));return Ok(false)}
  if let Some(owner)=self.address_close.as_mut(){if !owner.terminal_is_empty(){{let body=cx.retained_grant().maximum_copy_bytes;retired_poll(cx,owner.selected_demand(body)?,|effect|owner.step(body,effect))?;}return Ok(false)}if !paid(cx,size_of::<usize>())?{return Ok(false)}self.address_close.take();return Ok(false)}
  if self.address.is_some(){if !paid(cx,size_of::<ManifestCommandAddress>())?{return Ok(false)}let original=self.address.take().unwrap();match ControlledRetirement::new(original){Ok(owner)=>*self.address_close=Some(owner),Err((failure,original))=>{*self.address=Some(original);return Err(failure.into())}}return Ok(false)}
  if let Some(index)=self.fields.iter().position(Option::is_some){if !paid(cx,size_of::<DslValue>())?{return Ok(false)}let original=DslValue::String(self.fields[index].take().unwrap());match ControlledRetirement::new(original){Ok(owner)=>*self.closing=Some(owner),Err((failure,DslValue::String(original)))=>{self.fields[index]=Some(original);return Err(failure.into())},Err(_)=>unreachable!()}return Ok(false)}
  if cx.is_cancelled()&&self.refusal.is_some()&&self.fault.is_none()&&self.fault_close.is_none(){if !paid(cx,size_of::<Fault>())?{return Ok(false)}*self.fault=self.refusal.take();return Ok(false)}
  if let Some(owner)=self.fault_close.as_mut(){if !owner.terminal_is_empty(){{let body=cx.retained_grant().maximum_copy_bytes;retired_poll(cx,owner.selected_demand(body)?,|effect|owner.step(body,effect))?;}return Ok(false)}if !paid(cx,size_of::<usize>())?{return Ok(false)}self.fault_close.take();return Ok(false)}
  if self.fault.is_some(){if !paid(cx,size_of::<Fault>())?{return Ok(false)}let original=self.fault.take().unwrap();match ControlledRetirement::new(original){Ok(owner)=>*self.fault_close=Some(owner),Err((failure,original))=>{*self.fault=Some(original);return Err(failure.into())}}return Ok(false)}
  if let Some(loan)=self.loan.as_mut(){self.returning=true;loan.close_step(cx.original_source_parent()?,cx)?;if loan.terminal_is_empty(){self.loan.take();}return Ok(false)}semio_plugin_job_receiving::original_steps::unbuilt(cx,&mut self.construction)
 }
 fn source_terminal(&self)->bool{let _policy=(self.limits.max_total_alloc,self.maximum);self.bytes.is_none()&&self.construction.terminal_is_empty()&&self.metadata.is_none()&&self.projection.is_none()&&self.refresh.is_none()&&self.loan.is_none()&&self.parser.is_none()&&self.raw_failure.is_none()&&self.raw_place.is_none()&&self.parsed.is_none()&&self.args.is_none()&&self.fields.iter().all(Option::is_none)&&self.address.is_none()&&self.action.is_none()&&self.action_close.is_none()&&self.injection.is_none()&&self.injection_source.is_none()&&self.injection_key.is_none()&&self.injection_value.is_none()&&self.injection_text.is_none()&&self.injection_text_close.is_none()&&self.closing.is_none()&&self.address_close.is_none()&&self.fault.is_none()&&self.fault_close.is_none()}
 pub fn terminal_is_empty(&self)->bool{self.source_terminal()&&self.result.is_none()&&self.refusal.is_none()&&self.result_retirement.is_empty()}
}
impl Drop for OriginalManifestCommandReceiving{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original manifest command requires paid source return before drop")}}

/// 📦️ Decoded wire and its manifest receiving continuation share one persistent source owner.
pub struct OriginalDecodedPluginCommand{construction:semio_framework_job::OriginalConstructionAdmission,media_utf8:semio_framework_value::RetainedUtf8BytesCursor,media_value_receiver:ManuallyDrop<Option<Box<semio_plugin_job_receiving::original_pack_receiving::OriginalIntrinsicReceiving>>>,media_value:ManuallyDrop<Option<DslValue>>,media_value_close:ManuallyDrop<Option<ControlledRetirement<DslValue>>>,media_source:ManuallyDrop<Option<semio_framework::Media>>,media_source_close:ManuallyDrop<Option<ControlledRetirement<semio_framework::Media>>>,media_meta:ManuallyDrop<Option<Box<OriginalManifestMetadata>>>,media_donated:bool,media_import:OriginalMediaImport,media_descriptor:ManuallyDrop<Option<semio_plugin_decl_app::MediaArtifactDescriptor>>,media_descriptor_close:ManuallyDrop<Option<ControlledRetirement<semio_plugin_decl_app::MediaArtifactDescriptor>>>,media_descriptor_receiver:ManuallyDrop<Option<Box<semio_plugin_job_receiving::original_pack_receiving::OriginalPackReceiving<semio_plugin_decl_app::MediaArtifactDescriptor>>>>,pub wire:protocol::DecodedAppCommandOwner,pub command_seq:Option<u64>,pub artifact:bool,pub receiving:ManuallyDrop<Option<OriginalManifestCommandReceiving>>,media_submission:ManuallyDrop<Option<ArtifactMediaExportHandle>>,media_submission_close:ManuallyDrop<Option<ControlledRetirement<ArtifactMediaExportHandle>>>,media_poll:ManuallyDrop<Option<ArtifactMediaExportPoll>>,media_poll_close:ManuallyDrop<Option<ControlledRetirement<ArtifactMediaExportPoll>>>,media_status:ManuallyDrop<Option<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>>,media_status_close:ManuallyDrop<Option<ControlledRetirement<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>>>,media_chunk:ManuallyDrop<Option<Vec<u8>>>,media_chunk_close:ManuallyDrop<Option<ControlledRetirement<Vec<u8>>>>,media_chunk_terminal:bool,window_load:ManuallyDrop<semio_plugin_window_config::WindowConfigCommandLoad>,pub media_place:semio_framework_job::OriginalDomainReservation<semio_plugin_decl_app::MediaArtifactError>,pub compound_place:semio_framework_job::OriginalDomainReservation<semio_framework_job::OriginalClosureFailure>}
impl OriginalDecodedPluginCommand{
 pub fn new(command:protocol::AppCommand)->Self{Self::from_wire(protocol::DecodedAppCommandOwner::new(command))}
 pub fn from_wire(wire:protocol::DecodedAppCommandOwner)->Self{let command_seq=match wire.original_command(){Some(protocol::AppCommand::Command{seq,..}|protocol::AppCommand::ArtifactCommand{seq,..})=>Some(*seq),_=>None};let artifact=matches!(wire.original_command(),Some(protocol::AppCommand::ArtifactCommand{..}));Self{construction:Default::default(),media_utf8:semio_framework_value::RetainedUtf8BytesCursor::new(),media_value_receiver:ManuallyDrop::new(None),media_value:ManuallyDrop::new(None),media_value_close:ManuallyDrop::new(None),media_source:ManuallyDrop::new(None),media_source_close:ManuallyDrop::new(None),media_meta:ManuallyDrop::new(None),media_donated:false,media_import:OriginalMediaImport::default(),media_descriptor:ManuallyDrop::new(None),media_descriptor_close:ManuallyDrop::new(None),media_descriptor_receiver:ManuallyDrop::new(None),wire,command_seq,artifact,receiving:ManuallyDrop::new(None),media_submission:ManuallyDrop::new(None),media_submission_close:ManuallyDrop::new(None),media_poll:ManuallyDrop::new(None),media_poll_close:ManuallyDrop::new(None),media_status:ManuallyDrop::new(None),media_status_close:ManuallyDrop::new(None),media_chunk:ManuallyDrop::new(None),media_chunk_close:ManuallyDrop::new(None),media_chunk_terminal:false,window_load:ManuallyDrop::new(Default::default()),media_place:Default::default(),compound_place:Default::default()}}
 pub fn original_command(&self)->Option<&protocol::AppCommand>{self.wire.original_command()}

 /// 📄️ Lends the parent allocation separately from the captured command until archive admission takes it.
 pub fn archive_parent_pages_mut(&mut self) -> Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages> {
    self.wire.archive_parent_pages_mut()
 }

 /// 🎞️ Receives the actual descriptor Pack before the media command can leave its original owner.
 pub fn prepare_media_descriptor(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.media_descriptor.is_some(){if self.media_descriptor_receiver.is_none(){return Ok(true)}self.close_media_descriptor_receiver(cx)?;return Ok(false)}
  if self.media_descriptor_receiver.is_none(){let source=match self.wire.original_command_mut(){Some(protocol::AppCommand::MediaIn{descriptor,..})=>descriptor,_=>return Err(refusal("original media descriptor requires its retained MediaIn source"))};semio_plugin_job_receiving::original_pack_receiving::OriginalPackReceiving::<semio_plugin_decl_app::MediaArtifactDescriptor>::admit(source,Default::default(),cx,&mut self.construction,&mut self.media_descriptor_receiver)?;return Ok(false)}
  let receiver=self.media_descriptor_receiver.as_mut().unwrap();if !receiver.advance(cx)?{return Ok(false)}receiver.take(cx,&mut self.media_descriptor)?;Ok(false)
 }
 /// 🖼️ Receives the original intrinsic payload and donates its actual tree into one retained media owner.
 pub fn prepare_media_payload(&mut self,structured_accepted:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.media_donated{return Ok(true)}let descriptor=self.media_descriptor.as_ref().ok_or_else(||refusal("original media payload requires its received descriptor"))?;
  if matches!(&descriptor.wire,semio_framework::MediaWireFormat::Document{..}){if !structured_accepted{return Err(refusal("original structured media lacks its declared source binding"))}return self.prepare_structured_media_payload(cx)}
  if matches!(&descriptor.wire,semio_framework::MediaWireFormat::Binary{..})&&structured_accepted{return self.prepare_natural_file_payload(cx)}
  if !matches!(&descriptor.wire,semio_framework::MediaWireFormat::Intrinsic{..}){return Ok(true)}if descriptor.blob_hash.is_some()||descriptor.media_type.is_none(){return Err(refusal("original intrinsic media requires inline bytes and a declared media type"))}
  if self.media_value.is_none(){if self.media_value_receiver.is_none(){let data=match self.wire.original_command_mut(){Some(protocol::AppCommand::MediaIn{data,..})=>data,_=>return Err(refusal("original media payload requires its retained MediaIn source"))};semio_plugin_job_receiving::original_pack_receiving::OriginalIntrinsicReceiving::admit(data,Default::default(),cx,&mut self.construction,&mut self.media_value_receiver)?;return Ok(false)}let receiver=self.media_value_receiver.as_mut().unwrap();if !receiver.advance(cx)?{return Ok(false)}receiver.take(cx,&mut self.media_value)?;return Ok(false)}
  if self.media_value_receiver.is_some(){self.close_media_value_receiver(cx)?;return Ok(false)}
  let bytes=size_of::<semio_framework::Media>()+size_of::<DslValue>()+size_of::<String>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  let descriptor=self.media_descriptor.as_mut().unwrap();let media_type=descriptor.media_type.unwrap();let semio_framework::MediaWireFormat::Intrinsic{schema}=&mut descriptor.wire else{return Err(refusal("original media wire changed before payload donation"))};*self.media_source=Some(semio_framework::Media{media_type,payload:semio_framework::MediaPayload::Intrinsic{schema:std::mem::take(schema),value:self.media_value.take().unwrap()}});self.media_donated=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
 fn prepare_natural_file_payload(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let descriptor=self.media_descriptor.as_ref().ok_or_else(||refusal("original natural-file descriptor is absent"))?;if descriptor.blob_hash.is_some()||descriptor.media_type.is_none(){return Err(refusal("original natural-file media requires inline bytes and a declared media type"))}
  let bytes=size_of::<semio_framework::Media>()+size_of::<DslValue>()+size_of::<String>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  let descriptor=self.media_descriptor.as_mut().unwrap();let media_type=descriptor.media_type.unwrap();let semio_framework::MediaWireFormat::Binary{format_kind}=&mut descriptor.wire else{return Err(refusal("original natural-file wire changed before donation"))};let schema=std::mem::take(format_kind);
  let data=match self.wire.original_command_mut(){Some(protocol::AppCommand::MediaIn{data,..})=>std::mem::take(data),_=>return Err(refusal("original natural-file source disappeared"))};
  *self.media_source=Some(semio_framework::Media{media_type,payload:semio_framework::MediaPayload::Intrinsic{schema,value:DslValue::Bytes(data)}});self.media_donated=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
 /// 📄️ Declares the app's natural-file media type on a binary descriptor that carries none.
 pub fn bind_natural_file_media_type(&mut self,media_type:semio_framework::MediaType){if let Some(descriptor)=self.media_descriptor.as_mut(){descriptor.media_type.get_or_insert(media_type);}}
 pub fn natural_file_binding(&self)->Option<(&str,&str)>{let descriptor=self.media_descriptor.as_ref()?;if descriptor.blob_hash.is_some(){return None}let semio_framework::MediaWireFormat::Binary{format_kind}=&descriptor.wire else{return None};let port=match self.wire.original_command()?{protocol::AppCommand::MediaIn{port,..}=>port.as_str(),_=>return None};Some((port,format_kind.as_str()))}
 fn prepare_structured_media_payload(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let descriptor=self.media_descriptor.as_ref().ok_or_else(||refusal("original structured media descriptor is absent"))?;if descriptor.blob_hash.is_some()||descriptor.media_type.is_none(){return Err(refusal("original structured media requires inline bytes and a declared media type"))}
  let data=match self.wire.original_command(){Some(protocol::AppCommand::MediaIn{data,..})=>data.as_slice(),_=>return Err(refusal("original structured media requires its retained command"))};
   if !self.media_utf8.complete(){if cx.should_yield()||cx.is_cancelled(){return Ok(false)}let turn=self.media_utf8.advance(data,cx.retained_grant(),cx.fuel_remaining());let result=turn.result.map(|step|semio_framework_value::RetainedCloneStep::Progress(step.progress));semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result,work:turn.work})?;return Ok(false)}
  if !self.media_utf8.matches_source(data){return Err(refusal("original structured media bytes changed after UTF8 validation"))}let bytes=size_of::<semio_framework::Media>()+size_of::<String>()+size_of::<Vec<u8>>()+size_of::<bool>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  let descriptor=self.media_descriptor.as_mut().unwrap();let media_type=descriptor.media_type.unwrap();let semio_framework::MediaWireFormat::Document{schema}=&mut descriptor.wire else{return Err(refusal("original structured media wire changed before donation"))};let data=match self.wire.original_command_mut(){Some(protocol::AppCommand::MediaIn{data,..})=>data,_=>return Err(refusal("original structured media source disappeared"))};let text=unsafe{String::from_utf8_unchecked(std::mem::take(data))};*self.media_source=Some(semio_framework::Media{media_type,payload:semio_framework::MediaPayload::Structured{schema:std::mem::take(schema),json:text}});self.media_donated=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
 fn close_media_value_receiver(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(receiver)=self.media_value_receiver.as_mut()else{return Ok(true)};if !receiver.terminal_is_empty(){cx.with_original_retirement(|cx|receiver.close_step(cx))?;return Ok(false)}let demand=semio_plugin_job_receiving::original_pack_receiving::OriginalIntrinsicReceiving::release_demands();cx.with_original_retirement(|cx|semio_framework_job::close_original_retained_step(cx,demand,|_|{self.media_value_receiver.take();semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()})),work:1}}))?;Ok(false)}
 /// 🪪️ Captures the actual instance actor into stable original metadata for all import turns.
 pub fn prepare_media_metadata<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,instance_id:u32,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.media_meta.is_none(){let limits=ingress_pack_limits(runtime.mounted_policy.preparation,runtime.mounted_policy.turn_release_share(),None)?;OriginalManifestMetadata::admit(None,limits,cx,&mut self.construction,&mut self.media_meta)?;return Ok(false)}
  let actors=runtime.instance_actors.try_borrow().map_err(|_|refusal("original actor registry is busy"))?;let actor=actors.get(instance_id).ok_or_else(||refusal("original actor authority is absent"))?;let actor=std::str::from_utf8(&actor.bytes[..usize::from(actor.len)]).map_err(|_|refusal("original actor authority is malformed"))?;self.media_meta.as_mut().unwrap().advance(actor,instance_id,cx)
 }
 fn close_media_meta(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(owner)=self.media_meta.as_mut()else{return Ok(true)};if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}let demand=OriginalManifestMetadata::release_demand();semio_plugin_job_receiving::original_steps::forgotten(cx,demand,||{self.media_meta.take();})?;Ok(false)}
 pub fn media_is_intrinsic(&self)->bool{self.media_descriptor.as_ref().is_some_and(|descriptor|matches!(&descriptor.wire,semio_framework::MediaWireFormat::Intrinsic{..}))}
 pub fn media_original_started(&self)->bool{self.media_donated}
 pub fn structured_media_binding(&self)->Option<(&str,&str,&semio_framework::MediaType)>{let descriptor=self.media_descriptor.as_ref()?;if descriptor.blob_hash.is_some(){return None}let semio_framework::MediaWireFormat::Document{schema}=&descriptor.wire else{return None};let port=match self.wire.original_command()?{protocol::AppCommand::MediaIn{port,..}=>port.as_str(),_=>return None};Some((port,schema.as_str(),descriptor.media_type.as_ref()?))}
 pub fn media_import_parts(&mut self)->Result<(&str,&mut Option<semio_framework::Media>,&ActionMeta,&mut OriginalMediaImport),OriginalTurnFailure>{let port=match self.wire.original_command(){Some(protocol::AppCommand::MediaIn{port,..})=>port.as_str(),_=>return Err(refusal("original media import requires its retained command"))};let meta=self.media_meta.as_ref().and_then(|owner|owner.meta.as_ref()).ok_or_else(||refusal("original media metadata is not ready"))?;Ok((port,&mut self.media_source,meta,&mut self.media_import))}
 /// 🧷️ Admits the exact app/operation recovery lease under the original source.
 pub fn admit_archive_abandon<F,G>(&mut self,capacity:usize,prepare:F,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> where F:FnOnce()->Result<G,OriginalTurnFailure>,G:FnOnce()->Box<dyn semio_plugin_reactor_app::OriginalArchiveAbandon>{if self.media_import.archive_abandon.is_some(){return Ok(true)}let bytes=size_of::<Option<Box<dyn semio_plugin_reactor_app::OriginalArchiveAbandon>>>()+capacity;let mut failure=None;let admitted=crate::built(cx,&mut self.construction,&mut self.media_import.archive_abandon,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:bytes,capacity_bytes:capacity,release_bytes:0,depth:1},||match prepare(){Ok(make)=>Ok((make(),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()})),Err(error)=>{failure=Some(error);Err(semio_framework_value::ValueError::invariant("archive recovery preparation refused"))}});match failure{Some(error)=>Err(error),None=>admitted}}
 /// 🔒️ Arms the exact recovery lease before calling the loader.
 pub fn arm_archive_abandon(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{let lease=self.media_import.archive_abandon.as_mut().ok_or_else(||refusal("archive admission requires its recovery lease"))?;if lease.is_admitted(){return Err(refusal("archive admission already owns a recovery lease"))}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()};cx.retained_progress().checked_add(progress)?;lease.set_admitted(true);cx.consume_retained(progress)?;Ok(())}
 /// 🧹️ Settles an abandoned archive operation before releasing its exact app lease.
 pub fn close_archive_abandon(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(lease)=self.media_import.archive_abandon.as_mut()else{return Ok(true)};if !lease.close_step(cx)?{return Ok(false)}let demand=lease.release_demand();semio_plugin_job_receiving::original_steps::forgotten(cx,demand,||{self.media_import.archive_abandon.take();})}
 /// 📏️ Quotes the final response handoff and recovery lease release.
 pub fn archive_handoff_demand(&self)->Option<semio_framework_value::RetirementDemand>{self.media_import.archive_abandon.as_ref().map(|lease|{let mut demand=lease.release_demand();demand.copy_bytes=demand.copy_bytes.saturating_add(size_of::<bool>());demand})}
 /// 📬️ Pays for the response handoff and releases its recovery lease atomically.
 pub fn publish_archive_abandon(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(demand)=self.archive_handoff_demand()else{return Ok(true)};semio_plugin_job_receiving::original_steps::forgotten(cx,demand,||{if let Some(mut lease)=self.media_import.archive_abandon.take(){lease.set_admitted(false)}})}
 /// 🧹️ Closes the command-owned producer before releasing its source.
 pub fn close_original_media_archive_producer(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(producer)=self.media_import.archive_producer.as_mut()else{return Ok(true)};if !producer.close_step(cx)?{return Ok(false)}let demand=producer.release_demand();semio_plugin_job_receiving::original_steps::forgotten(cx,demand,||{self.media_import.archive_producer.take();})}
 /// ♻️ Returns the original media allocation incrementally after its producer has closed.
 pub fn close_original_media_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.media_import.archive_producer.is_some(){return Err(refusal("original media producer must close before its source"))}if self.media_source.is_none()&&self.media_source_close.is_none(){return Ok(true)}let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_source,&self.media_source_close,cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_source,&mut self.media_source_close,effect)))?;Ok(false)}
 /// 🪪️ Returns the generation captured when the archive producer completed.
 pub fn original_archive_witness(&self)->Option<(u64,u64)>{self.media_import.archive_witness}
 pub fn original_media_finished(&self)->bool{self.media_import.complete}
 pub fn original_media_fault(&self)->Option<semio_plugin_decl_app::tool_contract::ArtifactBoundedToolFault>{self.media_import.terminal.and_then(Result::err)}
 pub fn original_media_mounted(&self)->bool{self.media_import.operation.is_some()}
 /// ♻️ The actual payload and metadata return before the command's final response.
 pub fn settle_original_media_import(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.media_import.complete||self.media_source.is_some(){return Err(refusal("original media import is not fully donated"))}if self.media_meta.is_some(){cx.with_original_retirement(|cx|self.close_media_meta(cx))?;return Ok(false)}if self.media_descriptor.is_some()||self.media_descriptor_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_descriptor,&self.media_descriptor_close,cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_descriptor,&mut self.media_descriptor_close,effect)))?;return Ok(false)}Ok(true)}
 fn close_media_descriptor_receiver(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some(receiver)=self.media_descriptor_receiver.as_mut()else{return Ok(true)};if !receiver.terminal_is_empty(){cx.with_original_retirement(|cx|receiver.close_step(cx))?;return Ok(false)}
  let demand=semio_plugin_job_receiving::original_pack_receiving::OriginalPackReceiving::<semio_plugin_decl_app::MediaArtifactDescriptor>::release_demands();cx.with_original_retirement(|cx|semio_framework_job::close_original_retained_step(cx,demand,|_|{self.media_descriptor_receiver.take();semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()})),work:1}}))?;Ok(false)
 }
 /// 🫴️ Donates the exact command and received descriptor together in one original turn.
 pub fn take_media_in(&mut self,cx:&mut StepContext<'_>,output:&mut Option<(protocol::AppCommand,semio_plugin_decl_app::MediaArtifactDescriptor)>)->Result<bool,OriginalTurnFailure>{
  if self.media_descriptor_receiver.is_some()||self.media_descriptor.is_none()||self.receiving.is_some()||!self.window_load.terminal_is_empty(){return Ok(false)}if !matches!(self.wire.original_command(),Some(protocol::AppCommand::MediaIn{..})){return Err(refusal("original media handoff requires its retained MediaIn command"))}
  let bytes=size_of::<(protocol::AppCommand,semio_plugin_decl_app::MediaArtifactDescriptor)>();crate::built(cx,&mut self.construction,output,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:bytes,capacity_bytes:0,release_bytes:0,depth:1},||{let result=self.wire.take_for_dispatch().ok_or_else(||ValueError::invariant("original media command is not ready for donation")).map(|command|((command,self.media_descriptor.take().unwrap()),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));result})
 }
 pub fn media_submission_parts(&mut self)->Result<(&str,&str,u64,Option<&str>,u32,Option<&str>,Option<u64>,&mut Option<ArtifactMediaExportHandle>),OriginalTurnFailure>{match self.wire.original_command(){Some(protocol::AppCommand::SubmitMediaExport{port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,..})=>{let (port,scope)=protocol::parse_media_export_port(port).map_err(refusal)?;let (window,generation)=scope.map_or((None,None),|(id,generation)|(Some(id),Some(generation)));Ok((port,expected_parent_document_id,*expected_base_revision,checkpoint_id.as_deref(),*variant,window,generation,&mut self.media_submission))},_=>Err(refusal("media submission requires its retained decoded command"))}}
 pub fn take_media_submission(&mut self)->Option<ArtifactMediaExportHandle>{self.media_submission.take()}
 pub fn media_poll_parts(&mut self)->Result<(semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,&mut Option<ArtifactMediaExportPoll>,&mut Option<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>),OriginalTurnFailure>{match self.wire.original_command(){Some(protocol::AppCommand::PollMediaExport{handle,..})=>Ok((semio_plugin_decl_media::ArtifactMediaExportHandleLoan{app_instance_id:handle.app_instance_id,parent_document_id:&handle.parent_document_id,operation_id:semio_framework_job::OperationId(handle.operation_id),base_revision:semio_framework_job::RevisionId(handle.base_revision),generation:semio_framework_job::Generation(handle.generation)},&mut self.media_poll,&mut self.media_status)),_=>Err(refusal("media polling requires its retained decoded wire source"))}}
 pub fn take_media_poll(&mut self)->Option<ArtifactMediaExportPoll>{self.media_poll.take()}
 pub fn take_media_status(&mut self)->Option<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>{self.media_status.take()}
 pub fn media_chunk_parts(&mut self)->Result<(semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,&mut Option<Vec<u8>>,&mut bool),OriginalTurnFailure>{match self.wire.original_command(){Some(protocol::AppCommand::TakeMediaExportChunk{handle,..})=>Ok((semio_plugin_decl_media::ArtifactMediaExportHandleLoan{app_instance_id:handle.app_instance_id,parent_document_id:&handle.parent_document_id,operation_id:semio_framework_job::OperationId(handle.operation_id),base_revision:semio_framework_job::RevisionId(handle.base_revision),generation:semio_framework_job::Generation(handle.generation)},&mut self.media_chunk,&mut self.media_chunk_terminal)),_=>Err(refusal("media chunk requires its retained decoded wire source"))}}
 pub fn take_media_chunk(&mut self)->(Option<Vec<u8>>,bool){(self.media_chunk.take(),self.media_chunk_terminal)}



 pub fn window_load_parts(&mut self)->Result<(&mut protocol::WindowConfigPackEntry,&mut semio_plugin_window_config::WindowConfigCommandLoad),OriginalTurnFailure>{match self.wire.original_command_mut(){Some(protocol::AppCommand::LoadWindowConfig{entry,..})=>Ok((entry,&mut self.window_load)),_=>Err(refusal("original Window receiving requires its retained decoded wire owner"))}}
 pub fn configuration_bytes_mut(&mut self)->Result<&mut Vec<u8>,OriginalTurnFailure>{match self.wire.original_command_mut(){Some(protocol::AppCommand::ConfigCommand{command,..})=>Ok(command),_=>Err(refusal("original configuration receiving requires its retained decoded wire owner"))}}
 pub(crate) fn command_parts(&mut self)->Result<(&mut Vec<u8>,Option<&mut Vec<u8>>,&mut Option<OriginalManifestCommandReceiving>),OriginalTurnFailure>{match self.wire.original_command_mut(){Some(protocol::AppCommand::Command{command,view_state,..})=>Ok((command,Some(view_state),&mut self.receiving)),Some(protocol::AppCommand::ArtifactCommand{command,..})=>Ok((command,None,&mut self.receiving)),_=>Err(refusal("original manifest receiving requires its retained command frame"))}}
 /// 📥️ The actual same-Source child receiver owns the command before any transfer receipt can refuse.
 pub fn capture_dispatch_step(&mut self,output:&mut Option<protocol::AppCommand>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if output.is_some(){return Ok(true)}if self.receiving.is_some()||!self.window_load.terminal_is_empty(){cx.note_silent_gate("manifest#dispatch-capture-receiving-open",None);return Ok(false)}let bytes=2*size_of::<Option<protocol::AppCommand>>();crate::built(cx,&mut self.construction,output,semio_framework_job::OriginalConstructionDemand{items:2,copy_bytes:bytes,capacity_bytes:0,release_bytes:0,depth:1},||{let result=self.wire.take_for_dispatch().ok_or_else(||ValueError::invariant("original command dispatch retains its actual wire source")).map(|command|(command,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}));result})}
 pub fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_original_step_preserving_archive(cx,false)}
 /// 📬️ Closes the successful source while retaining its response recovery lease.
 pub fn close_original_success_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_original_step_preserving_archive(cx,true)}
 fn close_original_step_preserving_archive(&mut self,cx:&mut StepContext<'_>,preserve:bool)->Result<bool,OriginalTurnFailure>{if !preserve&&self.media_import.archive_abandon.is_some(){self.close_archive_abandon(cx)?;return Ok(false)}if self.media_import.archive_producer.is_some(){self.close_original_media_archive_producer(cx)?;return Ok(false)}if self.media_value_receiver.is_some(){return self.close_media_value_receiver(cx)}if self.media_value.is_some()||self.media_value_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_value,&self.media_value_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_value,&mut self.media_value_close,effect))?;return Ok(false)}if self.media_source.is_some()||self.media_source_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_source,&self.media_source_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_source,&mut self.media_source_close,effect))?;return Ok(false)}if self.media_meta.is_some(){return self.close_media_meta(cx)}if self.media_descriptor_receiver.is_some(){return self.close_media_descriptor_receiver(cx)}if self.media_descriptor.is_some()||self.media_descriptor_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_descriptor,&self.media_descriptor_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_descriptor,&mut self.media_descriptor_close,effect))?;return Ok(false)}if !self.window_load.terminal_is_empty(){return Err(refusal("original Window load must close through its registered owner before command retirement"))}
  if self.media_chunk.is_some()||self.media_chunk_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_chunk,&self.media_chunk_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_chunk,&mut self.media_chunk_close,effect))?;return Ok(false)}
  if self.media_poll.is_some()||self.media_poll_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_poll,&self.media_poll_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_poll,&mut self.media_poll_close,effect))?;return Ok(false)}
  if self.media_status.is_some()||self.media_status_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_status,&self.media_status_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_status,&mut self.media_status_close,effect))?;return Ok(false)}
  if self.media_submission.is_some()||self.media_submission_close.is_some(){let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.media_submission,&self.media_submission_close,cx.retained_grant().maximum_copy_bytes)?;retired_poll(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.media_submission,&mut self.media_submission_close,effect))?;return Ok(false)}
  if self.receiving.is_some(){let owner=self.receiving.as_mut().unwrap();if !owner.close_step(cx)?{return Ok(false)}if !owner.terminal_is_empty(){return Ok(false)}if !paid(cx,0)?{return Ok(false)}self.receiving.take();return Ok(false)}if !self.construction.terminal_is_empty(){return semio_plugin_job_receiving::original_steps::unbuilt(cx,&mut self.construction)}self.wire.close_original_step(cx)}
 pub fn close_step(&mut self,bytes:usize)->(bool,usize,usize){if self.media_import.archive_abandon.is_some()||self.media_import.archive_producer.is_some()||self.media_value_receiver.is_some()||self.media_value.is_some()||self.media_value_close.is_some()||self.media_source.is_some()||self.media_source_close.is_some()||self.media_meta.is_some()||self.media_descriptor_receiver.is_some()||self.media_descriptor.is_some()||self.media_descriptor_close.is_some()||!self.window_load.terminal_is_empty()||self.receiving.is_some()||self.media_submission.is_some()||self.media_submission_close.is_some()||self.media_poll.is_some()||self.media_poll_close.is_some()||self.media_status.is_some()||self.media_status_close.is_some()||self.media_chunk.is_some()||self.media_chunk_close.is_some()||!self.construction.terminal_is_empty(){(false,0,0)}else{self.wire.close_step(bytes)}}
 pub fn terminal_is_empty(&self)->bool{self.media_import.archive_abandon.is_none()&&self.media_import.archive_producer.is_none()&&self.media_value_receiver.is_none()&&self.media_value.is_none()&&self.media_value_close.is_none()&&self.media_source.is_none()&&self.media_source_close.is_none()&&self.media_meta.is_none()&&self.media_descriptor_receiver.is_none()&&self.media_descriptor.is_none()&&self.media_descriptor_close.is_none()&&self.window_load.terminal_is_empty()&&self.receiving.is_none()&&self.media_submission.is_none()&&self.media_submission_close.is_none()&&self.media_poll.is_none()&&self.media_poll_close.is_none()&&self.media_status.is_none()&&self.media_status_close.is_none()&&self.media_chunk.is_none()&&self.media_chunk_close.is_none()&&self.construction.terminal_is_empty()&&self.media_place.terminal_is_empty()&&self.compound_place.terminal_is_empty()&&self.wire.terminal_is_empty()}
}

impl Drop for OriginalDecodedPluginCommand{fn drop(&mut self){assert!(std::thread::panicking()||self.media_import.archive_abandon.is_none()&&self.media_import.archive_producer.is_none()&&self.media_value_receiver.is_none()&&self.media_value.is_none()&&self.media_value_close.is_none()&&self.media_source.is_none()&&self.media_source_close.is_none()&&self.media_meta.is_none()&&self.media_descriptor_receiver.is_none()&&self.media_descriptor.is_none()&&self.media_descriptor_close.is_none()&&self.window_load.terminal_is_empty()&&self.media_submission.is_none()&&self.media_submission_close.is_none()&&self.media_poll.is_none()&&self.media_poll_close.is_none()&&self.media_status.is_none()&&self.media_status_close.is_none()&&self.media_chunk.is_none()&&self.media_chunk_close.is_none()&&self.construction.terminal_is_empty(),"original media submission requires paid handle return before decoded owner drop")}}

use semio_plugin_job_receiving::original_pack_failure::OriginalCommandPackFailure;

/// 🪜️ Repeats one paid receiving step within the turn's own slice while each step spends fuel or retained budget; stops on completion, on the slice ending or on a step that spent nothing, so a command whose bytes need many parser steps is received in a few turns instead of one step per turn.
fn step_slice(cx:&mut StepContext<'_>,mut step:impl FnMut(&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
 loop{
  let before=(cx.retained_progress(),cx.fuel_remaining());
  if step(cx)?{return Ok(true)}
  if cx.should_yield(){cx.note_silent_gate("manifest#step-slice-yield",None);return Ok(false)}
  if (cx.retained_progress(),cx.fuel_remaining())==before{cx.note_silent_gate("manifest#step-slice-spent-nothing",None);return Ok(false)}
 }
}

/// ♻️ Continues a close only while the same original turn records paid progress.
fn retirement_slice(cx:&mut StepContext<'_>,mut step:impl FnMut(&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
 while !cx.retirement_should_yield(){
  let before=(cx.retained_progress(),cx.original_work_units_spent());
  if step(cx)?{return Ok(true)}
  if (cx.retained_progress(),cx.original_work_units_spent())==before{cx.note_silent_gate("manifest#retirement-slice-spent-nothing",None);return Ok(false)}
 }
 cx.note_silent_gate("manifest#retirement-slice-yield",None);
 Ok(false)
}

impl OriginalManifestCommandReceiving {
    async fn advance_surface_refresh<PA: PluginApp>(
        &mut self,
        runtime: &PluginRuntime<PA>,
        instance_id: u32,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.refresh_ready {
            return Ok(true);
        }
        let Some(refresh) = self.refresh.as_mut() else {
            OriginalSurfaceRefresh::admit(cx, &mut self.construction, &mut self.refresh)?;
            cx.note_silent_gate("manifest#surface-refresh-admit",None);
            return Ok(false);
        };
        let meta = self.metadata.as_mut().and_then(|metadata| metadata.meta.as_mut())
            .ok_or_else(|| refusal("original surface metadata is absent"))?;
        self.refresh_ready = with_instances_turn_mut(runtime, |list| {
            let mut instance = find_instance(list, instance_id)?;
            step_slice(cx, |cx| refresh.advance(&mut instance.surface_contexts, &mut meta.view_state, cx))
        }).await?;
        if !self.refresh_ready{cx.note_silent_gate("manifest#surface-refresh-pending",None);}
        Ok(self.refresh_ready)
    }
}

impl OriginalDecodedPluginCommand{
 pub async fn advance_manifest_step<PA:PluginApp>(&mut self,runtime:&PluginRuntime<PA>,instance_id:u32,commit_witness:bool,window_selection:bool,picker_custody:bool,mounted_origin:Option<semio_framework::kernel::MountedUiActionOrigin>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<Option<(u64,ManifestOutcome)>,OriginalTurnFailure>{
  let seq=self.command_seq.ok_or_else(||refusal("original manifest receiving lost its command sequence"))?;
  if self.receiving.is_none(){let artifact=self.artifact;let(source,_,receiving)=self.command_parts()?;let limits=ingress_pack_limits(runtime.mounted_policy.preparation,runtime.mounted_policy.turn_release_share(),Some(source.len()))?;*receiving=OriginalManifestCommandReceiving::admit(source,artifact,limits,cx)?;return Ok(None)}
  if !self.receiving.as_ref().unwrap().finished(){
   let(_,view_state,receiving)=self.command_parts()?;let receiving=receiving.as_mut().unwrap();if !step_slice(cx,|cx|receiving.advance_step(cx))?{cx.note_silent_gate("manifest#receiving-advance-pending",None);return Ok(None)}
   if receiving.metadata.is_none()||!receiving.construction.terminal_is_empty(){let limits=ingress_pack_limits(runtime.mounted_policy.preparation,runtime.mounted_policy.turn_release_share(),None)?;OriginalManifestMetadata::admit(view_state,limits,cx,&mut receiving.construction,&mut receiving.metadata)?;return Ok(None)}
   {let actors=runtime.instance_actors.try_borrow().map_err(|_|refusal("original actor registry is busy"))?;let actor=actors.get(instance_id).ok_or_else(||refusal("original actor authority is absent"))?;let actor=std::str::from_utf8(&actor.bytes[..usize::from(actor.len)]).map_err(|_|refusal("original actor authority is malformed"))?;if !step_slice(cx,|cx|receiving.metadata.as_mut().unwrap().advance(actor,instance_id,cx))?{cx.note_silent_gate("manifest#metadata-advance-pending",None);return Ok(None)}}

   if picker_custody {
    let address=receiving.action.as_ref().filter(|_|receiving.is_action()).ok_or_else(||refusal("picker demand requires an original window action"))?;
    let program=runtime.plugin.borrow();let program=program.as_ref().ok_or_else(||refusal("picker demand has no plugin owner"))?;
    if mounted_origin.is_none()||program.manifest.plugin_id!=address.plugin_id||!program.descriptor_extras().admits_picker_custody(address){return Err(refusal("picker demand is not declared for this mounted action"))}
   }
   if window_selection {
    let address=receiving.action.as_ref().filter(|_|receiving.is_action()).ok_or_else(||refusal("selection demand requires an original window action"))?;
    let program=runtime.plugin.borrow();let program=program.as_ref().ok_or_else(||refusal("selection demand has no plugin owner"))?;
    if mounted_origin.is_none()||program.manifest.plugin_id!=address.plugin_id||!program.descriptor_extras().admits_window_selection(address){return Err(refusal("selection demand is not declared for this mounted action"))}
   }
   if commit_witness && (receiving.is_artifact() || (!receiving.is_action() && !receiving.address.as_ref().is_some_and(|address|matches!(&address.owner,ManifestCommandOwnerAddress::App{..})))){
    return Err(refusal("commit witness requires an original application action or command address"));
   }
   if receiving.is_artifact()&&receiving.begin_dispatch(){let refused=with_instances_turn_mut(runtime,|list|{let instance=find_instance(list,instance_id)?;Ok(instance.app.input_refusal(receiving.fields[0].as_deref().unwrap()))}).await?;if let Some(fault)=refused{receiving.finish_refusal(fault);return Ok(None)}}
   let result=if receiving.is_artifact(){let(action,args,meta)=receiving.artifact_parts();if !DOCUMENT_COMMAND_ACTION_IDS.contains(&action){return Err(refusal("original ArtifactCommand action is not owned by this command channel"))}with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;drive_self_waking_ready(instance.app.handle_action(action,args,meta,identity,cx))}).await?}else if receiving.is_action(){
    if !receiving.context_ready{
     if receiving.projection.is_none(){
      let expected=expected_action_document_revision(receiving.parsed.as_ref())?;
      if !paid(cx,size_of::<Option<[u8;32]>>())?{cx.note_silent_gate("manifest#revision-capture-unpaid",None);return Ok(None)}
      receiving.metadata.as_mut().unwrap().meta.as_mut().ok_or_else(||refusal("staged original metadata is absent"))?.expected_document_revision=expected;
      OriginalWindowViewBinding::admit(cx,&mut receiving.construction,&mut receiving.projection)?;return Ok(None)
     }
     let address=receiving.action.as_ref().unwrap();let meta=receiving.metadata.as_mut().unwrap().meta.as_mut().ok_or_else(||refusal("original action metadata is absent"))?;let projection=receiving.projection.as_mut().unwrap();if !step_slice(cx,|cx|projection.advance(meta,address,cx))?{cx.note_silent_gate("manifest#projection-advance-pending",None);return Ok(None)}receiving.action_mode_active=projection.mode_active;receiving.context_ready=true;
    }
    if !receiving.advance_surface_refresh(runtime,instance_id,cx).await?{cx.note_silent_gate("manifest#action-surface-refresh-pending",None);return Ok(None)}
    if !runtime.plugin.borrow().as_ref().is_some_and(|program|program.manifest.plugin_id==receiving.action.as_ref().unwrap().plugin_id){return Err(refusal("original action plugin owner is foreign"))}
    if receiving.begin_dispatch(){let refused=with_instances_turn_mut(runtime,|list|{let instance=find_instance(list,instance_id)?;Ok(instance.app.input_refusal(&receiving.action.as_ref().unwrap().action_id))}).await?;if let Some(fault)=refused{receiving.finish_refusal(fault);return Ok(None)}}
    let mode_active=receiving.action_mode_active;let(address,args,fault,meta)=receiving.action_parts();
    with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;drive_self_waking_ready(instance.app.handle_action_invocation(address,args,fault,mode_active.then_some(address.mode_id.as_str()),commit_witness,window_selection,picker_custody,mounted_origin,meta,identity,cx))}).await?
   }else{
    if !receiving.context_ready{if let ManifestCommandOwnerAddress::Mode{mode_id,..}=&receiving.address.as_ref().unwrap().owner{if receiving.metadata.as_ref().unwrap().meta.as_ref().and_then(|meta|meta.view_state.as_deref()).and_then(|view|view.active_mode_id.as_deref())!=Some(mode_id.as_str()){return Err(refusal("original command mode is inactive"))}}receiving.context_ready=true;}
    if matches!(receiving.address.as_ref().unwrap().owner,ManifestCommandOwnerAddress::App{..}|ManifestCommandOwnerAddress::Mode{..})&&!receiving.advance_surface_refresh(runtime,instance_id,cx).await?{cx.note_silent_gate("manifest#command-surface-refresh-pending",None);return Ok(None)}
    if matches!(receiving.address.as_ref().unwrap().owner,ManifestCommandOwnerAddress::App{..}|ManifestCommandOwnerAddress::Mode{..})&&receiving.begin_dispatch(){let refused=with_instances_turn_mut(runtime,|list|{let instance=find_instance(list,instance_id)?;Ok(instance.app.input_refusal(&receiving.address.as_ref().unwrap().command_id))}).await?;if let Some(fault)=refused{receiving.finish_refusal(fault);return Ok(None)}}
    let(address,args,fault,meta)=receiving.dispatch_parts();let active=match &address.owner{ManifestCommandOwnerAddress::Mode{mode_id,..}=>Some(mode_id.as_str()),_=>None};match &address.owner{
     ManifestCommandOwnerAddress::Os=>return Err(refusal("OS commands require their actual OS dispatcher")),
     ManifestCommandOwnerAddress::Plugin{..}=>{let program=runtime.plugin.borrow();let program=program.as_ref().ok_or_else(||refusal("original command plugin is unavailable"))?;let args=args.as_ref().ok_or_else(||refusal("original plugin command arguments are absent"))?;Some(program.handle_plugin_command(&semio_framework::manifest::CommandInvocationView{address,arguments:args},meta.as_ref().ok_or_else(||refusal("original plugin metadata is absent"))?)?)},
     ManifestCommandOwnerAddress::App{plugin_id,..}|ManifestCommandOwnerAddress::Mode{plugin_id,..}=>{
      if !runtime.plugin.borrow().as_ref().is_some_and(|program|program.manifest.plugin_id==*plugin_id){return Err(refusal("original command plugin owner is foreign"))}
      with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;drive_self_waking_ready(instance.app.handle_command(address,args,fault,active,commit_witness,meta,identity,cx))}).await?
     }
    }
   };if let Some(result)=result{receiving.finish_dispatch(result)}else{cx.note_silent_gate("manifest#dispatch-pending",None);}return Ok(None)
  }
  let receiving=self.receiving.as_mut().unwrap();
  if !retirement_slice(cx,|cx|receiving.close_step(cx))?{cx.note_silent_gate("manifest#receiving-close-pending",None);return Ok(None)}
  if !self.wire.terminal_is_empty()&&!retirement_slice(cx,|cx|self.wire.close_original_step(cx))?{cx.note_silent_gate("manifest#wire-close-pending",None);return Ok(None)}
  let Some(result)=self.receiving.as_mut().unwrap().take_result(cx)?else{cx.note_silent_gate("manifest#take-result-pending",None);return Ok(None)};Ok(Some((seq,result)))
 }
}

#[doc(hidden)]
#[cfg(any(all(test, feature = "manifest-laws"),feature="original-actor-context-testing"))]
#[path="🧪️tests/🦀️.rs"]
pub mod tests;

#[doc(hidden)]
#[cfg(any(all(test, not(feature = "manifest-laws")),feature="original-actor-context-testing"))]
#[path="🧪️tests/📦️archive/🦀️.rs"]
pub mod archive_tests;

#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
pub fn original_manifest_metadata_law(){metadata::tests::original_manifest_metadata_retains_native_view_and_every_cancel_prefix()}
#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
/// 🖼️ Receives the view a session holds after importing many photos under bounded turns.
pub fn original_manifest_imported_view_law(){metadata::tests::original_manifest_metadata_receives_imported_views_under_bounded_turns()}

#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
/// 🧾️ Runs many import-size commands on one decoder and follows its owned ledger.
pub fn original_manifest_decoder_ownership_law(){metadata::tests::original_manifest_metadata_returns_its_decoder_ownership_after_every_command()}

#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
pub fn original_manifest_surface_refresh_law(){metadata::tests::original_manifest_surface_refresh_law()}

#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
pub fn original_manifest_surface_read_law(){metadata::tests::original_manifest_surface_read_law()}

#[cfg(feature="original-actor-context-testing")]
#[doc(hidden)]
pub fn original_manifest_binding_read_law(){metadata::tests::original_manifest_binding_read_law()}
