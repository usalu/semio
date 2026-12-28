//! 🧵️ Reads PDF pages in bounded turns: `importPdf` inserts one group per chosen page in one edit, `openPdf` replaces the drawing with one page.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_PDF_PUBLICATION_CONTRACTS, DRAWING_PDF_RAW_BYTES, DRAWING_PDF_TOOL_IDS};
use semio_plugin::ArtifactApp;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_plugin::{NaturalFileDecodeCursor,NaturalFileDecodeOwner,NaturalFileDecodeStep,PluginLifecycleStep,ToolExecutionContract};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::{PdfImportJob,PdfImportLimits};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::insert::insertion_parent;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::batch::{PdfBatch,PdfBatchLimits,PdfBatchPlacement,PdfBatchResult};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::program::PdfRefusal;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::report::pdf_import_notice;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::stdio::PdfPageMapping;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::pages::check_pages;
use semio_s_artifact_draw_drawing_editor_commands::import_pdf::additions::{add_layers,add_pictures};
use semio_s_artifact_draw_drawing_editor_commands::import_pdf::pictures::PictureNaming;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::{build_pdf_natural_decode,decode_pdf};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN,DRAWING_INTERACTION_GRANULARITY};
use semio_s_artifact_draw_drawing_editor_commands::{import_pdf,open_pdf};
use semio_framework::Fault;
use semio_ui_locale::{Locale,LocalizedLabel};
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError};

