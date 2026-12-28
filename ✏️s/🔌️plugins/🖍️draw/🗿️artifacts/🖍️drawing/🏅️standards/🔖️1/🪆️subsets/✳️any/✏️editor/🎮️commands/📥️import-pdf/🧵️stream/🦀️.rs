//! 🧵️ `importPdf` over the paged natural-file route: the chosen pages of a single file, else the first page of each, one group each and all of them one edit.
use semio_plugin::{BatchFile,BatchFileFailure,BatchFileOutput,BatchFilePiece,BatchLimits,BatchNaturalFileStream,BatchReport,DslValue,FileActionSource,FileActionSpec,MediaError,NaturalFileDecodeCursor,NaturalFileDecodeOwner,NaturalFileDecodeStep,NaturalFileNotice,NaturalFileStream,PluginLifecycleStep,ToolExecutionContract};
use semio_framework::Severity;
use semio_framework_job::{InteractiveJobCloseStep,StepContext};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::{PdfImportJob,PdfImportLimits};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::batch::{PDF_BATCH_BYTES,PDF_BATCH_FILES};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::insert::{insertion_parent,plan_pdf_insert,PdfPlacement};
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::program::PdfRefusal;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::stdio::PdfPageMapping;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::pdf::v1_7::any::document::pages::{chosen_pages,page_grid};
use semio_s_artifact_draw_drawing_editor_commands::import_pdf::additions::{add_layers,add_pictures};
use semio_s_artifact_draw_drawing_editor_commands::import_pdf::pictures::PictureNaming;
use semio_s_artifact_draw_drawing_editor_tool::edit_limits::fits;
use protocol::OpBinary;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::{build_pdf_natural_decode,decode_pdf};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN,DRAWING_INTERACTION_GRANULARITY};

pub const ACTION:&str="importPdf";
pub const MAXIMUM_FILE_BYTES:u64=16_777_216;
/// 📎️ The declaration of the paged route; its bound is the total of one gesture.
pub const FILE_ACTION:FileActionSpec=FileActionSpec{action:ACTION,accept:".pdf",media_type:"application/pdf",maximum_bytes:PDF_BATCH_BYTES as u32};
const STEP_BUDGET:usize=64;
const CREATION_BYTES:usize=131_072;
const MAXIMUM_READER_OUTPUT_BYTES:usize=268_435_456;
/// 🧱️ The page group and its clip path, which every accepted file adds to what its page holds.
const WRAPPER_LAYERS:usize=2;

/// ⚖️ What the files of one gesture have used together, and what their notice needs; a file that fails gives its share back.
#[derive(Clone,Debug)]
struct Budget{used:PdfImportLimits,approximated:u64,left_out:u64,failed_pages:Vec<u64>,pictures:std::collections::BTreeSet<String>,lengths:Vec<usize>}
impl Default for Budget{
 fn default()->Self{Self{used:PdfImportLimits{operators:0,layers:0,segments:0,form_depth:0,image_pixels:0},approximated:0,left_out:0,failed_pages:Vec::new(),pictures:Default::default(),lengths:Vec::new()}}
}

/// 📍️ Where the pages go, as it was when the import began.
#[derive(Clone)]
struct Target{document:String,root:String,parent:Option<String>,index:Option<usize>,centre:Option<[f64;2]>,pages:Option<String>,total:PdfImportLimits,shared:bool}

fn failure(code:&str)->BatchFileFailure{BatchFileFailure::new(code)}
fn refused(refusal:PdfRefusal,budget:&Budget)->BatchFileFailure{
 let shared=matches!(refusal,PdfRefusal::TooManyOperators|PdfRefusal::TooManyLayers|PdfRefusal::TooManySegments)&&budget.used.layers>0;
 failure(if shared{"drawing.import.pdf-list-limit"}else{refusal.code()})
}
fn unread(message:String)->BatchFileFailure{
 failure(if message.contains("secret-rejected")||message.contains("encrypt"){"drawing.import.pdf-encrypted"}else if message.contains("reference reader")||message.contains("reference decoding"){"drawing.import.pdf-structure"}else{"drawing.import.pdf-unreadable"})
}
fn reader_contract()->ToolExecutionContract{ToolExecutionContract::bounded_first_step(MAXIMUM_FILE_BYTES as usize,4_096,1,MAXIMUM_READER_OUTPUT_BYTES,7_500)}

