//! 🧵️ Imports one SVG document through cooperative parse steps and publishes it as the drawing's whole content.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_SVG_PUBLICATION_CONTRACTS, DRAWING_SVG_RAW_BYTES, DRAWING_SVG_TOOL_IDS, DrawingCommand, DrawingPlayApp};
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::SvgImportJob;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework::Fault;
use semio_s_artifact_draw_drawing_editor_commands::import_svg;
pub type App=semio_plugin::EditorApp<DrawingPlayApp>;
const STEP_BUDGET:usize=64;
pub struct Work{job:Option<SvgImportJob>,complete:bool}
impl Work{pub fn new()->Self{Self{job:None,complete:false}}}
impl ArtifactCommandWork<App> for Work {
 fn tool_id(&self)->&'static str{"importSvg"}
 fn extent(&self,command:&DrawingCommand,snapshot:&DrawingSnapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>)->Option<usize>{
  let DrawingCommand::ImportSvg(payload)=command else{return None};
  (!self.complete&&import_svg::validate(payload).is_ok()&&snapshot.layers.len()+snapshot.assets.len()<=4096).then_some(1)
 }
 fn work_demands(&self,_input:&ArtifactCommandInputs<'_,App>,_maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:size_of::<Emit>(),depth:1,..Default::default()})}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,App>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<App>,semio_framework_job::OriginalTurnFailure>{
  let original:Result<_,Fault>=(||{
   if self.complete||cx.is_cancelled(){return Err(Fault::from("SVG import cancelled or terminal"));}
   let DrawingCommand::ImportSvg(payload)=input.command else{return Err(Fault::from("drawing-svg-command-required"));};
   import_svg::validate(payload)?;
   if payload.payload.is_empty(){self.complete=true;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Complete(import_svg::request()));}
   if self.job.is_none(){self.job=Some(SvgImportJob::new(&payload.payload,&input.snapshot.id.to_string_owner()).map_err(Fault::from)?);cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Progress{stage:"svg-parse",preview:b""});}
   while !cx.should_yield(){
    let job=self.job.as_mut().ok_or_else(||Fault::from("SVG import lost its working state"))?;
    let progress=job.step(STEP_BUDGET).map_err(Fault::from)?;
    cx.consume_fuel(1);
    if progress.done{
     let mut snapshot=job.take().map_err(Fault::from)?;
     self.job=None;
     if snapshot.schema.is_empty(){snapshot.schema=DRAWING_DOCUMENT_SCHEMA.into();}
     self.complete=true;
     return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit{effects:vec![semio_s_artifact_draw_drawing_editor_interaction::drawing_reset_document_effect(&snapshot)],..Default::default()}));
    }
   }
   Ok(ArtifactCommandWorkStep::Progress{stage:"svg-import",preview:b""})
  })();
  original.map_err(semio_framework_job::OriginalTurnFailure::from)
 }
 fn begin_close(&mut self){self.job=None;}
 fn terminal_frame_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
type Emit=semio_plugin::Emit<semio_s_artifact_draw_drawing_mutations::DrawingMutation,semio_plugin::NoConfigMutation>;
pub struct DrawingSvgCommandJobFactory{keys:Vec<semio_framework::ToolFactoryKey>}
impl DrawingSvgCommandJobFactory{pub fn new(controller:&str)->Self{Self{keys:vec![semio_framework::ToolFactoryKey::new(controller,"importSvg")]}}}
impl semio_framework::ToolJobFactory for DrawingSvgCommandJobFactory {
 type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<App>;
 type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<App>;
 fn keys(&self)->&[semio_framework::ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{DRAWING_BOUNDED_PAYLOAD_SCHEMA}
 fn classification(&self)->semio_framework::InteractiveJobClassification{semio_framework::InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->semio_framework::ToolExecutionContract{semio_framework::ToolExecutionContract::resumable(DRAWING_SVG_RAW_BYTES,4096,1,262144,7500,1,1)}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:DRAWING_SVG_RAW_BYTES,checkpoint_resume:false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for DrawingSvgCommandJobFactory {
 type Owner=App;
 const TOOL_IDS:&'static[&'static str]=DRAWING_SVG_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=DRAWING_SVG_PUBLICATION_CONTRACTS;
}
pub fn build(request:&mut Option<semio_plugin::ArtifactOwnedToolJobRequest<App>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut semio_plugin::__job::StepContext<'_>)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
 let original=request.as_ref().ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"original SVG import request is absent"))?;
 let work=Work::new();
 if original.tool_id!="importSvg"||work.extent(&original.command,&original.snapshot,&original.interaction_state,Some(&original.context))!=Some(1){return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit,"SVG import exceeds its registered source capacity").into());}
 semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,DrawingCommand::command_id,DRAWING_SVG_RAW_BYTES,4096,false,|_|work)
}
