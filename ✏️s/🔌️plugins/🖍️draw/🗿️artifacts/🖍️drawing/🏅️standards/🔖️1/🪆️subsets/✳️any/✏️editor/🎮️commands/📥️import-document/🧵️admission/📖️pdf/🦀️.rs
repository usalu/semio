//! 📖️ The PDF branch of `importDocument`: the chosen pages join the open drawing, one group each in one undoable edit, read in bounded turns. A file of several pages that a person picked or dropped asks in a dialog which of them: the host names the file it holds, so only that number and the page count travel.
use super::invariant;
use semio_plugin::ArtifactApp;
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_plugin::{NaturalFileDecodeCursor,NaturalFileDecodeOwner,NaturalFileDecodeStep,PluginLifecycleStep,ToolExecutionContract};
use semio_s_artifact_draw_drawing_read::ImportFormat;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::insert::insertion_parent;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::batch::{PdfBatch,PdfBatchLimits,PdfBatchPlacement,PdfBatchResult};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::program::PdfRefusal;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::pages::{parse_pages,PDF_PAGES_CHOSEN};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::stdio::PdfPageMapping;
use semio_s_artifact_draw_drawing_editor_commands::import_document::{opened_file_bytes,request_effect,ImportDocument,MAX_SOURCE_BYTES};
use semio_s_artifact_draw_drawing_editor_commands::import_document::additions::{add_layers,add_pictures};
use semio_s_artifact_draw_drawing_editor_commands::import_document::pictures::PictureNaming;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::{build_pdf_natural_decode,decode_pdf};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_s_artifact_draw_drawing_model::drawing_said;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN,DRAWING_INTERACTION_GRANULARITY};
use semio_framework::Fault;
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError};