/// 📦️ The placed pages of one file while their pictures are named.
struct Planned{layers:Vec<(Option<String>,Option<usize>,DrawingLayerNode)>,naming:PictureNaming,select:Vec<String>}
enum Stage{Collect(Vec<u8>),Read,Map(Box<PdfPageMapping>),Interpret(Box<PdfImportJob>),Name(Box<Planned>),Weigh(BatchFileOutput<DrawingMutation>,usize),Release(Result<BatchFileOutput<DrawingMutation>,BatchFileFailure>),Done}

/// 📄️ One PDF of the gesture: collected, read by the bounded reader, then each chosen page mapped and interpreted, all of them placed and their pictures named.
struct PdfFile{target:Target,index:usize,accepted:usize,files:usize,stage:Stage,reader:Option<Box<dyn NaturalFileDecodeCursor<PdfSnapshot>>>,snapshot:Option<std::sync::Arc<PdfSnapshot>>,queue:std::collections::VecDeque<usize>,chosen:usize,held:Vec<(String,DrawingSnapshot)>,lost:Vec<(usize,BatchFileFailure)>,beyond:u64}

impl PdfFile{
 fn map(&mut self,snapshot:PdfSnapshot,budget:&mut Budget)->Stage{
  match chosen_pages(self.target.pages.as_deref(),snapshot.pages.len(),self.files){
   Ok(pages)=>{
    self.chosen=pages.len();
    if self.files>1||self.target.pages.is_none(){self.beyond=snapshot.pages.len().saturating_sub(self.chosen) as u64;}
    self.queue=pages.into();
    self.snapshot=Some(std::sync::Arc::new(snapshot));
    self.next_page(budget)
   }
   Err(refusal)=>Stage::Release(Err(failure(refusal.code()))),
  }
 }
 fn open(&mut self,bytes:Vec<u8>,budget:&mut Budget)->Stage{
  match build_pdf_natural_decode(bytes,reader_contract()){
   Err(error)=>Stage::Release(Err(unread(error.to_string()))),
   Ok(NaturalFileDecodeOwner::Controlled(reader))=>{self.reader=Some(reader);Stage::Read}
   Ok(NaturalFileDecodeOwner::Synchronous(bytes))=>match decode_pdf(&bytes){Ok(snapshot)=>self.map(snapshot,budget),Err(error)=>Stage::Release(Err(unread(error.to_string())))},
  }
 }
 fn next_page(&mut self,budget:&mut Budget)->Stage{
  let (Some(&page),Some(snapshot))=(self.queue.front(),self.snapshot.clone()) else{return self.place(budget);};
  match PdfPageMapping::new(snapshot,Some(page)){
   Ok(mapping)=>Stage::Map(Box::new(mapping)),
   Err(refusal)=>self.lose(refusal,budget),
  }
 }
 /// 🚫️ A single chosen page that fails is the file; each of several is noted and the others go on.
 fn lose(&mut self,refusal:PdfRefusal,budget:&mut Budget)->Stage{
  let page=self.queue.pop_front().unwrap_or(1);
  if self.chosen<2{return Stage::Release(Err(refused(refusal,budget)));}
  self.lost.push((page,refused(refusal,budget)));
  self.next_page(budget)
 }
 fn root(&self)->String{
  match self.queue.front(){
   Some(page) if self.chosen>1=>format!("{}-{}-{page}",self.target.root,self.index),
   _=>format!("{}-{}",self.target.root,self.index),
  }
 }
 fn interpret(&mut self,program_mapping:Box<PdfPageMapping>,budget:&mut Budget)->Stage{
  let total=self.target.total;
  let used=budget.used;
  let left=PdfImportLimits{operators:total.operators.saturating_sub(used.operators),layers:total.layers.saturating_sub(used.layers+WRAPPER_LAYERS),segments:total.segments.saturating_sub(used.segments),form_depth:total.form_depth,image_pixels:total.image_pixels.saturating_sub(used.image_pixels)};
  let root=self.root();
  let job=program_mapping.finish().and_then(|program|PdfImportJob::rooted(program,&self.target.document,&root,left));
  match job{Ok(job)=>Stage::Interpret(Box::new(job)),Err(refusal)=>self.lose(refusal,budget)}
 }
 fn hold(&mut self,mut job:Box<PdfImportJob>,budget:&mut Budget)->Stage{
  let usage=job.usage();
  let (document,report)=match job.take(){Ok(taken)=>taken,Err(refusal)=>return self.lose(refusal,budget)};
  budget.used.operators+=usage.operators;
  budget.used.layers+=usage.layers+WRAPPER_LAYERS;
  budget.used.segments+=usage.segments;
  budget.used.image_pixels+=usage.image_pixels;
  budget.approximated+=report.dropped.values().map(|count|*count as u64).sum::<u64>();
  let root=self.root();
  self.held.push((root,document));
  self.queue.pop_front();
  self.next_page(budget)
 }
 /// 📌️ Places the accepted pages: several chosen ones side by side, else cascaded by file.
 fn place(&mut self,budget:&mut Budget)->Stage{
  let held=std::mem::take(&mut self.held);
  let lost=std::mem::take(&mut self.lost);
  if held.is_empty(){return Stage::Release(Err(lost.into_iter().next().map_or_else(||failure("drawing.internal.invariant"),|(_,failed)|failed)));}
  budget.failed_pages.extend(lost.into_iter().map(|(page,_)|page as u64));
  budget.left_out+=self.beyond;
  let sizes=held.iter().map(|(_,page)|page.artboard.as_ref().map_or([0.0,0.0],|board|[board.width,board.height])).collect::<Vec<_>>();
  let corners=(self.chosen>1).then(||page_grid(&sizes,self.target.centre));
  let (mut layers,mut assets,mut select)=(Vec::new(),Vec::new(),Vec::new());
  for (at,(root,document)) in held.into_iter().enumerate(){
   let (centre,step)=match &corners{
    Some(corners)=>(Some([corners[at][0]+sizes[at][0]/2.0,corners[at][1]+sizes[at][1]/2.0]),0),
    None=>(self.target.centre,self.accepted),
   };
   let placement=PdfPlacement{parent:self.target.parent.clone(),index:self.target.index.map(|index|index+self.accepted+at),centre,step};
   let insert=plan_pdf_insert(document,&root,&placement,CREATION_BYTES);
   layers.extend(insert.layers);
   assets.extend(insert.assets);
   select.push(insert.selected);
  }
  Stage::Name(Box::new(Planned{layers,naming:PictureNaming::new(self.target.root.clone(),assets),select}))
 }
 /// 🪪️ One naming turn; with the last one the file's mutations are complete.
 fn name(&mut self,mut planned:Box<Planned>,budget:&mut Budget)->Stage{
  if !planned.naming.turn(&mut budget.pictures){return Stage::Name(planned);}
  let Planned{mut layers,naming,select}=*planned;
  for (_,_,layer) in &mut layers{naming.rename(layer);}
  let mutations=add_pictures(naming.into_assets()).chain(add_layers(layers)).collect();
  let output=BatchFileOutput{mutations,select};
  if self.target.shared{Stage::Weigh(output,0)}else{Stage::Release(Ok(output))}
 }
 /// ⚖️ Weighs one operation per turn as the shared drawing will carry it; a file that makes the edit too large is left out before anything is published.
 fn weigh(&mut self,output:BatchFileOutput<DrawingMutation>,at:usize,budget:&mut Budget)->Stage{
  let Some(mutation)=output.mutations.get(at) else{
   return Stage::Release(if fits(budget.lengths.iter().copied()){Ok(output)}else{Err(failure("drawing.import.pdf-shared-limit"))});
  };
  match mutation.encode_op(){
   Ok(encoded)=>{budget.lengths.push(encoded.len());Stage::Weigh(output,at+1)}
   Err(_)=>Stage::Release(Err(failure("drawing.internal.invariant"))),
  }
 }
 /// ♻️ One retirement turn of the reader and the file bytes it holds; true once it is gone.
 fn release(&mut self,context:&mut StepContext<'_>)->Result<bool,BatchFileFailure>{
  let Some(reader)=self.reader.as_mut() else{return Ok(true);};
  let lost=|_|failure("drawing.internal.invariant");
  reader.begin_close();
  if reader.original_close_demand().is_some(){
   reader.close_original_step(context).map_err(|_|failure("drawing.internal.invariant"))?;
   return Ok(false);
  }
  let demand=if reader.terminal_is_empty(){RetirementDemand{release_bytes:size_of_val(&**reader),depth:1,..Default::default()}}else{reader.retirement_demands(context.retained_grant().maximum_copy_bytes).map_err(lost)?};
  let slot=&mut self.reader;
  let _:InteractiveJobCloseStep=semio_framework_job::close_original_retained_effect_step(context,demand,|effect|->Result<RetainedCloneStep,ValueError>{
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
  }).map_err(|_|failure("drawing.internal.invariant"))?;
  Ok(self.reader.is_none())
 }
}

