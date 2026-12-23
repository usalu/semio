//! 📤️ The mounted Puzzle command drives its registered serializer under the original Store read.
use super::*;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_value::{DslValue,OriginalRetirementFailure,RetirementDemand,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,ValueRefusalKind,paged::Utf8Text,retained_clone::{RetainedCloneGrant,RetainedCloneProgress},retirement::controlled::ControlledRetirement};
use semio_os_kernel::io::io_mechanism::{OwnedSerializerJob,OwnedSerializerOutput,OwnedSerializerRequest,OwnedSerializerStep,io_begin_owned_serialization,io_owned_serialization_demand};
use semio_os_kernel::os_store::snapshot_read;
use semio_plugin::app::{ArtifactDownloadOutput,ArtifactOutputChunks};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use std::mem::size_of;

const ROUTE:[&str;6]=["s.puzzle.puzzle2d","1","*","s.stdio.json","rfc8259","*"];
const MIME:&str="application/json";
const IDENTITY:&str="identity";
const UTF8:&str="utf-8";
const OUTPUT_LIMIT:usize=crate::retained_command::PUZZLE_COMMAND_OUTPUT_BYTES;
const COPY_STEP:usize=2048;

fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn demand(copy:usize,capacity:usize)->RetirementDemand{RetirementDemand{copy_bytes:copy,capacity_bytes:capacity,depth:1,..Default::default()}}
fn empty_dialect()->ArtifactDialect{ArtifactDialect{artifact_kind:String::new(),standard:String::new(),subset:String::new()}}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners{
 filename:Vec<u8>,inline:Vec<u8>,route:Option<(ArtifactDialect,ArtifactDialect)>,raw:Option<OwnedSerializerOutput>,chunks:Option<ArtifactOutputChunks>,pending:Option<Vec<u8>>,refusal:Option<ValueError>,
}