/// 🗨️ The dialog that asks which pages of a PDF to import.
pub const PAGES_DIALOG:&str="importPdfPages";
/// 📣️ Said before the one turn that reads a damaged file and cannot be stopped.
const WHOLE_PREVIEW:&[u8]=br#"{"en":"Reading a damaged file","de":"Besch\u00e4digte Datei wird gelesen"}"#;
/// 🔤️ The characters of a data url that decide its format.
const HEAD_CHARS:usize=1_024;
fn base64_body(payload:&str)->Option<&str>{payload.strip_prefix("data:")?.split_once(";base64,").map(|(_,body)|body.trim())}
/// 🔎️ Whether the payload is a PDF, told from its name or its first bytes alone.
pub fn takes(input:&ImportDocument)->bool{
 if input.payload.is_empty(){return false;}
 let head=match base64_body(&input.payload){
  Some(body)=>base64_codec::base64_standard_decode(&body.as_bytes()[..body.len().min(HEAD_CHARS)&!3]).unwrap_or_default(),
  None=>input.payload.as_bytes()[..input.payload.len().min(HEAD_CHARS)].to_vec(),
 };
 ImportFormat::of(input.name.as_deref().unwrap_or(""),&head)==ImportFormat::Pdf
}
const STEP_BUDGET:usize=64;
const BASE64_STEP_CHARS:usize=65_536;
/// 🧱️ Most estimated bytes one creation carries; a larger page travels as its shell and children within the same step.
const CREATION_BYTES:usize=131_072;
/// 🧠️ Most live bytes the reader may retain for one admitted file.
const MAXIMUM_READER_OUTPUT_BYTES:usize=268_435_456;
fn refused(refusal:PdfRefusal)->Fault{Fault::from(refusal.code())}
/// 🚫️ The reader's own reason as an import refusal: a wrong password and a security handler it cannot open both mean the file is protected.
fn unread(message:String)->&'static str{
 if ["secret-rejected","encrypt","security"].iter().any(|word|message.contains(word)){"drawing.import.pdf-encrypted"}else{"drawing.import.pdf-unreadable"}
}
/// 🩹️ Whether the stepped reader hands a damaged or unusual file over to the whole-file reader.
fn needs_whole(message:&str)->bool{message.contains("reference reader")||message.contains("reference decoding")}
fn reader_contract()->ToolExecutionContract{ToolExecutionContract::bounded_first_step(MAX_SOURCE_BYTES,4_096,1,MAXIMUM_READER_OUTPUT_BYTES,7_500)}
/// 🪪️ A layer and asset prefix no other operation mints.
fn fresh_root(operation:&semio_plugin::AppOperationContext)->String{
 let mut hash=semio_framework_hash::Sha256::new();
 hash.update(b"semio.draw.pdf-insert/v1");hash.update(&operation.canonical_base_revision);hash.update(&operation.app_instance_id.to_be_bytes());hash.update(&operation.operation_id.to_be_bytes());hash.update(&operation.generation.to_be_bytes());hash.update(operation.authoring_seed.as_bytes());
 hash.finalize().iter().take(12).fold("pdf-".to_owned(),|mut text,byte|{use std::fmt::Write;let _=write!(text,"{byte:02x}");text})
}
enum Stage{Start,Text{at:usize,bytes:Vec<u8>},Read,Whole,Ask(usize),Page,Map(Box<PdfPageMapping>),Interpret,Release,Finish,Name(Box<(PdfBatchResult,PictureNaming,std::collections::BTreeSet<String>)>),Done}
/// 🧵️ The working state of one PDF import.
pub struct PdfInsert{stage:Stage,batch:Option<Box<PdfBatch>>,reader:Option<Box<dyn NaturalFileDecodeCursor<PdfSnapshot>>>,snapshot:Option<std::sync::Arc<PdfSnapshot>>,next:Option<Stage>,held:bool}
impl Default for PdfInsert{fn default()->Self{Self{stage:Stage::Start,batch:None,reader:None,snapshot:None,next:None,held:false}}}
impl PdfInsert{
 fn batch(&mut self)->Result<&mut PdfBatch,Fault>{self.batch.as_deref_mut().ok_or_else(||invariant("PDF import lost its pages"))}
 /// 🚫️ A file that cannot be read adds nothing and is named in the notice.
 fn lose(&mut self,code:&'static str)->Result<(),Fault>{
  self.batch()?.fail(code);
  self.retire();
  Ok(())
 }
 /// 🚫️ A page that cannot be mapped is left out.
 fn lose_page(&mut self,code:&'static str)->Result<(),Fault>{
  self.batch()?.fail_page(code);
  self.stage=Stage::Page;
  Ok(())
 }
 /// ♻️ Starts closing the reader of the file, once; the release turns follow.
 fn retire(&mut self){
  if let Some(reader)=self.reader.as_mut(){reader.begin_close();}
  self.snapshot=None;
  self.stage=Stage::Release;
 }
 /// ☑️ Takes the chosen pages, or closes the reader to ask which pages: a person's file of several pages with none named.
 fn choose(&mut self,snapshot:PdfSnapshot,pages:Option<&str>)->Result<(),Fault>{
  let count=snapshot.pages.len();
  if self.held&&count>1&&pages.is_none(){
   self.next=Some(Stage::Ask(count));
   self.retire();
   return Ok(());
  }
  self.batch()?.choose(count);
  self.snapshot=Some(std::sync::Arc::new(snapshot));
  self.stage=Stage::Page;
  Ok(())
 }
 pub fn step<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>>(&mut self,command:&ImportDocument,input:&ArtifactCommandInputs<'_,A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{
  if matches!(self.stage,Stage::Release){
   self.release_reader(cx)?;
   let preview=if matches!(self.next,Some(Stage::Whole)){WHOLE_PREVIEW}else{b""};
   if self.reader.is_none(){self.stage=self.next.take().unwrap_or(Stage::Finish);}
   return Ok(ArtifactCommandWorkStep::Progress{stage:"pdf-release",preview});
  }
  let original:Result<_,Fault>=(||{
   if matches!(self.stage,Stage::Done)||cx.is_cancelled(){return Err(invariant("PDF import cancelled or terminal"));}
   let stage=match std::mem::replace(&mut self.stage,Stage::Done){
    Stage::Start=>{
     cx.consume_fuel(1);
     self.held=command.held_file.is_some();
     let selected=input.interaction.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.iter().map(ToString::to_string).collect::<Vec<_>>()).unwrap_or_default();
     let parent=insertion_parent(input.snapshot,command.parent_id.as_deref(),&selected);
     let index=command.insert_index.filter(|_|command.parent_id.is_none()||parent.is_some()).or_else(||parent.is_none().then_some(input.snapshot.layers.len()));
     let placement=PdfBatchPlacement{document:input.snapshot.id.to_string_owner(),root:fresh_root(input.operation),parent,index,centre:command.x.zip(command.y).map(|(x,y)|[x,y])};
     self.batch=Some(Box::new(PdfBatch::new(vec![command.name.clone()],command.pages.clone(),placement,PdfBatchLimits::default(),CREATION_BYTES).map_err(Fault::from)?));
     let length=match base64_body(&command.payload){
      Some(body)=>(body.len()/4*3).saturating_sub(body.bytes().rev().take(2).filter(|byte|*byte==b'=').count()),
      None=>command.payload.len(),
     };
     self.stage=if self.batch()?.admit_bytes(length,MAX_SOURCE_BYTES){Stage::Text{at:0,bytes:Vec::new()}}else{Stage::Finish};
     "pdf-open"
    }
    Stage::Text{mut at,mut bytes}=>{
     let mut broken=false;
     let end=match base64_body(&command.payload){
      Some(body)=>{
       let body=body.as_bytes();
       while at<body.len()&&!broken&&!cx.should_yield(){
        let next=body.len().min(at+BASE64_STEP_CHARS);
        match base64_codec::base64_standard_decode(&body[at..next]){Ok(decoded)=>bytes.extend(decoded),Err(_)=>broken=true}
        at=next;
        cx.consume_fuel(1);
       }
       at>=body.len()
      }
      None=>{
       cx.consume_fuel(1);
       match opened_file_bytes(&command.payload){Ok(read)=>bytes=read,Err(_)=>broken=true}
       true
      }
     };
     if broken{self.lose("drawing.import.pdf-unreadable")?;}
     else if !end{self.stage=Stage::Text{at,bytes};}
     else{
      match build_pdf_natural_decode(bytes,reader_contract()){
       Err(error)=>self.lose(unread(error.to_string()))?,
       Ok(NaturalFileDecodeOwner::Controlled(reader))=>{self.reader=Some(reader);self.stage=Stage::Read;}
       Ok(NaturalFileDecodeOwner::Synchronous(bytes))=>match decode_pdf(&bytes){Ok(snapshot)=>self.choose(snapshot,command.pages.as_deref())?,Err(error)=>self.lose(unread(error.to_string()))?},
      }
     }
     "pdf-open"
    }
    Stage::Read=>{
     let reader=self.reader.as_mut().ok_or_else(||invariant("PDF import lost its reader"))?;
     match reader.advance(cx){
      Ok(NaturalFileDecodeStep::Complete{snapshot,..})=>self.choose(snapshot,command.pages.as_deref())?,
      Ok(NaturalFileDecodeStep::Yield|NaturalFileDecodeStep::Progress(_))=>self.stage=Stage::Read,
      Err(error)=>{
       let message=error.to_string();
       if needs_whole(&message){self.next=Some(Stage::Whole);self.retire();}else{self.lose(unread(message))?;}
      }
     }
     "pdf-read"
    }
    Stage::Whole=>{
     cx.consume_fuel(1);
     match opened_file_bytes(&command.payload){
      Err(_)=>self.lose("drawing.import.pdf-unreadable")?,
      Ok(bytes)=>match decode_pdf(&bytes){Ok(snapshot)=>self.choose(snapshot,command.pages.as_deref())?,Err(error)=>self.lose(unread(error.to_string()))?},
     }
     "pdf-read"
    }
    Stage::Ask(count)=>{
     cx.consume_fuel(1);
     let mut emit=semio_plugin::Emit::default();
     emit.effects.push(ask_pages(command,count));
     return Ok(ArtifactCommandWorkStep::Complete(emit));
    }
    Stage::Page=>{
     cx.consume_fuel(1);
     let page=self.batch()?.page_awaiting();
     match (page,self.snapshot.clone()){
      (Some(page),Some(snapshot))=>match PdfPageMapping::new(snapshot,Some(page)){Ok(mapping)=>self.stage=Stage::Map(Box::new(mapping)),Err(refusal)=>self.lose_page(refusal.code())?},
      _=>self.retire(),
     }
     "pdf-page"
    }
    Stage::Map(mut mapping)=>{
     let mut done=Ok(false);
     while matches!(done,Ok(false))&&!cx.should_yield(){done=mapping.advance(STEP_BUDGET);cx.consume_fuel(1);}
     match done{
      Ok(false)=>self.stage=Stage::Map(mapping),
      Err(refusal)=>self.lose_page(refusal.code())?,
      Ok(true)=>match mapping.finish(){
       Err(refusal)=>self.lose_page(refusal.code())?,
       Ok(program)=>{self.batch()?.supply(program);self.stage=Stage::Interpret;}
      },
     }
     "pdf-page"
    }
    Stage::Interpret=>{
     let batch=self.batch()?;
     while batch.page_awaiting().is_none()&&batch.awaiting().is_none()&&!batch.done()&&!cx.should_yield(){batch.advance(STEP_BUDGET).map_err(refused)?;cx.consume_fuel(1);}
     if batch.page_awaiting().is_some(){self.stage=Stage::Page;}else if batch.done(){self.retire();}else{self.stage=Stage::Interpret;}
     "pdf-layers"
    }
    Stage::Finish=>{
     cx.consume_fuel(1);
     let mut result=self.batch()?.take().map_err(refused)?;
     let naming=PictureNaming::new(fresh_root(input.operation),std::mem::take(&mut result.assets));
     self.stage=Stage::Name(Box::new((result,naming,Default::default())));
     "pdf-pictures"
    }
    Stage::Name(mut pictures)=>{
     cx.consume_fuel(1);
     if pictures.1.turn(&mut pictures.2){let (result,naming,_)=*pictures;let step=inserted(input,result,naming);if let ArtifactCommandWorkStep::Complete(emit)=&step{semio_s_artifact_draw_drawing_mutations::admit_growth(input.snapshot,&emit.artifact_mutations).map_err(semio_framework_job::OriginalTurnFailure::from)?;}return Ok(step);}
     self.stage=Stage::Name(pictures);
     "pdf-pictures"
    }
    Stage::Release|Stage::Done=>return Err(invariant("PDF import is terminal")),
   };
   Ok(ArtifactCommandWorkStep::Progress{stage,preview:b""})
  })();
  original.map_err(semio_framework_job::OriginalTurnFailure::from)
 }
 /// ✋️ Drops the pages and starts closing the reader; nothing is published.
 pub fn begin_close(&mut self){
  if !matches!(self.stage,Stage::Release|Stage::Done){self.retire();}
  self.stage=Stage::Done;
  if let Some(mut batch)=self.batch.take(){batch.cancel();}
 }
 fn reader_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let Some(reader)=self.reader.as_ref() else{return Ok(Default::default());};
  if let Some(demand)=reader.original_close_demand(){return Ok(demand);}
  if reader.terminal_is_empty(){return Ok(RetirementDemand{release_bytes:size_of_val(&**reader),depth:1,..Default::default()});}
  reader.retirement_demands(body)
 }
 /// ♻️ One retirement turn of the reader and the file bytes it holds.
 pub fn release_reader(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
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
 pub fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.reader_demand(0)?.copy_bytes)}
 pub fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.reader_demand(body)?.capacity_bytes)}
 pub fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.reader_demand(0)?.release_bytes)}
 pub fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.reader_demand(0)?.depth)}
 pub fn terminal_is_empty(&self)->bool{self.reader.is_none()}
}
/// 🗨️ Opens the page dialog over the held file; submitting it runs `importDocument` again with the typed pages.
fn ask_pages(command:&ImportDocument,count:usize)->semio_plugin::Effect{
 use semio_framework_value::ToValue;
 let every=if count<=PDF_PAGES_CHOSEN{"all".to_string()}else{format!("1-{PDF_PAGES_CHOSEN}")};
 let mut args=vec![("pageCount".to_string(),count.to_value()),("pages".to_string(),command.pages.clone().unwrap_or(every).to_value())];
 if let Some(value)=command.held_file{args.push(("heldFile".to_string(),value.to_value()));}
 if let Some(value)=&command.parent_id{args.push(("parentId".to_string(),value.to_value()));}
 if let Some(value)=command.insert_index{args.push(("insertIndex".to_string(),value.to_value()));}
 if let Some(value)=command.x{args.push(("x".to_string(),value.to_value()));}
 if let Some(value)=command.y{args.push(("y".to_string(),value.to_value()));}
 semio_plugin::Effect::OpenDialog{req:semio_plugin::RequestId(0x5044_4650),dialog_id:PAGES_DIALOG.into(),args:Some(semio_framework_value::DslValue::object(args))}
}
/// 📨️ The answer to a dispatch without content: the file request. A submitted page dialog is checked against its page count first; an entry that cannot be read is said and asked again, the file still held.
pub fn answer(command:&ImportDocument,view:Option<(semio_ui_locale::Locale,semio_ui_locale::Terminology)>)->semio_plugin::Emit<DrawingMutation,semio_plugin::NoConfigMutation>{
 if let (Some(_),Some(pages),Some(count))=(command.held_file,command.pages.as_deref(),command.page_count){
  if let Err(refusal)=parse_pages(pages,count){
   let mut emit=semio_plugin::Emit::effect(semio_plugin::Effect::Notify{message:drawing_said(view,&refusal.label())});
   emit.effects.push(ask_pages(command,count));
   return emit;
  }
 }
 semio_plugin::Emit::effect(request_effect(command))
}
/// 📦️ Every accepted page as the command's one emission: each distinct picture once, the inserted groups selected.
fn inserted<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>>(input:&ArtifactCommandInputs<'_,A>,result:PdfBatchResult,naming:PictureNaming)->ArtifactCommandWorkStep<A>{
 let mut emit=semio_plugin::Emit::default();
 let view=input.context.and_then(|context|context.view_state.as_ref()).map(|view|(view.locale,view.terminology));
 emit.effects.extend(result.notice.as_ref().map(|label|semio_plugin::Effect::Notify{message:drawing_said(view,label)}));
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
