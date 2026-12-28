//! 🧵️ Imports one picture from its data URL: decodes the text and admits the file a bounded run at a time, then publishes it as it is.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_IMAGE_PUBLICATION_CONTRACTS, DRAWING_IMAGE_RAW_BYTES, DRAWING_IMAGE_TOOL_IDS, DrawingCommand, DrawingPlayApp};
use semio_s_artifact_draw_drawing_editor_commands::import_image;
use semio_s_artifact_draw_drawing_editor_commands::import_image::publication::DrawingImagePublicationJob;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework::Fault;
use semio_plugin::component::Emit;
use semio_plugin::component::NoConfigMutation;
use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneGrant,RetainedCloneProgress},ValueError,RetirementDemand};
use semio_s_artifact_draw_drawing_model::picture_pixels::AdmissionJob;
pub type App=semio_plugin::EditorApp<DrawingPlayApp>;
/// 📂️ Funding of the one turn that asks the host for a replacement file.
const PICKER_BYTES:usize=8192;
/// ⛽️ Work units one worker step may spend, one per run of bytes: the step ends at its deadline long before this quantum.
const WORK_UNITS:u64=1<<16;
/// 🫙️ Work units a step leaves unspent: the turn charges a little more behind the job, and a loan spent past its issue ends the program.
const RETURN_UNITS:u64=1024;
/// 🤝️ The one execution contract of `importImage`, shared by the factory and its proof.
pub const CONTRACT:semio_framework::ToolExecutionContract=semio_framework::ToolExecutionContract::resumable(DRAWING_IMAGE_RAW_BYTES,4096,WORK_UNITS,262144,7500,64,1);
/// 🪙️ Whether the step wallet still funds one whole work turn quoted as `demand`.
fn can_enter(grant:RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
pub struct Work {bytes:Vec<u8>,at:usize,admission:Option<AdmissionJob>,publication:Option<ControlledRetirement<DrawingImagePublicationJob>>,identity:Option<usize>,complete:bool,closing:bool}
impl Work {pub fn new()->Self {Self {bytes:Vec::new(),at:0,admission:None,publication:None,identity:None,complete:false,closing:false}}}
impl ArtifactCommandWork<App> for Work {
 fn tool_id(&self)->&'static str {"importImage"}
 fn extent(&self,command:&DrawingCommand,_snapshot:&DrawingSnapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>)->Option<usize> {
  let DrawingCommand::ImportImage(_)=command else{return None};
  (!self.complete).then_some(1)
 }
 fn work_demands(&self,input:&ArtifactCommandInputs<'_,App>,maximum_copy_bytes:usize)->Result<RetirementDemand,ValueError>{
  let DrawingCommand::ImportImage(payload)=input.command else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"drawing image command required"));};
  if import_image::asks_for_replacement(payload){return Ok(RetirementDemand{copy_bytes:PICKER_BYTES,capacity_bytes:PICKER_BYTES,depth:2,..Default::default()});}
  let Some(publication)=self.publication.as_ref().and_then(ControlledRetirement::original)else{return Ok(RetirementDemand{depth:1,..Default::default()});};
  let mut demand=publication.work_demands(payload,input.operation,maximum_copy_bytes)?;if publication.ready(){demand.copy_bytes+=size_of::<Emit<DrawingMutation,NoConfigMutation>>();}Ok(demand)
 }
 fn step(&mut self,input:&ArtifactCommandInputs<'_,App>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<App>, semio_framework_job::OriginalTurnFailure> {
  let original:Result<_,Fault>=(||{
   let invariant=|message:&'static str|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("drawing.internal.invariant"),message);
   let fault=|error:ValueError|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message());
   if self.complete||self.closing{return Err(invariant("drawing-image-import-terminal"));}
   if cx.is_cancelled(){return Err(Fault::from("drawing.import.cancelled"));}
   let DrawingCommand::ImportImage(payload)=input.command else{return Err(invariant("drawing-image-command-required"));};
   if import_image::asks_for_replacement(payload){
    if !can_enter(cx.retained_grant(),self.work_demands(input,0).map_err(fault)?){return Ok(ArtifactCommandWorkStep::Pending{stage:"drawing-image-picker",preview:b""});}
    let emit=import_image::request_replacement(payload.replace_id.clone().unwrap_or_default());
    self.complete=true;
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<semio_plugin::Effect>(),retained_capacity_bytes:emit.effects.capacity()*size_of::<semio_plugin::Effect>(),..Default::default()}).map_err(fault)?;cx.consume_fuel(1);
    return Ok(ArtifactCommandWorkStep::Complete(emit));
   }
   import_image::validate(payload)?;
   if self.identity.is_none()&&payload.replace_id.is_none(){let before=semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(input.snapshot);before.admit(semio_s_artifact_draw_drawing_model::limits::DrawingSize{layers:before.layers+1,roots:before.roots+usize::from(payload.parent_id.is_none()),assets:before.assets+1,..before})?;}
   let identity=input.snapshot as*const DrawingSnapshot as usize;if self.identity.is_some_and(|old|old!=identity){return Err(Fault::from("drawing.import.changed"));}
   self.identity=Some(identity);
   let floor=(cx.fuel_remaining()/8).min(RETURN_UNITS);
   while !cx.should_yield()&&cx.fuel_remaining()>floor{
    if self.publication.is_some(){
     let demand=self.work_demands(input,cx.retained_grant().maximum_copy_bytes).map_err(fault)?;
     if !can_enter(cx.retained_grant(),demand){break;}
     let grant=RetainedCloneGrant{maximum_items:1,..cx.retained_grant()};
     let publication=self.publication.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(||invariant("drawing-image-retirement-started"))?;
     if publication.ready(){
      let extra=size_of::<Emit<DrawingMutation,NoConfigMutation>>();
      let Some((output,mut receipt))=publication.take_result(payload,input.operation,RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant}).map_err(fault)?else{break;};
      let mut emit=Emit::default();emit.artifact_mutations=output.mutations;emit.interaction_writes=output.selection;receipt.copied_bytes+=extra;cx.consume_retained(receipt).map_err(fault)?;cx.consume_fuel(1);self.complete=true;
      return Ok(ArtifactCommandWorkStep::Complete(emit));
     }
     let receipt=publication.advance(input.snapshot,payload,input.operation,grant).map_err(fault)?;cx.consume_retained(receipt).map_err(fault)?;cx.set_stage("image-publication");cx.consume_fuel(1);
     if receipt.copied_items==0{break;}
     continue;
    }
    cx.consume_fuel(1);
    let Some(admission)=self.admission.as_mut() else{
     match import_image::payload_chunk(&payload.payload,self.at)?{
      Some((bytes,next))=>{self.bytes.extend_from_slice(&bytes);self.at=next;}
      None=>self.admission=Some(AdmissionJob::new(std::mem::take(&mut self.bytes)).map_err(|refused|Fault::from(refused.code()))?),
     }
     continue;
    };
    if let Some(asset)=admission.advance().map_err(|refused|Fault::from(refused.code()))?{
     self.admission=None;
     self.publication=Some(ControlledRetirement::new(DrawingImagePublicationJob::new(asset,input.operation)).map_err(|_|invariant("Image owner retirement admission refused"))?);
    }
   }
   Ok(ArtifactCommandWorkStep::Progress{stage:"image-import",preview:"{\"en\":\"Importing picture\",\"de\":\"Bild wird importiert\"}".as_bytes()})
  })();
  original.map_err(semio_framework_job::OriginalTurnFailure::from)
 }
 fn begin_close(&mut self){self.closing=true;self.admission=None;self.bytes=Vec::new();}
 fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
  use semio_framework_job::InteractiveJobCloseStep;
  if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
  if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
  let Some(publication) = self.publication.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
  let body = cx.retained_grant().maximum_copy_bytes;
  let demand = publication.next_demand(body)?;
  let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| publication.step(body, effect))?;
  Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
 }
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{self.publication.as_ref().map_or(Ok(0),ControlledRetirement::next_copy_byte_demand)}
 fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError>{self.publication.as_ref().map_or(Ok(0),|publication|publication.next_capacity_byte_demand(copy))}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{self.publication.as_ref().map_or(Ok(0),ControlledRetirement::next_release_byte_demand)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{self.publication.as_ref().map_or(Ok(0),ControlledRetirement::next_depth_demand)}
 fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
 fn terminal_is_empty(&self)->bool {self.closing&&self.publication.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
}
pub struct DrawingImageCommandJobFactory {keys:Vec<semio_framework::ToolFactoryKey>}
impl DrawingImageCommandJobFactory {pub fn new(controller:&str)->Self {Self {keys:vec![semio_framework::ToolFactoryKey::new(controller,"importImage")]}}}
impl semio_framework::ToolJobFactory for DrawingImageCommandJobFactory {
    type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<App>;
    type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<App>;
    fn keys(&self)->&[semio_framework::ToolFactoryKey] {&self.keys}
    fn payload_schema_id(&self)->&str {DRAWING_BOUNDED_PAYLOAD_SCHEMA}
    fn classification(&self)->semio_framework::InteractiveJobClassification {semio_framework::InteractiveJobClassification::Migrated}
    fn execution_contract(&self)->semio_framework::ToolExecutionContract {CONTRACT}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:DRAWING_IMAGE_RAW_BYTES,checkpoint_resume:false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for DrawingImageCommandJobFactory {
    type Owner=App;
    const TOOL_IDS:&'static[&'static str]=DRAWING_IMAGE_TOOL_IDS;
    const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=DRAWING_IMAGE_PUBLICATION_CONTRACTS;
}
pub fn build(request:&mut Option<semio_plugin::ArtifactOwnedToolJobRequest<App>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut semio_plugin::__job::StepContext<'_>)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
 let original=request.as_ref().ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"original Image import request is absent"))?;
 let work=Work::new();
 if original.tool_id!="importImage"||<Work as ArtifactCommandWork<App>>::extent(&work,&original.command,&original.snapshot,&original.interaction_state,Some(&original.context))!=Some(1) {return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit,"Image import exceeds its registered source capacity").into());}
 semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,DrawingCommand::command_id,DRAWING_IMAGE_RAW_BYTES,4096,false,|_|work)
}

