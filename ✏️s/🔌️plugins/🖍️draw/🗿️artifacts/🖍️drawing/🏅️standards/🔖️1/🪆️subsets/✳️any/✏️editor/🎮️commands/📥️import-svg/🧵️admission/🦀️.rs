//! 🧵️ Imports one SVG document through cooperative parse steps and publishes it as the drawing's whole content.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_SVG_PUBLICATION_CONTRACTS, DRAWING_SVG_RAW_BYTES, DRAWING_SVG_TOOL_IDS};
use semio_plugin::ArtifactApp;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::SvgImportJob;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::report::svg_import_notice;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework::Fault;
use semio_s_artifact_draw_drawing_editor_commands::import_svg;
/// 🔌️ Reads the typed SVG import payload out of the owning app's command, so the app's command enum stays outside this crate.
pub type SvgExtractor=for<'a> fn(&'a dyn std::any::Any)->Option<&'a import_svg::ImportSvg>;
const STEP_BUDGET:usize=64;
pub struct Work{extract:SvgExtractor,job:Option<SvgImportJob>,complete:bool}
impl Work{pub fn new(extract:SvgExtractor)->Self{Self{extract,job:None,complete:false}}}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot>> ArtifactCommandWork<A> for Work where A::Command: 'static {
 fn tool_id(&self)->&'static str{"importSvg"}
 fn extent(&self,command:&A::Command,snapshot:&A::Snapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>)->Option<usize>{
  let payload=(self.extract)(command)?;
  (!self.complete&&import_svg::validate(payload).is_ok()&&snapshot.layers.len()+snapshot.assets.len()<=4096).then_some(1)
 }
 fn work_demands(&self,_input:&ArtifactCommandInputs<'_,A>,_maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{
  let original:Result<_,Fault>=(||{
   if self.complete||cx.is_cancelled(){return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "SVG import cancelled or terminal"));}
   let Some(payload)=(self.extract)(input.command) else{return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-svg-command-required"));};
   import_svg::validate(payload)?;
   if payload.payload.is_empty(){self.complete=true;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit::effect(import_svg::request_effect())));}
   if self.job.is_none(){self.job=Some(SvgImportJob::new(&payload.payload,&input.snapshot.id.to_string_owner()).map_err(Fault::from)?);cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Progress{stage:"svg-parse",preview:b""});}
   while !cx.should_yield(){
    let job=self.job.as_mut().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "SVG import lost its working state"))?;
    let progress=job.step(STEP_BUDGET).map_err(Fault::from)?;
    cx.consume_fuel(1);
    if progress.done{
     let german=input.context.and_then(|context|context.view_state.as_ref()).is_some_and(|view|view.locale==semio_ui_locale::Locale::De);
     let notice=svg_import_notice(job.dropped(),german);
     let mut snapshot=job.take().map_err(Fault::from)?;
     self.job=None;
     if snapshot.schema.is_empty(){snapshot.schema=DRAWING_DOCUMENT_SCHEMA.into();}
     self.complete=true;
     let mut effects=vec![semio_s_artifact_draw_drawing_editor_interaction::drawing_reset_document_effect(&snapshot)];
     if !notice.is_empty(){effects.push(semio_plugin::Effect::Notify{message:notice});}
     return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit{effects,..Default::default()}));
    }
   }
   Ok(ArtifactCommandWorkStep::Progress{stage:"svg-import",preview:b""})
  })();
  original.map_err(semio_framework_job::OriginalTurnFailure::from)
 }
 fn begin_close(&mut self){self.job=None;}
 fn terminal_frame_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
pub struct DrawingSvgCommandJobFactory<A>{keys:Vec<semio_framework::ToolFactoryKey>,app:std::marker::PhantomData<fn()->A>}
impl<A> DrawingSvgCommandJobFactory<A>{pub fn new(controller:&str)->Self{Self{keys:vec![semio_framework::ToolFactoryKey::new(controller,"importSvg")],app:std::marker::PhantomData}}}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot>> semio_framework::ToolJobFactory for DrawingSvgCommandJobFactory<A> where A::Command: 'static {
 type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<A>;
 type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<A>;
 fn keys(&self)->&[semio_framework::ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{DRAWING_BOUNDED_PAYLOAD_SCHEMA}
 fn classification(&self)->semio_framework::InteractiveJobClassification{semio_framework::InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->semio_framework::ToolExecutionContract{semio_framework::ToolExecutionContract::resumable(DRAWING_SVG_RAW_BYTES,4096,1,262144,7500,1,1)}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:DRAWING_SVG_RAW_BYTES,checkpoint_resume:false);
}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot>> semio_plugin::ArtifactOwnedToolJobFactory for DrawingSvgCommandJobFactory<A> where A::Command: 'static {
 type Owner=A;
 const TOOL_IDS:&'static[&'static str]=DRAWING_SVG_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=DRAWING_SVG_PUBLICATION_CONTRACTS;
}
pub fn build<A: ArtifactApp<Snapshot = DrawingSnapshot>>(request:&mut Option<semio_plugin::ArtifactOwnedToolJobRequest<A>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut semio_plugin::__job::StepContext<'_>,command_id:fn(&A::Command)->&'static str,extract:SvgExtractor)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
 let original=request.as_ref().ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"original SVG import request is absent"))?;
 let work=Work::new(extract);
 if original.tool_id!="importSvg"||<Work as ArtifactCommandWork<A>>::extent(&work,&original.command,&original.snapshot,&original.interaction_state,Some(&original.context))!=Some(1){return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit,"SVG import exceeds its registered source capacity").into());}
 semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,command_id,DRAWING_SVG_RAW_BYTES,4096,false,move|_|work)
}