impl BatchFile<DrawingMutation,Budget> for PdfFile{
 fn push(&mut self,piece:BatchFilePiece<'_>,_budget:&mut Budget)->Result<(),BatchFileFailure>{
  let Stage::Collect(bytes)=&mut self.stage else{return Err(failure("drawing.import.pdf-unreadable"));};
  bytes.extend_from_slice(piece.bytes);
  Ok(())
 }
 fn finish(&mut self,budget:&mut Budget,context:&mut StepContext<'_>)->Result<Option<BatchFileOutput<DrawingMutation>>,BatchFileFailure>{
  self.stage=match std::mem::replace(&mut self.stage,Stage::Done){
   Stage::Collect(bytes)=>{context.consume_fuel(1);self.open(bytes,budget)}
   Stage::Read=>match self.reader.as_mut().map(|reader|reader.advance(context)){
    Some(Ok(NaturalFileDecodeStep::Complete{snapshot,..}))=>self.map(snapshot,budget),
    Some(Ok(NaturalFileDecodeStep::Yield|NaturalFileDecodeStep::Progress(_)))=>Stage::Read,
    Some(Err(error))=>Stage::Release(Err(unread(error.to_string()))),
    None=>Stage::Release(Err(failure("drawing.internal.invariant"))),
   },
   Stage::Map(mut mapping)=>{
    let mut done;
    loop{
     done=mapping.advance(STEP_BUDGET);
     context.consume_fuel(1);
     if !matches!(done,Ok(false))||context.should_yield(){break;}
    }
    match done{Ok(false)=>Stage::Map(mapping),Ok(true)=>self.interpret(mapping,budget),Err(refusal)=>self.lose(refusal,budget)}
   }
   Stage::Interpret(mut job)=>{
    let mut done;
    loop{
     done=job.advance(STEP_BUDGET).map(|progress|progress.done);
     context.consume_fuel(1);
     if !matches!(done,Ok(false))||context.should_yield(){break;}
    }
    match done{Ok(false)=>Stage::Interpret(job),Ok(true)=>self.hold(job,budget),Err(refusal)=>self.lose(refusal,budget)}
   }
   Stage::Name(planned)=>{context.consume_fuel(1);self.name(planned,budget)}
   Stage::Weigh(output,at)=>{context.consume_fuel(1);self.weigh(output,at,budget)}
   Stage::Release(outcome)=>{
    self.snapshot=None;
    if self.release(context)?{return outcome.map(Some);}
    Stage::Release(outcome)
   }
   Stage::Done=>return Err(failure("drawing.internal.invariant")),
  };
  Ok(None)
 }
 fn left_out(&mut self,budget:&mut Budget){budget.left_out+=self.beyond;}
 fn begin_close(&mut self){
  self.stage=Stage::Done;
  if let Some(reader)=self.reader.as_mut(){reader.begin_close();}
 }
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<PluginLifecycleStep,ValueError>{
  let Some(reader)=self.reader.as_mut() else{return Ok(PluginLifecycleStep::Complete(Default::default()));};
  if reader.terminal_is_empty(){
   let released_bytes=size_of_val(&**reader);
   self.reader=None;
   effect.performed(1)?;
   return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes,..Default::default()}));
  }
  Ok(match reader.close_chained(effect)?{PluginLifecycleStep::Complete(progress)=>PluginLifecycleStep::Progress(progress),step=>step})
 }
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let Some(reader)=self.reader.as_ref() else{return Ok(Default::default());};
  if reader.terminal_is_empty(){return Ok(RetirementDemand{release_bytes:size_of_val(&**reader),depth:1,..Default::default()});}
  reader.retirement_demands(body)
 }
 fn is_closed(&self)->bool{self.reader.is_none()}
}