/// 🔀️ The typed payload of either PDF command.
#[derive(Clone,Copy)]
pub enum PdfRequest<'a>{Import(&'a import_pdf::ImportPdf),Open(&'a open_pdf::OpenPdf)}
impl PdfRequest<'_>{
 fn payload(&self)->&str{match self{Self::Import(input)=>&input.payload,Self::Open(input)=>&input.payload}}
 fn page(&self)->Option<usize>{match self{Self::Import(_)=>None,Self::Open(input)=>input.page}}
 fn pages(&self)->Option<&str>{match self{Self::Import(input)=>input.pages.as_deref(),Self::Open(_)=>None}}
 fn validate(&self)->Result<(),Fault>{match self{Self::Import(input)=>import_pdf::validate(input),Self::Open(input)=>open_pdf::validate(input)}}
 fn file_request(&self)->semio_plugin::Effect{match self{Self::Import(input)=>import_pdf::request_effect(input),Self::Open(input)=>open_pdf::request_effect(input.page)}}
}
/// 🔌️ Reads the typed PDF payload out of the owning app's command, so the app's command enum stays outside this crate.
pub type PdfExtractor=for<'a> fn(&'a dyn std::any::Any)->Option<PdfRequest<'a>>;
const STEP_BUDGET:usize=64;
/// ⛽️ Work units one worker step may spend, one per chunk of [`STEP_BUDGET`] items: the step ends at its deadline long before this quantum.
pub const PDF_WORK_UNITS:u64=1<<16;
#[cfg(test)]
#[path="🧪️tests/🔬️quantum/🦀️.rs"]
mod quantum_laws;
/// 📣️ "File i of n" for every position in a list of up to eight files.
const FILE_PREVIEWS:[&[&[u8]];import_pdf::MAX_FILES]=[
 &[br#"{"en":"File 1 of 1","de":"Datei 1 von 1"}"#],
 &[br#"{"en":"File 1 of 2","de":"Datei 1 von 2"}"#,br#"{"en":"File 2 of 2","de":"Datei 2 von 2"}"#],
 &[br#"{"en":"File 1 of 3","de":"Datei 1 von 3"}"#,br#"{"en":"File 2 of 3","de":"Datei 2 von 3"}"#,br#"{"en":"File 3 of 3","de":"Datei 3 von 3"}"#],
 &[br#"{"en":"File 1 of 4","de":"Datei 1 von 4"}"#,br#"{"en":"File 2 of 4","de":"Datei 2 von 4"}"#,br#"{"en":"File 3 of 4","de":"Datei 3 von 4"}"#,br#"{"en":"File 4 of 4","de":"Datei 4 von 4"}"#],
 &[br#"{"en":"File 1 of 5","de":"Datei 1 von 5"}"#,br#"{"en":"File 2 of 5","de":"Datei 2 von 5"}"#,br#"{"en":"File 3 of 5","de":"Datei 3 von 5"}"#,br#"{"en":"File 4 of 5","de":"Datei 4 von 5"}"#,br#"{"en":"File 5 of 5","de":"Datei 5 von 5"}"#],
 &[br#"{"en":"File 1 of 6","de":"Datei 1 von 6"}"#,br#"{"en":"File 2 of 6","de":"Datei 2 von 6"}"#,br#"{"en":"File 3 of 6","de":"Datei 3 von 6"}"#,br#"{"en":"File 4 of 6","de":"Datei 4 von 6"}"#,br#"{"en":"File 5 of 6","de":"Datei 5 von 6"}"#,br#"{"en":"File 6 of 6","de":"Datei 6 von 6"}"#],
 &[br#"{"en":"File 1 of 7","de":"Datei 1 von 7"}"#,br#"{"en":"File 2 of 7","de":"Datei 2 von 7"}"#,br#"{"en":"File 3 of 7","de":"Datei 3 von 7"}"#,br#"{"en":"File 4 of 7","de":"Datei 4 von 7"}"#,br#"{"en":"File 5 of 7","de":"Datei 5 von 7"}"#,br#"{"en":"File 6 of 7","de":"Datei 6 von 7"}"#,br#"{"en":"File 7 of 7","de":"Datei 7 von 7"}"#],
 &[br#"{"en":"File 1 of 8","de":"Datei 1 von 8"}"#,br#"{"en":"File 2 of 8","de":"Datei 2 von 8"}"#,br#"{"en":"File 3 of 8","de":"Datei 3 von 8"}"#,br#"{"en":"File 4 of 8","de":"Datei 4 von 8"}"#,br#"{"en":"File 5 of 8","de":"Datei 5 von 8"}"#,br#"{"en":"File 6 of 8","de":"Datei 6 von 8"}"#,br#"{"en":"File 7 of 8","de":"Datei 7 von 8"}"#,br#"{"en":"File 8 of 8","de":"Datei 8 von 8"}"#]
];
const BASE64_STEP_CHARS:usize=65_536;
/// 🧱️ Most estimated bytes one creation carries; a larger page travels as its shell and children within the same step.
const CREATION_BYTES:usize=131_072;
/// 🧠️ Most live bytes the reader may retain for one admitted file.
const MAXIMUM_READER_OUTPUT_BYTES:usize=268_435_456;
fn invariant(message:&'static str)->Fault{Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), message)}
fn refused(refusal:PdfRefusal)->Fault{Fault::from(refusal.code())}
/// 🚫️ The reader's own reason as an import refusal.
fn unread(message:String)->&'static str{
 if message.contains("secret-rejected")||message.contains("encrypt"){"drawing.import.pdf-encrypted"}else if message.contains("reference reader")||message.contains("reference decoding"){"drawing.import.pdf-structure"}else{"drawing.import.pdf-unreadable"}
}
fn reader_contract()->ToolExecutionContract{ToolExecutionContract::bounded_first_step(import_pdf::MAXIMUM_FILE_BYTES,4_096,1,MAXIMUM_READER_OUTPUT_BYTES,7_500)}
/// 🪪️ A layer and asset prefix no other operation mints.
fn fresh_root(operation:&semio_plugin::AppOperationContext)->String{
 let mut hash=semio_framework_hash::Sha256::new();
 hash.update(b"semio.draw.pdf-insert/v1");hash.update(&operation.canonical_base_revision);hash.update(&operation.app_instance_id.to_be_bytes());hash.update(&operation.operation_id.to_be_bytes());hash.update(&operation.generation.to_be_bytes());hash.update(operation.authoring_seed.as_bytes());
 hash.finalize().iter().take(12).fold("pdf-".to_owned(),|mut text,byte|{use std::fmt::Write;let _=write!(text,"{byte:02x}");text})
}
/// 🗣️ The sentence in the view's language; without a view both languages are said, none is assumed.
fn said<A: ArtifactApp>(input:&ArtifactCommandInputs<'_,A>,label:&LocalizedLabel)->String{
 match input.context.and_then(|context|context.view_state.as_ref()){
  Some(view)=>label.resolve(view.terminology,view.locale).to_owned(),
  None=>format!("{}\n{}",label.resolve(semio_ui_locale::Terminology::Native,Locale::En),label.resolve(semio_ui_locale::Terminology::Native,Locale::De)),
 }
}
fn notify<A: ArtifactApp>(input:&ArtifactCommandInputs<'_,A>,label:Option<&LocalizedLabel>)->Vec<semio_plugin::Effect>{
 label.map(|label|semio_plugin::Effect::Notify{message:said(input,label)}).into_iter().collect()
}
enum Stage{Start,Next,Text{at:usize,bytes:Vec<u8>},Read,Page,Map(Box<PdfPageMapping>),Interpret,Name(Box<(PdfBatchResult,PictureNaming,std::collections::BTreeSet<String>)>),Release,Open(Box<PdfImportJob>),Done}
pub struct Work{extract:PdfExtractor,tool:&'static str,stage:Stage,batch:Option<Box<PdfBatch>>,reader:Option<Box<dyn NaturalFileDecodeCursor<PdfSnapshot>>>,snapshot:Option<std::sync::Arc<PdfSnapshot>>,closing:bool}
impl Work{
 pub fn new(extract:PdfExtractor,tool:&'static str)->Self{Self{extract,tool,stage:Stage::Start,batch:None,reader:None,snapshot:None,closing:false}}
 /// 🚫️ A file that fails is left out of an insert; opening it fails as a whole.
 fn lose(&mut self,code:&'static str)->Result<(),Fault>{
  let Some(batch)=self.batch.as_mut() else{return Err(Fault::from(code));};
  batch.fail(code);
  self.retire();
  Ok(())
 }
 /// ♻️ Starts closing the reader of the file just finished, once; the release turns follow.
 fn retire(&mut self){
  if let Some(reader)=self.reader.as_mut(){reader.begin_close();}
  self.snapshot=None;
  self.stage=Stage::Release;
 }
/// 📄️ Opening maps its page; an insert keeps the document and takes its chosen pages one by one.
 fn map(&mut self,snapshot:PdfSnapshot,page:Option<usize>)->Result<(),Fault>{
  if let Some(batch)=self.batch.as_mut(){
   batch.choose(snapshot.pages.len());
   self.snapshot=Some(std::sync::Arc::new(snapshot));
   self.stage=Stage::Page;
   return Ok(());
  }
  self.stage=Stage::Map(Box::new(PdfPageMapping::new(snapshot,page).map_err(refused)?));
  Ok(())
 }
 /// 🚫️ A page that cannot be mapped is left out of an insert; opening fails as a whole.
 fn lose_page(&mut self,code:&'static str)->Result<(),Fault>{
  let Some(batch)=self.batch.as_mut() else{return Err(Fault::from(code));};
  batch.fail_page(code);
  self.stage=Stage::Page;
  Ok(())
 }
 fn preview(&self)->&'static [u8]{
  self.batch.as_ref().filter(|batch|batch.files()>1).and_then(|batch|FILE_PREVIEWS.get(batch.files()-1)?.get(batch.current()).copied()).unwrap_or(b"")
 }
 fn reader_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let Some(reader)=self.reader.as_ref() else{return Ok(Default::default());};
  if let Some(demand)=reader.original_close_demand(){return Ok(demand);}
  if reader.terminal_is_empty(){return Ok(RetirementDemand{release_bytes:size_of_val(&**reader),depth:1,..Default::default()});}
  reader.retirement_demands(body)
 }
 /// ♻️ One retirement turn of the reader and the file bytes it holds.
 fn release_reader(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
  if self.reader.is_none(){return Ok(InteractiveJobCloseStep::Complete{progress:RetainedCloneProgress::default()});}
  if let Some(reader)=self.reader.as_mut().filter(|reader|reader.original_close_demand().is_some()){
   return Ok(match reader.close_original_step(cx)?{InteractiveJobCloseStep::Complete{progress}=>InteractiveJobCloseStep::Pending{progress},step=>step});
  }
  let demand=self.reader_demand(cx.retained_grant().maximum_copy_bytes)?;
  let slot=&mut self.reader;
  semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|->Result<RetainedCloneStep,ValueError>{
   let Some(reader)=slot.as_mut() else{return Ok(RetainedCloneStep::Complete(Default::default()));};
   if reader.terminal_is_empty(){
    let released_bytes=size_of_val(&**reader);
    slot.take();
    effect.performed(1)?;
    return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes,..Default::default()}));
   }
   Ok(match reader.close_chained(effect)?{
    PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>RetainedCloneStep::Progress(progress),
    _=>RetainedCloneStep::Progress(Default::default()),
   })
  })
 }
}
/// 📦️ Every accepted page as the command's one emission: each distinct picture once, the inserted groups selected.
fn inserted<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>>(input:&ArtifactCommandInputs<'_,A>,result:PdfBatchResult,naming:PictureNaming)->ArtifactCommandWorkStep<A>{
 let mut emit=semio_plugin::Emit::default();
 emit.effects=notify(input,result.notice.as_ref());
 let mut layers=result.layers;
 for (_,_,layer) in &mut layers{naming.rename(layer);}
 emit.artifact_mutations.extend(add_pictures(naming.into_assets()));
 emit.artifact_mutations.extend(add_layers(layers));
 if !result.selected.is_empty(){
  let targets=result.selected.into_iter().map(|id|protocol::InteractionTarget{granularity:DRAWING_INTERACTION_GRANULARITY.into(),id}).collect();
  emit.interaction_writes.push(semio_plugin::InteractionWrite{domain:DRAWING_INTERACTION_DOMAIN.into(),targets,merge:protocol::MergeMode::Replace});
 }
 ArtifactCommandWorkStep::Complete(emit)
}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>> ArtifactCommandWork<A> for Work where A::Command: 'static {
 fn tool_id(&self)->&'static str{self.tool}
 fn extent(&self,command:&A::Command,snapshot:&A::Snapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>)->Option<usize>{
  let request=(self.extract)(command)?;
  (!matches!(self.stage,Stage::Done)&&request.validate().is_ok()&&snapshot.layers.len()+snapshot.assets.len()<=4096).then_some(1)
 }
 fn work_demands(&self,_input:&ArtifactCommandInputs<'_,A>,_maximum_copy_bytes:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{
  if matches!(self.stage,Stage::Release){
   self.release_reader(cx)?;
   if self.reader.is_none(){self.stage=Stage::Next;}
   return Ok(ArtifactCommandWorkStep::Progress{stage:"pdf-release",preview:self.preview()});
  }
  let original:Result<_,Fault>=(||{
   if self.closing||matches!(self.stage,Stage::Done)||cx.is_cancelled(){return Err(invariant("PDF import cancelled or terminal"));}
   let Some(request)=(self.extract)(input.command) else{return Err(invariant("drawing-pdf-command-required"));};
   let at=self.batch.as_ref().map_or(0,|batch|batch.current());
   let payload=match request{PdfRequest::Import(command)=>import_pdf::files(command).get(at).map_or("",|file|file.payload),PdfRequest::Open(command)=>command.payload.as_str()};
   let stage=match std::mem::replace(&mut self.stage,Stage::Done){
    Stage::Start=>{
     request.validate()?;
     if let Some(pages)=request.pages(){check_pages(pages).map_err(|refusal|Fault::from(refusal.code()))?;}
     cx.consume_fuel(1);
     if payload.is_empty(){return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit::effect(request.file_request())));}
     self.stage=match request{
      PdfRequest::Open(_)=>Stage::Text{at:0,bytes:Vec::new()},
      PdfRequest::Import(command)=>{
       let selected=input.interaction.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.iter().map(ToString::to_string).collect::<Vec<_>>()).unwrap_or_default();
       let parent=insertion_parent(input.snapshot,command.parent_id.as_deref(),&selected);
       let index=command.insert_index.filter(|_|command.parent_id.is_none()||parent.is_some()).or_else(||parent.is_none().then_some(input.snapshot.layers.len()));
       let placement=PdfBatchPlacement{document:input.snapshot.id.to_string_owner(),root:fresh_root(input.operation),parent,index,centre:command.x.zip(command.y).map(|(x,y)|[x,y])};
       let names=import_pdf::files(command).iter().map(|file|file.name.map(str::to_owned)).collect();
       self.batch=Some(Box::new(PdfBatch::new(names,command.pages.clone(),placement,PdfBatchLimits::default(),CREATION_BYTES).map_err(Fault::from)?));
       Stage::Next
      }
     };
     "pdf-open"
    }
    Stage::Next=>{
     cx.consume_fuel(1);
     let batch=self.batch.as_mut().ok_or_else(||invariant("PDF import lost its file list"))?;
     if batch.done(){
      let mut result=batch.take().map_err(refused)?;
      let naming=PictureNaming::new(fresh_root(input.operation),std::mem::take(&mut result.assets));
      self.stage=Stage::Name(Box::new((result,naming,Default::default())));
      return Ok(ArtifactCommandWorkStep::Progress{stage:"pdf-pictures",preview:self.preview()});
     }
     self.stage=match import_pdf::body(payload){
      None=>{batch.fail("drawing.import.pdf-unreadable");Stage::Next}
      Some(body)=>{
       let length=body.len()/4*3-body.bytes().rev().take(2).filter(|byte|*byte==b'=').count().min(body.len()/4*3);
       if batch.admit_bytes(length,import_pdf::MAXIMUM_FILE_BYTES){Stage::Text{at:0,bytes:Vec::new()}}else{Stage::Next}
      }
     };
     "pdf-open"
    }
    Stage::Text{mut at,mut bytes}=>{
     let body=import_pdf::body(payload).ok_or_else(||Fault::from("drawing.import.pdf-unreadable"))?.as_bytes();
     let mut broken=false;
     while at<body.len()&&!broken&&!cx.should_yield(){
      let end=body.len().min(at+BASE64_STEP_CHARS);
      match std::str::from_utf8(&body[at..end]).ok().and_then(|text|base64_codec::base64_standard_decode(text).ok()){Some(decoded)=>bytes.extend(decoded),None=>broken=true}
      at=end;
      cx.consume_fuel(1);
     }
     if broken{self.lose("drawing.import.pdf-unreadable")?;}
     else if at<body.len(){self.stage=Stage::Text{at,bytes};}
     else if bytes.len()>import_pdf::MAXIMUM_FILE_BYTES{self.lose("drawing.import.pdf-choose")?;}
     else{
      match build_pdf_natural_decode(bytes,reader_contract()){
       Err(error)=>self.lose(unread(error.to_string()))?,
       Ok(NaturalFileDecodeOwner::Controlled(reader))=>{self.reader=Some(reader);self.stage=Stage::Read;}
       Ok(NaturalFileDecodeOwner::Synchronous(bytes))=>match decode_pdf(&bytes){Ok(snapshot)=>self.map(snapshot,request.page())?,Err(error)=>self.lose(unread(error.to_string()))?},
      }
     }
     "pdf-open"
    }
    Stage::Read=>{
     let reader=self.reader.as_mut().ok_or_else(||invariant("PDF import lost its reader"))?;
     match reader.advance(cx){
      Ok(NaturalFileDecodeStep::Complete{snapshot,..})=>self.map(snapshot,request.page())?,
      Ok(NaturalFileDecodeStep::Yield|NaturalFileDecodeStep::Progress(_))=>self.stage=Stage::Read,
      Err(error)=>self.lose(unread(error.to_string()))?,
     }
     "pdf-read"
    }
    Stage::Page=>{
     cx.consume_fuel(1);
     match (self.batch.as_ref().and_then(|batch|batch.page_awaiting()),self.snapshot.clone()){
      (Some(page),Some(snapshot))=>match PdfPageMapping::new(snapshot,Some(page)){Ok(mapping)=>self.stage=Stage::Map(Box::new(mapping)),Err(refusal)=>self.lose_page(refusal.code())?},
      _=>self.retire(),
     }
     "pdf-page"
    }
    Stage::Name(mut pictures)=>{
     cx.consume_fuel(1);
     if pictures.1.turn(&mut pictures.2){let (result,naming,_)=*pictures;return Ok(inserted(input,result,naming));}
     self.stage=Stage::Name(pictures);
     "pdf-pictures"
    }
    Stage::Map(mut mapping)=>{
     let mut done=Ok(false);
     while matches!(done,Ok(false))&&!cx.should_yield(){done=mapping.advance(STEP_BUDGET);cx.consume_fuel(1);}
     match done{
      Ok(false)=>self.stage=Stage::Map(mapping),
      Err(refusal)=>self.lose_page(refusal.code())?,
      Ok(true)=>match mapping.finish(){
       Err(refusal)=>self.lose_page(refusal.code())?,
       Ok(program)=>self.stage=match self.batch.as_mut(){
        Some(batch)=>{batch.supply(program);Stage::Interpret}
        None=>Stage::Open(Box::new(PdfImportJob::new(program,&input.snapshot.id.to_string_owner(),PdfImportLimits::default()).map_err(refused)?)),
       },
      },
     }
     "pdf-page"
    }
    Stage::Interpret=>{
     let batch=self.batch.as_mut().ok_or_else(||invariant("PDF import lost its file list"))?;
     while batch.page_awaiting().is_none()&&batch.awaiting().is_none()&&!batch.done()&&!cx.should_yield(){batch.advance(STEP_BUDGET).map_err(refused)?;cx.consume_fuel(1);}
     if batch.page_awaiting().is_some(){self.stage=Stage::Page;}else if batch.awaiting().is_some()||batch.done(){self.retire();}else{self.stage=Stage::Interpret;}
     "pdf-layers"
    }
    Stage::Open(mut job)=>{
     while !cx.should_yield(){
      let done=job.advance(STEP_BUDGET).map_err(refused)?.done;
      cx.consume_fuel(1);
      if done{
       let (mut snapshot,report)=job.take().map_err(refused)?;
       if snapshot.schema.is_empty(){snapshot.schema=DRAWING_DOCUMENT_SCHEMA.into();}
       let mut effects=vec![semio_s_artifact_draw_drawing_editor_interaction::drawing_reset_document_effect(&snapshot)];
       effects.extend(notify(input,pdf_import_notice(&report).as_ref()));
       return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit{effects,..Default::default()}));
      }
     }
     self.stage=Stage::Open(job);
     "pdf-layers"
    }
    Stage::Release|Stage::Done=>return Err(invariant("PDF import is terminal")),
   };
   Ok(ArtifactCommandWorkStep::Progress{stage,preview:self.preview()})
  })();
  original.map_err(semio_framework_job::OriginalTurnFailure::from)
 }
 fn begin_close(&mut self){
  if self.closing{return;}
  if !matches!(self.stage,Stage::Release){self.retire();}
  self.closing=true;self.stage=Stage::Done;
  if let Some(mut batch)=self.batch.take(){batch.cancel();}
 }
 fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{self.release_reader(cx)}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.reader_demand(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.reader_demand(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.reader_demand(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.reader_demand(0)?.depth)}
 fn terminal_is_empty(&self)->bool{self.reader.is_none()}
 fn terminal_frame_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
pub struct DrawingPdfCommandJobFactory<A>{keys:Vec<semio_framework::ToolFactoryKey>,app:std::marker::PhantomData<fn()->A>}
impl<A> DrawingPdfCommandJobFactory<A>{pub fn new(controller:&str)->Self{Self{keys:DRAWING_PDF_TOOL_IDS.iter().map(|tool|semio_framework::ToolFactoryKey::new(controller,*tool)).collect(),app:std::marker::PhantomData}}}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>> semio_framework::ToolJobFactory for DrawingPdfCommandJobFactory<A> where A::Command: 'static {
 type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<A>;
 type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<A>;
 fn keys(&self)->&[semio_framework::ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{DRAWING_BOUNDED_PAYLOAD_SCHEMA}
 fn classification(&self)->semio_framework::InteractiveJobClassification{semio_framework::InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->semio_framework::ToolExecutionContract{semio_framework::ToolExecutionContract::resumable(DRAWING_PDF_RAW_BYTES,4096,PDF_WORK_UNITS,262144,7500,1,1)}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:DRAWING_PDF_RAW_BYTES,checkpoint_resume:false);
}
impl<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>> semio_plugin::ArtifactOwnedToolJobFactory for DrawingPdfCommandJobFactory<A> where A::Command: 'static {
 type Owner=A;
 const TOOL_IDS:&'static[&'static str]=DRAWING_PDF_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=DRAWING_PDF_PUBLICATION_CONTRACTS;
}
pub fn build<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>>(request:&mut Option<semio_plugin::ArtifactOwnedToolJobRequest<A>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut semio_plugin::__job::StepContext<'_>,command_id:fn(&A::Command)->&'static str,extract:PdfExtractor)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
 let original=request.as_ref().ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"original PDF import request is absent"))?;
 let tool=DRAWING_PDF_TOOL_IDS.iter().copied().find(|tool|*tool==original.tool_id).ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"not a PDF command"))?;
 let work=Work::new(extract,tool);
 if <Work as ArtifactCommandWork<A>>::extent(&work,&original.command,&original.snapshot,&original.interaction_state,Some(&original.context))!=Some(1){return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit,"PDF import exceeds its registered source capacity").into());}
 semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,command_id,DRAWING_PDF_RAW_BYTES,4096,false,move|_|work)
}