pub struct Puzzle2dExportWork{
 read:Option<snapshot_read::SnapshotRead<Puzzle2dPlaySnapshot>>,
 read_close:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
 request:Option<OwnedSerializerRequest>,job:Option<Box<dyn OwnedSerializerJob>>,
 owners:ControlledRetirement<Owners>,phase:&'static str,route_index:usize,name_chunk:usize,name_offset:usize,
 page:usize,offset:usize,total:usize,transported:usize,pending_target:usize,complete:bool,closing:bool,
}
const _:fn()=||{fn assert_send<T:Send>(){}assert_send::<Puzzle2dExportWork>();};
impl Default for Puzzle2dExportWork{
 fn default()->Self{Self{read:None,read_close:None,request:None,job:None,owners:ControlledRetirement::retain(Owners{filename:Vec::new(),inline:Vec::new(),route:None,raw:None,chunks:None,pending:None,refusal:None}),phase:"read",route_index:0,name_chunk:0,name_offset:0,page:0,offset:0,total:0,transported:0,pending_target:0,complete:false,closing:false}}
}
impl Puzzle2dExportWork{
 fn source_matches(&self,generation:u64,revision:[u8;32])->bool{self.read.as_ref().is_some_and(|read|read.commit_authority_matches(generation,revision))||self.request.as_ref().is_some_and(|request|request.source.commit_authority_matches(generation,revision))||self.job.as_ref().is_some_and(|job|job.source_authority_matches(generation,revision))}
 fn name_len(&self)->usize{self.read.as_ref().and_then(|read|read.get().typed().meta.manifest_id.as_ref()).filter(|name|!name.is_empty()).map_or("puzzle-2d".len(),|name|name.len())+5}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.request.is_some(){return Ok(demand(size_of::<OwnedSerializerRequest>(),0))}
  if !self.owners.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:self.owners.next_copy_byte_demand()?,capacity_bytes:self.owners.next_capacity_byte_demand(body)?,release_bytes:self.owners.next_release_byte_demand()?,depth:self.owners.next_depth_demand()?})}
  if let Some(job)=self.job.as_ref(){if let Some(release_bytes)=job.terminal_frame_release_bytes(){return Ok(RetirementDemand{release_bytes,depth:1,..Default::default()})}return Ok(RetirementDemand{copy_bytes:job.next_close_copy_byte_demand()?,capacity_bytes:job.next_close_capacity_byte_demand(body)?,release_bytes:job.next_close_release_byte_demand()?,depth:job.next_close_depth_demand()?})}
  if let Some(read)=self.read_close.as_ref(){return snapshot_read::artifact_retirement_box_demands(read,body)}
  snapshot_read::artifact_retirement_owned_birth_demands(&self.read)
 }
 fn source_page(&self)->Option<&[u8]>{self.owners.original()?.raw.as_ref()?.page(self.page)}
 fn next_demand(&self)->Result<RetirementDemand,ValueError>{
  Ok(match self.phase{
   "name-birth"=>demand(0,self.name_len()),
   "name"=>demand(1,0),
   "route" if self.route_index<ROUTE.len()=>demand(ROUTE[self.route_index].len(),ROUTE[self.route_index].len()),
   "route"=>demand(size_of::<OwnedSerializerRequest>(),0),
   "admit"=>{let birth=io_owned_serialization_demand(self.request.as_ref().ok_or_else(||invalid("Puzzle export request missing"))?)?;RetirementDemand{capacity_bytes:birth.capacity_bytes,depth:birth.depth,..Default::default()}},
   "scan"=>demand(size_of::<usize>()*2,0),
   "inline-birth"=>demand(0,self.total),
   "inline"=>demand(1,0),
   "chunk-birth"=>ArtifactOutputChunks::original_birth_demands(OUTPUT_LIMIT)?,
   "chunks" if self.owners.original().and_then(|owners|owners.pending.as_ref()).is_some_and(|page|page.len()==self.pending_target)=>ArtifactOutputChunks::original_push_demands(),
   "chunks" if self.owners.original().is_some_and(|owners|owners.pending.is_none())&&self.source_page().is_none()=>ArtifactOutputChunks::original_seal_demands(),
   "chunks" if self.owners.original().is_some_and(|owners|owners.pending.is_none())=>demand(0,(self.total-self.transported).min(ArtifactOutputChunks::CHUNK_BYTES)),
   "chunks"=>demand(1,0),
   "publish-inline"=>demand(size_of::<Effect>()+MIME.len()+UTF8.len(),size_of::<Effect>()+MIME.len()+UTF8.len()),
   "publish-chunks"=>demand(size_of::<ArtifactDownloadOutput>()+MIME.len()+IDENTITY.len(),MIME.len()+IDENTITY.len()),
   _=>demand(size_of::<Self>(),0),
  })
 }
 fn copy_name(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let original=self.read.as_ref().ok_or_else(||invalid("Puzzle export read missing"))?;
  let name=original.get().typed().meta.manifest_id.as_ref().filter(|name|!name.is_empty());
  let source=match name{Some(name)=>name.text_chunk(self.name_chunk).map(str::as_bytes),None=>(self.name_chunk==0).then_some(b"puzzle-2d".as_slice())};
  let source=source.unwrap_or(b".json");
  let available=source.len().saturating_sub(self.name_offset);
  let copied=available.min(cx.retained_grant().maximum_copy_bytes).min(COPY_STEP);
  if copied==0&&available!=0{return Ok(false)}
  let owners=self.owners.original_mut().ok_or_else(||invalid("Puzzle export owners closing"))?;
  owners.filename.extend_from_slice(&source[self.name_offset..self.name_offset+copied]);
  self.name_offset+=copied;
  if self.name_offset==source.len(){self.name_offset=0;if name.is_none()&&self.name_chunk==0{self.name_chunk=1}else if name.is_some_and(|name|self.name_chunk<name.text_chunk_count()){self.name_chunk+=1}else{self.phase="route";owners.route=Some((empty_dialect(),empty_dialect()));}}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
 fn route(&mut self,cx:&mut StepContext<'_>,generation:u64,revision:[u8;32])->Result<bool,OriginalTurnFailure>{
  if self.route_index<ROUTE.len(){let source=ROUTE[self.route_index];let d=demand(source.len(),source.len());if !cx.retained_work_can_enter(d){return Ok(false)}
   let owners=self.owners.original_mut().ok_or_else(||invalid("Puzzle export owners closing"))?;let (from,into)=owners.route.as_mut().unwrap();
   let target=match self.route_index{0=>&mut from.artifact_kind,1=>&mut from.standard,2=>&mut from.subset,3=>&mut into.artifact_kind,4=>&mut into.standard,_=>&mut into.subset};
   target.try_reserve_exact(source.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle export route allocation refused"))?;target.push_str(source);
   let capacity=target.capacity();self.route_index+=1;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:source.len(),retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);return Ok(true)
  }
  let d=demand(size_of::<OwnedSerializerRequest>(),0);if !cx.retained_work_can_enter(d){return Ok(false)}
  let route=self.owners.original_mut().unwrap().route.take().unwrap();let source=self.read.take().unwrap().into_erased();
  self.request=Some(OwnedSerializerRequest{source,route,generation,revision,options:DslValue::Null,children:None});self.phase="admit";
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
}
impl<A: Puzzle2dEditor> ArtifactCommandWork<EditorApp<A>> for Puzzle2dExportWork{
 fn tool_id(&self)->&'static str{"exportSnapshot"}
 fn extent(&self,_:&Puzzle2dCommand,_:&Puzzle2dPlaySnapshot,_:&protocol::InteractionState,_:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<A>>>)->Option<usize>{(!self.complete).then_some(1)}
 fn work_demands(&self,_:&ArtifactCommandInputs<'_,EditorApp<A>>,_:usize)->Result<RetirementDemand,ValueError>{self.next_demand()}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,EditorApp<A>>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<EditorApp<A>>,OriginalTurnFailure>{
  if self.complete||self.closing||cx.is_cancelled(){return Err(Fault::from("Puzzle export cancelled or terminal").into())}
  let generation=input.operation.generation;let revision=input.operation.canonical_base_revision;
  if self.phase=="read"{if let Some(format)=input.command.args().and_then(|args|args.get("format")).and_then(semio_framework_pack_json::Value::as_str).filter(|format|*format!="json"){
    let locale=input.context.and_then(|context|context.view_state.as_deref()).map(|view|view.locale);
    let (publication,notices)=export_snapshot::puzzle2d_export_board(input.snapshot.typed(),format)?;
    self.complete=true;
    let notify=locale.and_then(|locale|{let code=match locale{semio_ui_locale::Locale::En=>"en",semio_ui_locale::Locale::De=>"de"};let lines:Vec<&str>=notices.iter().filter_map(|notice|notice.text.in_locale(code)).collect();(!lines.is_empty()).then(||Effect::Notify{message:lines.join(" ")})});
    let emit=|effects:Vec<Effect>|Emit{effects,ui_scope:UiDirtyScope::None,..Default::default()};
    return Ok(match publication{
     export_snapshot::Puzzle2dExportPublication::Inline(effect)=>ArtifactCommandWorkStep::Complete(emit(std::iter::once(effect).chain(notify).collect())),
     export_snapshot::Puzzle2dExportPublication::Segmented(download)=>ArtifactCommandWorkStep::CompleteDownload{download:download.with_notices(notify.into_iter().filter_map(|effect|match effect{Effect::Notify{message}=>Some(message),_=>None}).collect())?,ephemeral:Default::default()},
     export_snapshot::Puzzle2dExportPublication::Refused(message)=>ArtifactCommandWorkStep::Complete(emit(vec![Effect::Notify{message}])),
    })
  }
  self.read=input.snapshot_read.take_current(generation,revision,cx)?;if self.read.is_some(){self.phase="name-birth";return Ok(ArtifactCommandWorkStep::Progress{stage:self.phase,preview:b""})}return Ok(ArtifactCommandWorkStep::Pending{stage:self.phase,preview:b""})}
  if self.phase!="fault"&&!self.source_matches(generation,revision){return Err(invalid("Puzzle export source authority changed").into())}
  if cx.should_yield(){return Ok(ArtifactCommandWorkStep::Pending{stage:self.phase,preview:b""})}
  let before=cx.retained_progress();
  match self.phase{
   "name-birth"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){let owners=self.owners.original_mut().unwrap();owners.filename.try_reserve_exact(d.capacity_bytes).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle export filename allocation refused"))?;let capacity=owners.filename.capacity();self.phase="name";cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);}}
   "name"=>{self.copy_name(cx)?;}
   "route"=>{self.route(cx,generation,revision)?;}
   "admit"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){let request=self.request.take().unwrap();match io_begin_owned_serialization(request,cx.retained_grant()){
    Ok(admission)=>{self.job=Some(admission.job);self.phase="serialize";cx.consume_retained(admission.progress)?;cx.consume_fuel(1);},
    Err(refusal)=>{self.request=Some(refusal.request);self.owners.original_mut().unwrap().refusal=Some(refusal.error);cx.consume_retained(refusal.progress)?;return Err(invalid("Puzzle export serializer refused its original request").into());}
   }}}
   "serialize"=>{match self.job.as_mut().unwrap().advance_serialization(cx){OwnedSerializerStep::Pending=>{},OwnedSerializerStep::Complete=>self.phase="handoff",OwnedSerializerStep::Fault=>self.phase="fault",OwnedSerializerStep::Cancelled=>return Err(Fault::from("Puzzle export cancelled").into())}}
   "fault"=>{let grant=cx.retained_grant();if let Some(handoff)=self.job.as_mut().unwrap().take_fault(grant)?{cx.consume_retained(handoff.progress)?;cx.consume_fuel(1);return Err(handoff.fault.into())}}
   "handoff"=>{let grant=cx.retained_grant();if let Some(handoff)=self.job.as_mut().unwrap().take_output(grant)?{cx.consume_retained(handoff.progress)?;cx.consume_fuel(1);self.owners.original_mut().unwrap().raw=Some(handoff.output);self.page=0;self.total=0;self.phase="scan";}}
   "scan"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){if let Some(page)=self.source_page(){self.total=self.total.checked_add(page.len()).ok_or_else(||invalid("Puzzle export length overflow"))?;self.page+=1;}else{self.page=0;self.offset=0;self.phase=if self.total>OUTPUT_LIMIT{"refuse"}else if self.total<=export_snapshot::puzzle2d_export_inline_budget_bytes(){"inline-birth"}else{"chunk-birth"};}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);}}
   "inline-birth"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){let owners=self.owners.original_mut().unwrap();owners.inline.try_reserve_exact(self.total).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle export inline allocation refused"))?;let capacity=owners.inline.capacity();self.phase="inline";cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);}}
   "inline"=>{let owners=self.owners.original_mut().unwrap();if let Some(page)=owners.raw.as_ref().unwrap().page(self.page){let count=(page.len()-self.offset).min(cx.retained_grant().maximum_copy_bytes).min(COPY_STEP);if count>0{owners.inline.extend_from_slice(&page[self.offset..self.offset+count]);self.offset+=count;if self.offset==page.len(){self.page+=1;self.offset=0;}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;cx.consume_fuel(1);}}else{self.phase="publish-inline";cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);}}
   "chunk-birth"=>{if ArtifactOutputChunks::original_birth_admit(OUTPUT_LIMIT,&mut self.owners.original_mut().unwrap().chunks,cx)?{self.phase="chunks";}}
   "chunks"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){let owners=self.owners.original_mut().unwrap();let chunks=owners.chunks.as_ref().unwrap();
    if owners.pending.as_ref().is_some_and(|page|page.len()==self.pending_target){chunks.push_original(&mut owners.pending,None,cx)?;}
    else if owners.pending.is_none(){if owners.raw.as_ref().unwrap().page(self.page).is_none(){if chunks.seal_original(cx)?{self.phase="publish-chunks";}}else{let capacity=(self.total-self.transported).min(ArtifactOutputChunks::CHUNK_BYTES);let mut page=Vec::new();page.try_reserve_exact(capacity).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle export page allocation refused"))?;let actual=page.capacity();owners.pending=Some(page);self.pending_target=capacity;cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:actual,..Default::default()})?;cx.consume_fuel(1);}}
    else{let source=owners.raw.as_ref().unwrap().page(self.page).ok_or_else(||invalid("Puzzle export page ended early"))?;let page=owners.pending.as_mut().unwrap();let count=(source.len()-self.offset).min(self.pending_target-page.len()).min(cx.retained_grant().maximum_copy_bytes).min(COPY_STEP);if count>0{page.extend_from_slice(&source[self.offset..self.offset+count]);self.offset+=count;self.transported+=count;if self.offset==source.len(){self.page+=1;self.offset=0;}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;cx.consume_fuel(1);}}
   }}
   "publish-inline"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){let owners=self.owners.original_mut().unwrap();let filename=String::from_utf8(std::mem::take(&mut owners.filename)).map_err(|_|invalid("Puzzle export filename is not UTF8"))?;let data=String::from_utf8(std::mem::take(&mut owners.inline)).map_err(|_|invalid("Puzzle export output is not UTF8"))?;let mime_type=MIME.to_owned();let encoding=Some(UTF8.to_owned());let retained_capacity_bytes=size_of::<Effect>()+mime_type.capacity()+encoding.as_ref().unwrap().capacity();let effect=Effect::DownloadMediaExport{filename,mime_type,data,encoding};self.complete=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Complete(Emit{effects:vec![effect],ui_scope:UiDirtyScope::None,..Default::default()}))}}
   "publish-chunks"=>{let d=self.next_demand()?;if cx.retained_work_can_enter(d){let owners=self.owners.original_mut().unwrap();let filename=String::from_utf8(std::mem::take(&mut owners.filename)).map_err(|_|invalid("Puzzle export filename is not UTF8"))?;let mime=MIME.to_owned();let encoding=IDENTITY.to_owned();let capacity=mime.capacity()+encoding.capacity();let download=ArtifactDownloadOutput::new(filename,mime,Some(encoding),owners.chunks.take().unwrap())?;self.complete=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::CompleteDownload{download,ephemeral:Default::default()})}}
   "refuse"=>{let owners=self.owners.original().unwrap();let filename=std::str::from_utf8(&owners.filename).map_err(|_|invalid("Puzzle export filename is not UTF8"))?;let needed=filename.len().checked_add(96).ok_or_else(||invalid("Puzzle export refusal length overflow"))?;let d=demand(needed+size_of::<Effect>(),needed+size_of::<Effect>());if cx.retained_work_can_enter(d){let mut message=String::new();message.try_reserve_exact(needed).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle export refusal allocation refused"))?;use std::fmt::Write;write!(&mut message,"{filename} is {} B, over the {} B one export may stream — export fewer nodes",self.total,OUTPUT_LIMIT).map_err(|_|invalid("Puzzle export refusal formatting failed"))?;let capacity=message.capacity()+size_of::<Effect>();let copied=message.len()+size_of::<Effect>();self.complete=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Complete(Emit{effects:vec![Effect::Notify{message}],ui_scope:UiDirtyScope::None,..Default::default()}))}}
   _=>return Err(invalid("Puzzle export stage invalid").into()),
  }
  let stage=self.phase;Ok(if before==cx.retained_progress(){ArtifactCommandWorkStep::Pending{stage,preview:b""}}else{ArtifactCommandWorkStep::Progress{stage,preview:b""}})
 }
 fn begin_close(&mut self){self.closing=true;if let Some(job)=self.job.as_mut(){job.begin_close()}}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{
  use semio_framework_job::InteractiveJobCloseStep;
  if !self.closing{return Ok(InteractiveJobCloseStep::Blocked)}
  if <Self as ArtifactCommandWork<EditorApp<A>>>::terminal_is_empty(self){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
  if self.request.is_none()&&self.owners.terminal_is_empty(){if let Some(job)=self.job.as_mut(){if job.terminal_frame_release_bytes().is_none(){return job.close_step(cx)}}}
  let d=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
  semio_framework_job::close_original_effect_step(cx,d,|effect|{
   if self.request.is_some()||self.owners.terminal_is_empty()&&self.job.is_some(){let before=effect.performed_work();let result=(||->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}if let Some(request)=self.request.take(){let OwnedSerializerRequest{source,route,generation,revision,options,children}=request;match source.try_into_typed::<Puzzle2dPlaySnapshot>(){Ok(read)=>{self.read=Some(read);self.owners.original_mut().unwrap().route=Some(route);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))},Err(source)=>{self.request=Some(OwnedSerializerRequest{source,route,generation,revision,options,children});return Err(invalid("Puzzle export request changed its original Store type"))}}}drop(self.job.take());Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()}))})();return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(OriginalRetirementFailure::from_primary),work:effect.performed_work()-before})}
   if !self.owners.terminal_is_empty(){return self.owners.step(effect.grant().maximum_copy_bytes,effect)}
   if self.read_close.is_some(){return snapshot_read::artifact_retirement_box_close_step(&mut self.read_close,effect.grant().maximum_copy_bytes,effect)}
   let turn=snapshot_read::artifact_retirement_admit_owned(&mut self.read,&mut self.read_close,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from_primary),work:turn.work})
  })
 }
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demands(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.depth)}
 fn terminal_frame_release_bytes(&self)->Option<usize>{<Self as ArtifactCommandWork<EditorApp<A>>>::terminal_is_empty(self).then_some(size_of::<Self>())}
 fn terminal_is_empty(&self)->bool{self.closing&&self.owners.terminal_is_empty()&&self.read.is_none()&&self.read_close.is_none()&&self.request.is_none()&&self.job.is_none()}
}