/// 🔢️ Pages as a person writes them: neighbours joined, `3, 5-7`.
fn page_list(pages:&[u64])->String{
 let mut sorted=pages.to_vec();
 sorted.sort_unstable();
 sorted.chunk_by(|left,right|left+1==*right).map(|run|match run{[page]=>page.to_string(),_=>format!("{}-{}",run[0],run[run.len()-1])}).collect::<Vec<_>>().join(", ")
}
fn remark(code:&str,severity:Severity,value:Option<(&str,String)>)->NaturalFileNotice{
 let notice=NaturalFileNotice::new(&format!("drawing.import.{code}"),severity);
 match value{Some((name,value))=>notice.with(name,&value),None=>notice}
}
/// 📣️ Everything left out or changed that the list of failed files does not say: pages that failed, pages not chosen, what was approximated.
fn remarks(budget:&Budget,report:&BatchReport)->Vec<NaturalFileNotice>{
 let mut remarks=Vec::new();
 let pages=page_list(&budget.failed_pages);
 match budget.failed_pages.len(){
  0=>{}
  count if pages.len()>NaturalFileNotice::MAXIMUM_VALUE_BYTES=>remarks.push(NaturalFileNotice::new("drawing.import.pdf-many-pages-failed",Severity::Warning).with("failed",&count.to_string()).with("page",&budget.failed_pages[0].to_string())),
  1=>remarks.push(remark("pdf-page-failed",Severity::Warning,Some(("pages",pages)))),
  _=>remarks.push(remark("pdf-pages-failed",Severity::Warning,Some(("pages",pages)))),
 }
 let group=if report.files>1{"files-"}else if report.accepted==0{"other-"}else{""};
 match budget.left_out{
  0=>{}
  1=>remarks.push(remark(&format!("pdf-{group}page-left-out"),Severity::Info,None)),
  count=>remarks.push(remark(&format!("pdf-{group}pages-left-out"),Severity::Info,Some(("leftOut",count.to_string())))),
 }
 match budget.approximated{
  0=>{}
  1=>remarks.push(remark("pdf-item-approximated",Severity::Warning,None)),
  count=>remarks.push(remark("pdf-approximated",Severity::Warning,Some(("items",count.to_string())))),
 }
 remarks
}

