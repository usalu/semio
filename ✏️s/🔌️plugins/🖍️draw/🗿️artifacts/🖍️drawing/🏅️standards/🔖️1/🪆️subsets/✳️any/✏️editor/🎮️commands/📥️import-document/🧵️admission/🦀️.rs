//! 🧵️ Imports one document and publishes it as the drawing's whole content: SVG through cooperative parse steps, the other formats in one step.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_IMPORT_PUBLICATION_CONTRACTS, DRAWING_IMPORT_RAW_BYTES, DRAWING_IMPORT_TOOL_IDS};
use semio_plugin::ArtifactApp;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_s_artifact_draw_drawing_read::{drawing_from_file, ImportFormat};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::SvgImportJob;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::report::svg_import_notice;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework::Fault;
use semio_s_artifact_draw_drawing_editor_commands::import_document;
/// 🔌️ Reads the typed import payload out of the owning app's command, so the app's command enum stays outside this crate.
pub type ImportExtractor=for<'a> fn(&'a dyn std::any::Any)->Option<&'a import_document::ImportDocument>;
const STEP_BUDGET:usize=64;
/// ⛽️ Work units one worker step may spend, one per chunk of [`STEP_BUDGET`] items: the step ends at its deadline long before this quantum.
const WORK_UNITS:u64=1<<16;
/// 🤝️ The one execution contract of `importDocument`, shared by the factory and its proof.
pub const CONTRACT:semio_framework::ToolExecutionContract=semio_framework::ToolExecutionContract::resumable(DRAWING_IMPORT_RAW_BYTES,4096,WORK_UNITS,262144,7500,64,1);
pub struct Work{extract:ImportExtractor,job:Option<SvgImportJob>,complete:bool}
impl Work{pub fn new(extract:ImportExtractor)->Self{Self{extract,job:None,complete:false}}}
fn invariant(message:&'static str)->Fault{Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), message)}
/// 🩺️ A reader refusal as the notice the user sees: the stated code, else that the file is unreadable.
fn refusal(message:String)->Fault{Fault::from(if message.starts_with("drawing.import."){message.as_str()}else{"drawing.import.unreadable"})}
fn publish<A:ArtifactApp>(mut snapshot:DrawingSnapshot,notice:String)->ArtifactCommandWorkStep<A>{
 if snapshot.schema.is_empty(){snapshot.schema=DRAWING_DOCUMENT_SCHEMA.into();}
 let mut effects=vec![semio_s_artifact_draw_drawing_editor_interaction::drawing_reset_document_effect(&snapshot)];
 if !notice.is_empty(){effects.push(semio_plugin::Effect::Notify{message:notice});}
 ArtifactCommandWorkStep::Complete(semio_plugin::Emit{effects,..Default::default()})
}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot>> ArtifactCommandWork<A> for Work where A::Command: 'static {
 fn tool_id(&self)->&'static str{"importDocument"}
 fn extent(&self,command:&A::Command,snapshot:&A::Snapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>)->Option<usize>{
  let payload=(self.extract)(command)?;
  (!self.complete&&import_document::validate(payload).is_ok()&&snapshot.layers.len()+snapshot.assets.len()<=4096).then_some(1)
 }
 fn work_demands(&self,_input:&ArtifactCommandInputs<'_,A>,_maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{
  let original:Result<_,Fault>=(||{
   if self.complete||cx.is_cancelled(){return Err(invariant("Document import cancelled or terminal"));}
   let Some(payload)=(self.extract)(input.command) else{return Err(invariant("drawing-import-command-required"));};
   import_document::validate(payload)?;
   if payload.payload.is_empty(){self.complete=true;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit::effect(import_document::request_effect())));}
   let german=input.context.and_then(|context|context.view_state.as_ref()).is_some_and(|view|view.locale==semio_ui_locale::Locale::De);
   if self.job.is_none(){
    let bytes=import_document::opened_file_bytes(&payload.payload)?;
    let id=input.snapshot.id.to_string_owner();
    let format=ImportFormat::of(payload.name.as_deref().unwrap_or(""),&bytes);
    cx.consume_fuel(1);
    if format!=ImportFormat::Svg{
     let imported=drawing_from_file(format,&bytes,&id).map_err(refusal)?;
     semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(input.snapshot).admit(semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(&imported.snapshot))?;
     self.complete=true;
     return Ok(publish(imported.snapshot,imported.losses.notice(&format.name().to_uppercase(),german)));
    }
    let source=std::str::from_utf8(&bytes).map_err(|_|Fault::from("drawing.import.encoding"))?;
    self.job=Some(SvgImportJob::new(source,&id).map_err(Fault::from)?);
    return Ok(ArtifactCommandWorkStep::Progress{stage:"svg-parse",preview:b""});
   }
   while !cx.should_yield(){
    let job=self.job.as_mut().ok_or_else(||invariant("Document import lost its working state"))?;
    let progress=job.step(STEP_BUDGET).map_err(Fault::from)?;
    cx.consume_fuel(1);
    if progress.done{
     let notice=svg_import_notice(job.dropped(),german);
     let snapshot=job.take().map_err(Fault::from)?;
     self.job=None;
     semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(input.snapshot).admit(semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(&snapshot))?;
     self.complete=true;
     return Ok(publish(snapshot,notice));
    }
   }
   Ok(ArtifactCommandWorkStep::Progress{stage:"svg-import",preview:"{\"en\":\"Importing SVG\",\"de\":\"SVG wird importiert\"}".as_bytes()})
  })();
  original.map_err(semio_framework_job::OriginalTurnFailure::from)
 }
 fn begin_close(&mut self){self.job=None;}
 fn terminal_frame_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
pub struct DrawingImportCommandJobFactory<A>{keys:Vec<semio_framework::ToolFactoryKey>,app:std::marker::PhantomData<fn()->A>}
impl<A> DrawingImportCommandJobFactory<A>{pub fn new(controller:&str)->Self{Self{keys:vec![semio_framework::ToolFactoryKey::new(controller,"importDocument")],app:std::marker::PhantomData}}}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot>> semio_framework::ToolJobFactory for DrawingImportCommandJobFactory<A> where A::Command: 'static {
 type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<A>;
 type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<A>;
 fn keys(&self)->&[semio_framework::ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{DRAWING_BOUNDED_PAYLOAD_SCHEMA}
 fn classification(&self)->semio_framework::InteractiveJobClassification{semio_framework::InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->semio_framework::ToolExecutionContract{CONTRACT}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:DRAWING_IMPORT_RAW_BYTES,checkpoint_resume:false);
}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot>> semio_plugin::ArtifactOwnedToolJobFactory for DrawingImportCommandJobFactory<A> where A::Command: 'static {
 type Owner=A;
 const TOOL_IDS:&'static[&'static str]=DRAWING_IMPORT_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=DRAWING_IMPORT_PUBLICATION_CONTRACTS;
}
pub fn build<A: ArtifactApp<Snapshot = DrawingSnapshot>>(request:&mut Option<semio_plugin::ArtifactOwnedToolJobRequest<A>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut semio_plugin::__job::StepContext<'_>,command_id:fn(&A::Command)->&'static str,extract:ImportExtractor)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
 let original=request.as_ref().ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"original document import request is absent"))?;
 let work=Work::new(extract);
 if original.tool_id!="importDocument"||<Work as ArtifactCommandWork<A>>::extent(&work,&original.command,&original.snapshot,&original.interaction_state,Some(&original.context))!=Some(1){return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit,"Document import exceeds its registered source capacity").into());}
 semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,command_id,DRAWING_IMPORT_RAW_BYTES,4096,false,move|_|work)
}
