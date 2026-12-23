//! 🧵️ Imports one privately decoded image through cooperative work and explicit child retirement.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_IMAGE_PUBLICATION_CONTRACTS, DRAWING_IMAGE_RAW_BYTES, DRAWING_IMAGE_TOOL_IDS, DrawingCommand, DrawingPlayApp};
use semio_s_artifact_draw_drawing_editor_commands::import_image;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use semio_s_artifact_draw_drawing_io::image::DrawingImageAdmissionJob;
use semio_s_artifact_draw_drawing_editor_commands::import_image::publication::DrawingImagePublicationJob;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneGrant},ValueError};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework::Fault;
use semio_plugin::component::Emit;
use semio_plugin::component::NoConfigMutation;
pub type App=semio_plugin::EditorApp<DrawingPlayApp>;
/// 📂️ Funding of the one turn that asks the host for a replacement file.
const PICKER_BYTES:usize=8192;
/// 🪙️ Whether the step wallet still funds one whole work turn quoted as `demand`.
fn can_enter(grant:RetainedCloneGrant,demand:semio_framework_value::RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Workspace {job:Option<DrawingImageAdmissionJob>,publication:Option<DrawingImagePublicationJob>}
pub struct Work {workspace:Option<ControlledRetirement<Workspace>>,identity:Option<usize>,complete:bool,closing:bool}
impl Work {pub fn new()->Self {Self {workspace:None,identity:None,complete:false,closing:false}}}
impl ArtifactCommandWork<App> for Work {
 fn tool_id(&self)->&'static str {"importImage"}
 fn extent(&self,command:&DrawingCommand,snapshot:&DrawingSnapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>)->Option<usize> {
  let DrawingCommand::ImportImage(payload)=command else{return None};
  (!self.complete&&(import_image::asks_for_replacement(payload)||import_image::validate(payload).is_ok())&&snapshot.layers.len()+snapshot.assets.len()<=4096).then_some(1)
 }
 fn work_demands(&self,input:&ArtifactCommandInputs<'_,App>,_maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
  use semio_framework_value::{RetirementDemand,ValueRefusalKind};
  let DrawingCommand::ImportImage(payload)=input.command else{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing image command required"));};
  if import_image::asks_for_replacement(payload){return Ok(RetirementDemand{copy_bytes:PICKER_BYTES,capacity_bytes:PICKER_BYTES,depth:2,..Default::default()});}
  let Some(workspace)=self.workspace.as_ref().and_then(ControlledRetirement::original)else{return Ok(RetirementDemand{copy_bytes:size_of::<Workspace>()+size_of::<DrawingImageAdmissionJob>(),depth:1,..Default::default()});};
  if let Some(publication)=&workspace.publication{let mut demand=publication.work_demands(payload,input.operation,_maximum_copy_bytes)?;if publication.ready(){demand.copy_bytes+=size_of::<Emit<DrawingMutation,NoConfigMutation>>();}return Ok(demand);}
  let job=workspace.job.as_ref().unwrap();if job.progress().done{return Ok(RetirementDemand{copy_bytes:size_of::<DrawingImageAsset>()+size_of::<DrawingImagePublicationJob>(),depth:1,..Default::default()});}
  Ok(RetirementDemand{copy_bytes:job.next_copy_byte_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing image copy quote refused"))?,capacity_bytes:job.next_capacity_byte_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing image capacity quote refused"))?,depth:job.next_depth_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing image depth quote refused"))?,..Default::default()})
 }
 fn step(&mut self,input:&ArtifactCommandInputs<'_,App>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<App>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
  if self.complete||self.closing{return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-image-import-terminal"));}
  if cx.is_cancelled(){return Err(Fault::from("drawing.import.cancelled"));}
  let DrawingCommand::ImportImage(payload)=input.command else{return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-image-command-required"));};
  if import_image::asks_for_replacement(payload){
   let demand=self.work_demands(input,cx.retained_grant().maximum_copy_bytes).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;
   if !can_enter(cx.retained_grant(),demand){return Ok(ArtifactCommandWorkStep::Pending{stage:"drawing-image-picker",preview:b""});}
   let emit=import_image::request_replacement(payload.replace_id.clone().unwrap_or_default());
   self.complete=true;
   cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<semio_plugin::Effect>(),retained_capacity_bytes:emit.effects.capacity()*size_of::<semio_plugin::Effect>(),..Default::default()}).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.consume_fuel(1);
   return Ok(ArtifactCommandWorkStep::Complete(emit));
  }
  import_image::validate(payload)?;
  let identity=input.snapshot as*const DrawingSnapshot as usize;if self.identity.is_some_and(|old|old!=identity){return Err(Fault::from("drawing.import.changed"));}
  while !cx.should_yield(){
   let demand=self.work_demands(input,cx.retained_grant().maximum_copy_bytes).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;
   if !can_enter(cx.retained_grant(),demand){break;}
   if self.workspace.is_none(){
    let mut owner=ControlledRetirement::new(Workspace{job:None,publication:None}).map_err(|_|Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Image owner retirement admission refused"))?;
    let job=DrawingImageAdmissionJob::new(semio_framework_pixels::image_decoding::ImageDecodeInput{mime:import_image::source_mime(payload).unwrap(),data:payload.payload.as_str(),max_source_bytes:import_image::MAX_SOURCE_BYTES,max_bytes:67108864,max_pixels:import_image::MAX_PIXELS,max_chunks:65536}).map_err(|_|Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Image decoder admission refused"));
    match job{Ok(job)=>owner.original_mut().unwrap().job=Some(job),Err(error)=>{self.workspace=Some(owner);return Err(error);}}
    self.workspace=Some(owner);self.identity=Some(identity);cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.consume_fuel(1);continue;
   }
   let workspace=self.workspace.as_mut().unwrap().original_mut().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-image-retirement-started"))?;
   let grant=RetainedCloneGrant{maximum_items:1,..cx.retained_grant()};
   if let Some(publication)=&mut workspace.publication{
    if publication.ready(){let extra=size_of::<Emit<DrawingMutation,NoConfigMutation>>();let Some((output,mut receipt))=publication.take_result(payload,input.operation,RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant}).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?else{break;};let mut emit=Emit::default();emit.artifact_mutations=output.mutations;emit.interaction_writes=output.selection;receipt.copied_bytes+=extra;cx.consume_retained(receipt).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.consume_fuel(1);self.complete=true;return Ok(ArtifactCommandWorkStep::Complete(emit));}
    let receipt=publication.advance(input.snapshot,payload,input.operation,grant).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.consume_retained(receipt).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.set_stage("image-publication");cx.consume_fuel(1);if receipt.copied_items==0{break;}continue;
   }
   if workspace.job.as_ref().unwrap().progress().done{let Some((asset,mut receipt))=workspace.job.as_mut().unwrap().take_result(grant).map_err(|_|Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Image asset handoff refused"))?else{break;};workspace.publication=Some(DrawingImagePublicationJob::new(asset,input.operation));receipt.copied_bytes+=size_of::<DrawingImagePublicationJob>();cx.consume_retained(receipt).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.consume_fuel(1);continue;}
   let mut decoded = None;
   let invocation = cx.with_original_effect(grant, |_, effect| {
    let result = workspace.job.as_mut().unwrap().advance(payload.payload.as_str(), effect);
    decoded = Some((result, effect.performed_work()));
   });
   if let Some((result, performed)) = &decoded {
    cx.consume_fuel(u64::try_from(*performed).unwrap_or(u64::MAX).max(1));
    if let Ok((_, receipt)) = result {
     cx.consume_retained(*receipt).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;
    }
   }
   invocation.map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;
   let Some((result, _)) = decoded else { break; };
   let (progress,receipt)=result.map_err(|_|Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Image decoder work refused"))?;
   cx.set_stage(if progress.samples>0{"image-samples"}else{progress.decoding.map_or("image-decode",|progress|progress.phase)});
   if receipt.copied_items==0{break;}
  }
  Ok(ArtifactCommandWorkStep::Progress{stage:"image-import",preview:b""})
 
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
 fn begin_close(&mut self){self.closing=true;}
 fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep;
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let Some(workspace) = self.workspace.as_mut() else {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        };
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = workspace.next_demand(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| workspace.step(body, effect))?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{self.workspace.as_ref().map_or(Ok(0),ControlledRetirement::next_copy_byte_demand)}
 fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError>{self.workspace.as_ref().map_or(Ok(0),|workspace|workspace.next_capacity_byte_demand(copy))}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{self.workspace.as_ref().map_or(Ok(0),ControlledRetirement::next_release_byte_demand)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{self.workspace.as_ref().map_or(Ok(0),ControlledRetirement::next_depth_demand)}
 fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
 fn terminal_is_empty(&self)->bool {self.closing&&self.workspace.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
}
pub struct DrawingImageCommandJobFactory {keys:Vec<semio_framework::ToolFactoryKey>}
impl DrawingImageCommandJobFactory {pub fn new(controller:&str)->Self {Self {keys:vec![semio_framework::ToolFactoryKey::new(controller,"importImage")]}}}
impl semio_framework::ToolJobFactory for DrawingImageCommandJobFactory {
    type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<App>;
    type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<App>;
    fn keys(&self)->&[semio_framework::ToolFactoryKey] {&self.keys}
    fn payload_schema_id(&self)->&str {DRAWING_BOUNDED_PAYLOAD_SCHEMA}
    fn classification(&self)->semio_framework::InteractiveJobClassification {semio_framework::InteractiveJobClassification::Migrated}
    fn execution_contract(&self)->semio_framework::ToolExecutionContract {semio_framework::ToolExecutionContract::resumable(DRAWING_IMAGE_RAW_BYTES,4096,1,262144,7500,1,1)}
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