/// 🫴️ The reader of the files of one `importPdf`: `files` lists them, `x`, `y`, `parentId`, `insertIndex` and `pages` are optional.
pub fn stream(args:Option<&DslValue>,snapshot:&DrawingSnapshot,source:&FileActionSource<'_>)->Result<Box<dyn NaturalFileStream<Vec<DrawingMutation>>>,MediaError>{
 let limits=BatchLimits{count:PDF_BATCH_FILES,file_bytes:MAXIMUM_FILE_BYTES,total_bytes:PDF_BATCH_BYTES as u64};
 Ok(Box::new(batch(args,snapshot,source,limits,PdfImportLimits::default(),Budget::default())?))
}
fn batch(args:Option<&DslValue>,snapshot:&DrawingSnapshot,source:&FileActionSource<'_>,limits:BatchLimits,total:PdfImportLimits,budget:Budget)->Result<BatchNaturalFileStream<DrawingMutation,Budget>,MediaError>{
 let text=|key:&str|args.and_then(|args|args.get(key)).and_then(DslValue::as_str);
 let number=|key:&str|args.and_then(|args|args.get(key)).and_then(DslValue::as_f64).filter(|value|value.is_finite());
 let count=|key:&str|args.and_then(|args|args.get(key)).and_then(DslValue::as_u64).and_then(|value|usize::try_from(value).ok());
 let selected=source.selection.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.iter().map(ToString::to_string).collect::<Vec<_>>()).unwrap_or_default();
 let usable=|ids:&[String]|insertion_parent(snapshot,None,ids);
 let parent=match text("parentId"){Some(named)=>usable(&[named.to_owned()]),None=>usable(&selected)};
 let index=count("insertIndex").filter(|_|text("parentId").is_none()||parent.is_some()).map(|index|if parent.is_none(){index.min(snapshot.layers.len())}else{index}).or_else(||parent.is_none().then_some(snapshot.layers.len()));
 let mut hash=semio_framework_hash::Sha256::new();
 hash.update(b"semio.draw.pdf-insert/v1");hash.update(source.seed.as_bytes());
 let root=hash.finalize().iter().take(12).fold("pdf-".to_owned(),|mut text,byte|{use std::fmt::Write;let _=write!(text,"{byte:02x}");text});
 let target=Target{document:snapshot.id.to_string_owner(),root,parent,index,centre:number("x").zip(number("y")).map(|(x,y)|[x,y]),pages:text("pages").filter(|pages|!pages.trim().is_empty()).map(str::to_owned),total,shared:source.shared};
 let stream=BatchNaturalFileStream::new(args,source.byte_length,limits,budget,move|place,_budget:&mut Budget|{
  Ok(Box::new(PdfFile{target:target.clone(),index:place.index,accepted:place.accepted,files:place.count,stage:Stage::Collect(Vec::with_capacity(place.byte_length as usize)),reader:None,snapshot:None,queue:Default::default(),chosen:0,held:Vec::new(),lost:Vec::new(),beyond:0}) as Box<dyn BatchFile<DrawingMutation,Budget>>)
 })?.selecting(DRAWING_INTERACTION_DOMAIN,DRAWING_INTERACTION_GRANULARITY).with_remarks(remarks);
 Ok(stream)
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
