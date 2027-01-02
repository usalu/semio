//! 🎟️ Accepted tree loans supply the actual bounded media roster while its same caller funds every retained producer and close.
use super::*;
use super::original_props::{OriginalPresentedParams,PresentedParamsStepFailure,PresentedParamsFailure};
use super::original_slot::{OriginalPresentedSlot,PresentedSlotSource};
use semio_framework_job::{StepContext,OriginalTurnFailure,OriginalDomainFailure,OriginalDomainReservation,admit_original_domain_failure};
use semio_framework_value::{DslValue, ValueError, ValueRefusalKind, RetainedCloneProgress, RetirementDemand, retirement::controlled::ControlledRetirement};
use semio_framework_value_native_owned::{native_decoding::NativeDecodeContinuation, native_decoding::NativeDecodeControl};
use semio_ui_wgpu_engine::{Ui, UiSurfaceToken};
use semio_ui_wgpu_engine_surface::UiPresentedTreeLoan;
use semio_ui_arena::NodeId;
use semio_framework_value::{ReplyStash,OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneGrant,retained_clone::{RetainedCloneSource,RetainedCloneSourceAdmission,RetainedOwnedProjection,RetainedOwnedProjectionAdmission}};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree,ArtifactCanonicalJsonTreeCursor};

pub struct PresentedRosterSource<'a>{pub bodies:&'a [(String,Rect)],pub surfaces:&'a [(String,UiSurfaceToken)],pub owners:&'a [(String,Option<PresentedMediaOwner>)],pub panels:&'a [Rect],pub docks:&'a [(String,Rect)],pub blocked:bool}
impl PresentedRosterSource<'_>{fn identity(&self)->[(usize,usize);5]{[(self.bodies.as_ptr()as usize,self.bodies.len()),(self.surfaces.as_ptr()as usize,self.surfaces.len()),(self.owners.as_ptr()as usize,self.owners.len()),(self.panels.as_ptr()as usize,self.panels.len()),(self.docks.as_ptr()as usize,self.docks.len())]}}
#[derive(Clone,Copy)]
struct Walk{id:NodeId,x:f32,y:f32,clip:Rect,depth:usize,occluded:bool}
#[derive(Default)]
struct Coverage{phase:u8,index:usize,body:usize,frame:usize,best:Option<Rect>,covered:bool,docked:bool}
impl Coverage{
 fn step(&mut self,source:&PresentedRosterSource<'_>,engine:&Ui,loans:&[Option<UiPresentedTreeLoan>;64],window:&str,clip:Rect)->Result<bool,OriginalTurnFailure>{
  match self.phase{
   0=>{if let Some((id,surface))=source.surfaces.get(self.index){if let Some(loan)=loans[self.index].as_ref(){if engine.original_presented_tree_source(loan).is_none(){return Err(invalid("presented media occlusion source interaction changed"))}}self.covered|=engine.presented_has_overlay(id,*surface);self.index+=1;}else{self.index=0;self.phase=1;}},
   1=>{self.covered|=source.blocked;self.phase=2;},
   2=>{if let Some((_,body))=source.bodies.get(self.body){let _=body;self.best=None;self.frame=0;self.phase=3;}else{self.index=0;self.phase=4;}},
   3=>{let body=source.bodies[self.body].1;let frame=source.panels.get(self.frame).copied().or_else(||self.frame.checked_sub(source.panels.len()).and_then(|index|source.docks.get(index).map(|(_,rect)|*rect)));if let Some(frame)=frame{if body.x>=frame.x&&body.y>=frame.y&&body.x+body.w<=frame.x+frame.w&&body.y+body.h<=frame.y+frame.h&&self.best.is_none_or(|best|frame.w*frame.h<best.w*best.h){self.best=Some(frame);}self.frame+=1;}else{self.covered|=rects_overlap(clip,self.best.take().unwrap_or(body));self.body+=1;self.phase=2;}},
   4=>{if let Some((id,_))=source.docks.get(self.index){self.docked|=id==window;self.index+=1;}else{self.index=0;self.phase=5;}},
   5=>{if self.docked{if let Some(panel)=source.panels.get(self.index){self.covered|=rects_overlap(clip,*panel);self.index+=1;}else{self.phase=6;}}else{self.phase=6;}},
   6=>return Ok(true),_=>return Err(invalid("presented media coverage phase changed")),
  }Ok(false)
 }
}
#[derive(semio_framework_value::RetireOwned)]
struct RosterOwners{props:Option<DslValue>,slot:Option<PresentedMediaSlot>,slots:Vec<PresentedMediaSlot>,back:Option<Vec<PresentedMediaSlot>>}
pub struct OriginalPresentedRoster{source:Option<[(usize,usize);5]>,blocked:bool,identity:Option<(semio_framework_job::OperationId,semio_framework_job::Generation,usize)>,loans:[Option<UiPresentedTreeLoan>;64],phase:u8,pin:usize,body:usize,first:usize,walk:[Option<Walk>;64],frontier:usize,current:Option<Walk>,rect:Rect,clip:Rect,occluded:bool,cover:usize,coverage:Coverage,params:Option<OriginalPresentedParams>,decoding:Option<NativeDecodeContinuation>,assembly:Option<OriginalPresentedSlot>,owners:Option<ControlledRetirement<RosterOwners>>,json_failure:Option<PresentedParamsFailure>,initial_failure:Option<OriginalTurnFailure>,closure_failure:Option<OriginalTurnFailure>,compound:Option<semio_framework_job::OriginalClosureFailure>,visited:usize,measure:Option<RetainedCloneSource<Vec<PresentedMediaSlot>>>,measure_admission:Option<RetainedCloneSourceAdmission<Vec<PresentedMediaSlot>,Vec<PresentedMediaSlot>,()>>,measure_projecting:RetainedOwnedProjectionAdmission<dyn ArtifactCanonicalJsonTree>,admit_reply:ReplyStash<ValueError>,project_reply:ReplyStash<ValueError>,back_reply:ReplyStash<OriginalRetirementFailure>,json_place:OriginalDomainReservation<PresentedParamsFailure>,compound_place:OriginalDomainReservation<semio_framework_job::OriginalClosureFailure>,measure_projection:Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>,measure_tree:Option<ArtifactCanonicalJsonTreeCursor>,measure_length:usize,scratch:[u8;64],closing:bool,done:bool}
impl Default for OriginalPresentedRoster{fn default()->Self{Self{source:None,blocked:false,identity:None,loans:std::array::from_fn(|_|None),phase:0,pin:0,body:0,first:0,walk:[None;64],frontier:0,current:None,rect:Rect::new(0.,0.,0.,0.),clip:Rect::new(0.,0.,0.,0.),occluded:false,cover:0,coverage:Coverage::default(),params:None,decoding:None,assembly:None,owners:None,json_failure:None,initial_failure:None,closure_failure:None,compound:None,visited:0,measure:None,measure_admission:None,measure_projecting:Default::default(),admit_reply:Default::default(),project_reply:Default::default(),back_reply:Default::default(),json_place:OriginalDomainReservation::new(),compound_place:OriginalDomainReservation::new(),measure_projection:None,measure_tree:None,measure_length:0,scratch:[0;64],closing:false,done:false}}}
fn invalid(message:&'static str)->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvalidValue,message).into()}
fn metadata(cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
fn quote(cx:&StepContext<'_>,demand:RetirementDemand)->bool{let grant=cx.retained_grant();!cx.should_yield()&&grant.maximum_items>0&&grant.maximum_depth>=demand.depth&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes}
fn act<R>(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(R,RetainedCloneProgress),ValueError>)->Result<Option<R>,OriginalTurnFailure>{
 if !quote(cx,d){return Ok(None)}
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
 let Some((result,performed))=cx.with_original_effect(grant,|_,effect|run(effect))?else{return Ok(None)};
 cx.consume_fuel(u64::try_from(performed.max(1)).unwrap_or(u64::MAX));
 match result{Ok((value,progress))=>{cx.consume_retained(progress)?;Ok(Some(value))},Err(error)=>Err(OriginalTurnFailure::debit_original(error,cx))}
}
fn admit_staged<T:OriginalDomainFailure>(staged:&mut Option<T>,place:&mut OriginalDomainReservation<T>,cx:&mut StepContext<'_>)->Result<Option<OriginalTurnFailure>,OriginalTurnFailure>{
 if !place.ready(){place.prepare(cx)?;return Ok(None)}
 if !place.pending(){place.with_body(cx,|_,slot|{*slot=staged.take();Ok(())})?;}
 admit_original_domain_failure(place,cx)
}
fn text(value:Option<&DslValue>,minimum:usize,maximum:usize)->bool{value.and_then(DslValue::as_str).is_some_and(|value|(minimum..=maximum).contains(&value.chars().take(maximum+1).count()))}
fn closed(value:&DslValue,keys:&[&str])->bool{value.as_object().is_some_and(|entries|entries.len()==keys.len()&&entries.iter().all(|(key,_)|keys.contains(&key.as_str())))}
fn revision(value:Option<&DslValue>)->bool{value.and_then(DslValue::as_str).is_some_and(|value|(value=="0"||(value.len()<=20&&value.as_bytes().first().is_some_and(|byte|(b'1'..=b'9').contains(byte))&&value.as_bytes()[1..].iter().all(u8::is_ascii_digit)))&&value.parse::<u64>().is_ok())}
fn contract(value:&DslValue,owner:&PresentedMediaOwner)->bool{
 const ROOT:&[&str]=&["schemaVersion","kind","mediaType","revision","durationMs","positionMs","selectionStartMs","selectionEndMs","locale","labels","resource","capability","hostContentHeight","trim"];
 const LABELS:&[&str]=&["play","pause","seek","position","duration","selectionStart","selectionEnd","loading","progress","cancel","unsupported","unknownDuration","cancelled","cutSelection","hourOne","hourOther","minuteOne","minuteOther","secondOne","secondOther","audio","video"];
 if !closed(value,ROOT)||value.get("schemaVersion").and_then(DslValue::as_u64)!=Some(1)||!matches!(value.get("kind").and_then(DslValue::as_str),Some("audio"|"video"))||!text(value.get("mediaType"),1,128)||!revision(value.get("revision"))||!matches!(value.get("locale").and_then(DslValue::as_str),Some("en"|"de")){return false}
 let integer=|key:&str,minimum:u64|->Option<Option<u64>>{match value.get(key){Some(DslValue::Null)=>Some(None),Some(original)=>original.as_u64().filter(|number|(minimum..=9_007_199_254_740_991).contains(number)).map(Some),None=>None}};
 let(Some(duration),Some(Some(position)),Some(start),Some(end))=(integer("durationMs",1),integer("positionMs",0),integer("selectionStartMs",0),integer("selectionEndMs",1))else{return false};if duration.is_some_and(|duration|position>duration)||duration.is_none()&&(position!=0||start.is_some()||end.is_some())||start.is_some()!=end.is_some()||start.zip(end).is_some_and(|(start,end)|start>=end||duration.is_none_or(|duration|end>duration)){return false}
 let Some(labels)=value.get("labels").filter(|labels|closed(labels,LABELS))else{return false};if !LABELS.iter().all(|key|labels.get(key).and_then(DslValue::as_str).is_some()){return false}
 let Some(trim)=value.get("trim")else{return false};if !trim.is_null(){let units=|key:&str|trim.get(key).and_then(DslValue::as_u64).is_some_and(|number|(1..=9_007_199_254_740_991).contains(&number));if !closed(trim,&["actionId","revision","unit","unitsPerSecondNumerator","unitsPerSecondDenominator","totalUnits"])||!text(trim.get("actionId"),1,128)||!text(trim.get("revision"),1,128)||!matches!(trim.get("unit").and_then(DslValue::as_str),Some("frame"|"sample"))||!units("unitsPerSecondNumerator")||!units("unitsPerSecondDenominator")||!units("totalUnits"){return false}}
 let Some(resource)=value.get("resource")else{return false};if !resource.is_null()&&(!(closed(resource,&["kind","controllerId","appInstanceId","parentDocumentId","outputPort","revision","generation","variant"])||closed(resource,&["kind","controllerId","appInstanceId","parentDocumentId","outputPort","revision","generation","variant","windowConfigGeneration"]))||resource.get("windowConfigGeneration").is_some_and(|value|!revision(Some(value)))||resource.get("kind").and_then(DslValue::as_str)!=Some("artifact-media-export")||resource.get("controllerId").and_then(DslValue::as_str)!=Some(owner.controller_id.as_str())||resource.get("appInstanceId").and_then(DslValue::as_u64)!=Some(owner.app_instance_id as u64)||resource.get("parentDocumentId").and_then(DslValue::as_str)!=Some(owner.parent_document_id.as_str())||resource.get("outputPort").and_then(DslValue::as_str)!=Some("playback:out")||!revision(resource.get("revision"))||resource.get("revision")!=value.get("revision")||!revision(resource.get("generation"))||!resource.get("variant").and_then(DslValue::as_u64).is_some_and(|value|u32::try_from(value).is_ok())){return false}
 let Some(capability)=value.get("capability").filter(|capability|closed(capability,&["status","reason"]))else{return false};let Some(status @("ready"|"loading"|"unsupported"))=capability.get("status").and_then(DslValue::as_str)else{return false};let reason=capability.get("reason").is_some_and(|value|value.is_null()||text(Some(value),0,512));reason&&value.get("hostContentHeight").and_then(DslValue::as_f64).is_some_and(|value|value.is_finite()&&(0.0..=4096.0).contains(&value))&&(status!="ready"||resource.as_object().is_some())
}
impl OriginalPresentedRoster{
 pub fn output_donated(&self)->bool{self.phase>=15}
 fn check(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.identity.is_some_and(|identity|identity!=(cx.operation(),cx.generation(),cx.clock_source()as usize)){return Err(invalid("presented roster initiating caller changed"))}Ok(())}
 /// 🎞️ Reuses the caller's work slice while each roster step still makes paid progress.
 pub fn advance_batch(&mut self,source:&PresentedRosterSource<'_>,engine:&mut Ui,output:&mut Vec<PresentedMediaSlot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  drive_slice(cx,false,|cx|self.advance(source,engine,output,cx))
 }
 /// 🤝️ Returns accepted-tree loans within the caller's retirement budget.
 pub fn close_batch(&mut self,engine:&mut Ui,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  drive_slice(cx,true,|cx|self.close_step(engine,cx))
 }
 pub fn advance(&mut self,source:&PresentedRosterSource<'_>,engine:&mut Ui,output:&mut Vec<PresentedMediaSlot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.initial_failure.is_some()||self.compound.is_some(){return self.close_failed_step(engine,cx)}
  match self.advance_business(source,engine,output,cx){Ok(ready)=>Ok(ready),Err(original)=>{self.initial_failure=Some(original);self.closing=true;Ok(false)}}
 }
 fn advance_business(&mut self,source:&PresentedRosterSource<'_>,engine:&mut Ui,output:&mut Vec<PresentedMediaSlot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.check(cx)?;if !quote(cx,RetirementDemand{depth:1,..Default::default()}){return Ok(false)}if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"original presented roster production canceled").into())}if self.closing{return Err(invalid("presented roster has entered source retirement"))}if self.done{return Ok(true)}
  if self.phase==15{if let Some(owner)=self.owners.as_mut(){if !owner.terminal_is_empty(){let bytes=cx.retained_grant().maximum_copy_bytes;let demand=owner.selected_demand(bytes)?;let _=semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(bytes,effect))?;return Ok(false)}}self.done=true;return Ok(true)}
  if self.source.is_none(){if source.surfaces.len()>64||source.bodies.len()>64||!output.is_empty(){return Err(invalid("presented roster source bounds or receiving custody refused"))}if !metadata(cx)?{return Ok(false)}self.owners=Some(ControlledRetirement::new(RosterOwners{props:None,slot:None,slots:Vec::new(),back:None}).unwrap_or_else(|_|unreachable!()));self.source=Some(source.identity());self.blocked=source.blocked;self.identity=Some((cx.operation(),cx.generation(),cx.clock_source()as usize));return Ok(false)}if self.source!=Some(source.identity())||self.blocked!=source.blocked{return Err(invalid("presented roster source geometry moved"))}
  if self.json_failure.is_some(){return match admit_staged(&mut self.json_failure,&mut self.json_place,cx)?{Some(original)=>Err(original),None=>Ok(false)}}
  if self.phase==0{if self.pin==source.surfaces.len(){if metadata(cx)?{self.phase=1}return Ok(false)}let (window,surface)=&source.surfaces[self.pin];let surface=*surface;if engine.presented_tree(window,surface).is_none(){if metadata(cx)?{self.pin+=1}return Ok(false)}if source.surfaces[..self.pin].iter().any(|(_,other)|*other==surface){if metadata(cx)?{self.pin+=1}return Ok(false)}let Some(loan)=engine.admit_presented_tree_source(surface,cx)?else{return Ok(false)};self.loans[self.pin]=Some(loan);self.pin+=1;return Ok(false)}
  if self.phase==8{
   if self.measure_admission.is_none(){if !metadata(cx)?{return Ok(false)}let owners=self.owners.as_mut().unwrap().original_mut().unwrap();self.measure_admission=Some(RetainedCloneSource::admission_owned(std::mem::take(&mut owners.slots),()));return Ok(false)}
   let admission=self.measure_admission.as_mut().unwrap();
   if admission.phase()=="ready"{let d=admission.take_output_demand();act(cx,d,|effect|{let step=admission.take_output(&mut self.measure,effect).result?;Ok(((),step.progress()))})?;if admission.terminal_is_empty(){self.measure_admission=None;self.phase=9}return Ok(false)}
   let owned=admission.phase()=="projectionStart";let d=if owned{admission.owned_projection_demand()?}else{admission.next_demand()?};act(cx,d,|effect|{let step=if owned{admission.project_owned(effect)}else{admission.advance(effect)}.result?;Ok(((),step.progress()))})?;return Ok(false)
  }
  if self.phase==9{
   if self.measure_projection.is_some(){if metadata(cx)?{self.phase=10}return Ok(false)}
   let source=self.measure.as_ref().unwrap().try_borrow()?.project(0,|root|root as&dyn ArtifactCanonicalJsonTree);let admission=&mut self.measure_projecting;
   if admission.terminal_is_empty(){let d=admission.demand(source)?;let stash=&mut self.admit_reply;act(cx,d,|effect|{if let Some(answer)=stash.run(|reply,recover|(if recover{admission.recover_admit(reply)}else{admission.admit(source,effect,reply)}).map(drop))?{return Ok(((),answer?.progress()))}Ok(((),Default::default()))})?;return Ok(false)}
   let d=admission.take_demand()?;let stash=&mut self.project_reply;let output=&mut self.measure_projection;act(cx,d,|effect|{if let Some(answer)=stash.run(|reply,recover|(if recover{admission.recover_take(reply)}else{admission.take(output,effect,reply)}).map(drop))?{return Ok(((),answer?.progress()))}Ok(((),Default::default()))})?;return Ok(false)
  }
  if self.phase==10{let original=self.measure_projection.take().unwrap();let result=ArtifactCanonicalJsonTreeCursor::admit(original,cx.retained_grant());cx.consume_fuel(1);match result{Ok((tree,progress))=>{self.measure_tree=Some(tree);self.phase=11;cx.consume_retained(progress)?},Err((original,projection))=>{self.measure_projection=Some(projection);return Err(OriginalTurnFailure::debit_original(original,cx))}}return Ok(false)}
  if self.phase==11{let tree=self.measure_tree.as_mut().unwrap();if tree.terminal_is_empty(){if !tree.is_complete(){return Err(invalid("presented roster canonical measurement did not complete"))}if metadata(cx)?{self.measure_tree=None;self.phase=12}return Ok(false)}let demand=tree.next_demand()?;let scratch=&mut self.scratch;let Some(step)=act(cx,demand,|effect|{let step=tree.advance(scratch,effect)?;let progress=step.ownership.progress();Ok((step,progress))})?else{return Ok(false)};self.measure_length=self.measure_length.checked_add(step.written_bytes).ok_or_else(||invalid("presented roster canonical extent overflow"))?;if self.measure_length>PRESENTED_MEDIA_DESCRIPTOR_BYTES{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"presented roster canonical output exceeds declared descriptor limit").into())}return Ok(false)}
  if self.phase==12{
   let owners=self.owners.as_mut().unwrap().original_mut().unwrap();
   let source=self.measure.as_mut().unwrap();
   if source.terminal_is_empty(){if metadata(cx)?{owners.slots=owners.back.take().ok_or_else(||invalid("presented roster original measurement output is absent"))?;self.phase=13}return Ok(false)}
   let body=cx.retained_grant().maximum_copy_bytes;let d=source.next_take_demand(body)?;let stash=&mut self.back_reply;let back=&mut owners.back;
   act(cx,d,|effect|{if let Some(answer)=stash.run(|reply,recover|(if recover{source.recover_take_authority_into(back,body,effect,reply)}else{source.take_authority_into(back,body,effect,reply)}).map(drop))?{return Ok(((),answer.map_err(OriginalRetirementFailure::into_value_error)?.progress()))}Ok(((),Default::default()))})?;return Ok(false)
  }
  if self.phase==13{if !metadata(cx)?{return Ok(false)}if !self.measure.as_ref().unwrap().terminal_is_empty(){return Err(invalid("presented roster original measurement source remains active"))}self.measure=None;self.pin=0;self.phase=14;return Ok(false)}
  if self.phase==14{if self.pin<source.surfaces.len(){if let Some(loan)=self.loans[self.pin].as_mut(){if engine.original_presented_tree_source(loan).is_none(){return Err(invalid("presented media final accepted source interaction changed"))}if !engine.return_presented_tree_source(loan,cx)?{return Ok(false)}}else if !metadata(cx)?{return Ok(false)}self.pin+=1;return Ok(false)}if !metadata(cx)?{return Ok(false)}self.loans=std::array::from_fn(|_|None);let owners=self.owners.as_mut().unwrap().original_mut().ok_or_else(||invalid("presented roster owners are retiring"))?;*output=std::mem::take(&mut owners.slots);self.phase=15;return Ok(false)}
  let Some((window,body))=source.bodies.get(self.body)else{if metadata(cx)?{self.phase=8}return Ok(false)};
  let Some(owner)=source.owners.iter().find(|(id,_)|id==window).and_then(|(_,owner)|owner.as_ref())else{if metadata(cx)?{self.body+=1}return Ok(false)};
  let Some(surface)=source.surfaces.iter().position(|(id,_)|id==window)else{if metadata(cx)?{self.body+=1}return Ok(false)};
  let Some(loan)=self.loans[surface].as_ref()else{if metadata(cx)?{self.body+=1}return Ok(false)};let tree=engine.original_presented_tree_source(loan).ok_or_else(||invalid("presented roster accepted interaction changed"))?;
  if self.phase==1{if !metadata(cx)?{return Ok(false)}self.first=self.owners.as_ref().unwrap().original().unwrap().slots.len();self.frontier=0;self.visited=0;if let Some(root)=tree.root{self.walk[0]=Some(Walk{id:root,x:body.x,y:body.y,clip:*body,depth:0,occluded:false});self.frontier=1}self.phase=2;return Ok(false)}
  if self.phase==2{if !metadata(cx)?{return Ok(false)}if self.frontier==0{self.body+=1;self.phase=1;return Ok(false)}self.frontier-=1;self.visited+=1;if self.visited>ui_contract::UI_DOCUMENT_NODES{return Err(invalid("presented media original node count exceeds document bounds"))}self.current=self.walk[self.frontier].take();let current=self.current.unwrap();if current.depth>=64{return Err(invalid("presented roster tree depth exceeded its native frontier"))}let Some(node)=tree.node(current.id)else{self.current=None;return Ok(false)};let Some((x,y,width,height))=tree.mounted_layout(current.id)else{if let Some(sibling)=node.next_sibling{if self.frontier==64{return Err(invalid("presented media sibling frontier exceeded"))}self.walk[self.frontier]=Some(Walk{id:sibling,..current});self.frontier+=1}self.current=None;return Ok(false)};self.rect=Rect::new(current.x+x,current.y+y,width,height);self.clip=intersect(self.rect,current.clip);self.occluded=current.occluded||!node.spec.0.presence().visible()||tree.overlay_walk_origin(current.id).is_some();self.cover=self.first;self.phase=3;return Ok(false)}
  let current=self.current.ok_or_else(||invalid("presented roster current tree node is absent"))?;let node=tree.node(current.id).ok_or_else(||invalid("presented roster original tree node changed"))?;
  if self.phase==3{let owners=self.owners.as_mut().unwrap().original_mut().unwrap();if self.cover<owners.slots.len(){if !metadata(cx)?{return Ok(false)}let clip=&owners.slots[self.cover].clip;if !self.occluded&&valid_rect(self.clip)&&rects_overlap(Rect::new(clip.x,clip.y,clip.width,clip.height),self.clip){owners.slots[self.cover].occluded=true}self.cover+=1;return Ok(false)}if !metadata(cx)?{return Ok(false)}self.phase=4;return Ok(false)}
  if self.phase==4{
   let Some(document)=tree.document_id(current.id)else{if metadata(cx)?{self.phase=7}return Ok(false)};let UiNode::ExternalSlot(slot)=&node.spec.0 else{if metadata(cx)?{self.phase=7}return Ok(false)};if slot.body_key!=semio_ui_retained_tree::reconcile::MEDIA_TRANSPORT_EXTENSION_ID||slot.app_id!=owner.controller_id||!valid_bounds(self.rect)||!valid_bounds(self.clip){if metadata(cx)?{self.phase=7}return Ok(false)}
   if self.params.is_none(){let maximum_allocation_bytes=PRESENTED_MEDIA_DESCRIPTOR_BYTES.checked_mul(std::mem::size_of::<DslValue>()+std::mem::size_of::<(String,DslValue)>()+std::mem::size_of::<String>()+64).ok_or_else(||invalid("presented params structural bound overflow"))?;let limits=semio_framework_pack_json::JsonReadLimits{maximum_bytes:PRESENTED_MEDIA_DESCRIPTOR_BYTES as u64,maximum_allocation_bytes,maximum_depth:semio_framework_pack_json::MAX_DEPTH as usize,maximum_items:PRESENTED_MEDIA_DESCRIPTOR_BYTES as u64};self.params=match OriginalPresentedParams::admit(&slot.params_json,limits,cx){Ok(original)=>original,Err(PresentedParamsStepFailure::Original(original))=>return Err(original),Err(PresentedParamsStepFailure::Grammar(original))=>{self.json_failure=Some(original);return Ok(false)}};return Ok(false)}
   let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0{return Ok(false)}let cancel=cx.borrowed_original_cancel_token()?;let clock=cx.clock_source();let deadline=cx.deadline_us();let mut accepted=|_|!cancel.is_cancelled_now()&&clock().is_some_and(|now|now<deadline);let mut native=match self.decoding.take(){Some(original)=>match NativeDecodeControl::resume(original,&mut accepted){Ok(native)=>native,Err((error,original))=>{self.decoding=Some(original);return Err(error.into())}},None=>NativeDecodeControl::new_retained(&mut accepted)};let result=self.params.as_mut().unwrap().advance(&slot.params_json,&mut self.owners.as_mut().unwrap().original_mut().unwrap().props,&mut native,cx);self.decoding=Some(match native.pause(){Ok(paused)=>paused,Err((error,_))=>return Err(error.into())});match result{Ok(true)=>self.phase=5,Ok(false)=>{},Err(PresentedParamsStepFailure::Original(original))=>return Err(original),Err(PresentedParamsStepFailure::Grammar(original))=>self.json_failure=Some(original)}let _=document;return Ok(false)
  }
  if self.phase==5{if !self.params.as_mut().unwrap().close_step(cx)?{return Ok(false)}if !metadata(cx)?{return Ok(false)}self.params=None;self.decoding=None;let props=self.owners.as_ref().unwrap().original().unwrap().props.as_ref().unwrap();if !contract(props,owner){return Err(invalid("accepted media props do not match the complete native transport contract"))}self.coverage=Coverage{body:self.body+1,..Default::default()};self.phase=6;return Ok(false)}
  if self.phase==6{
   let document=tree.document_id(current.id).ok_or_else(||invalid("presented media node document identity is absent"))?;let key=tree.document().and_then(|document_owner|document_owner.record(document)).map(|record|record.key.as_str()).ok_or_else(||invalid("presented media node key is absent"))?;if self.coverage.phase!=6{if !metadata(cx)?{return Ok(false)}self.coverage.step(source,engine,&self.loans,window,self.clip)?;return Ok(false)}let covered=self.coverage.covered;
   let original=PresentedSlotSource{window,node_id:document.0,key,owner,rect:self.rect.into(),clip:self.clip.into(),order:self.owners.as_ref().unwrap().original().unwrap().slots.len()as u32,occluded:self.occluded||covered||!valid_rect(self.rect)||!valid_rect(self.clip)};
   if self.assembly.is_none(){OriginalPresentedSlot::admit(&mut self.assembly,&original,&mut self.owners.as_mut().unwrap().original_mut().unwrap().props,cx)?;return Ok(false)}let assembly=self.assembly.as_mut().unwrap();if self.owners.as_ref().unwrap().original().unwrap().slot.is_none(){if !assembly.advance(&original,cx)?{return Ok(false)}if !assembly.donate(&mut self.owners.as_mut().unwrap().original_mut().unwrap().slot,cx)?{return Ok(false)}return Ok(false)}if !assembly.close_step(cx)?{return Ok(false)}let owners=self.owners.as_mut().unwrap().original_mut().unwrap();if owners.slots.len()==PRESENTED_MEDIA_SLOT_CAPACITY{return Err(invalid("presented media roster exceeded its declared capacity"))}if owners.slots.capacity()==0{let demand=RetirementDemand{capacity_bytes:PRESENTED_MEDIA_SLOT_CAPACITY*std::mem::size_of::<PresentedMediaSlot>(),depth:1,..Default::default()};if !quote(cx,demand){return Ok(false)}let result=owners.slots.try_reserve_exact(PRESENTED_MEDIA_SLOT_CAPACITY);let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:owners.slots.capacity()*std::mem::size_of::<PresentedMediaSlot>(),..Default::default()};let refusal=cx.consume_retained(progress).err();cx.consume_fuel(1);if result.is_err(){return Err({let original=OriginalTurnFailure::from(ValueError::literal(ValueRefusalKind::AllocationFailed,"presented roster destination allocation failed").with_retained_progress(progress));OriginalTurnFailure{receipt_refusal:refusal,context_refusal:None,..original}})}if let Some(refusal)=refusal{return Err(refusal.into())}return Ok(false)}if !metadata(cx)?{return Ok(false)}owners.slots.push(owners.slot.take().unwrap());self.assembly=None;self.phase=7;return Ok(false)
  }
  if self.phase==7{if !metadata(cx)?{return Ok(false)}if let Some(sibling)=node.next_sibling{if self.frontier==64{return Err(invalid("presented media native sibling frontier exceeded"))}self.walk[self.frontier]=Some(Walk{id:sibling,..current});self.frontier+=1}if let Some(child)=node.first_child{if self.frontier==64{return Err(invalid("presented media native child frontier exceeded"))}let origin=tree.child_walk_origin(current.id,(current.x,current.y)).ok_or_else(||invalid("presented media child walk origin is absent"))?;let clip=if node.flags.contains(semio_ui_retained_tree::tree::NodeFlags::CLIPS_CHILDREN){intersect(current.clip,self.rect)}else{current.clip};self.walk[self.frontier]=Some(Walk{id:child,x:origin.0,y:origin.1,clip,depth:current.depth+1,occluded:self.occluded||tree.disclosure_open(current.id)==Some(false)});self.frontier+=1}self.current=None;self.phase=2;return Ok(false)}Err(invalid("presented media producer phase is invalid"))
 }
 fn close_source_step(&mut self,engine:&mut Ui,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.check(cx)?;self.closing=true;
  if let Some(tree)=self.measure_tree.as_mut(){if tree.terminal_is_empty(){if !metadata(cx)?{return Ok(false)}self.measure_tree=None;return Ok(false)}let demand=tree.next_demand()?;let _=semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|tree.close_step(effect))?;return Ok(false)}
  if let Some(projection)=self.measure_projection.as_mut(){if projection.terminal_is_empty(){if !metadata(cx)?{return Ok(false)}self.measure_projection=None;return Ok(false)}let body=cx.retained_grant().maximum_copy_bytes;let demand=projection.next_close_demand(body)?;let _=semio_framework_job::close_original_effect_step(cx,demand,|effect|projection.close_step(body,effect))?;return Ok(false)}
  if !self.measure_projecting.terminal_is_empty(){let body=cx.retained_grant().maximum_copy_bytes;let admission=&mut self.measure_projecting;let demand=admission.close_demand(body)?;let _=semio_framework_job::close_original_effect_step(cx,demand,|effect|admission.close_step(body,effect))?;return Ok(false)}
  if let Some(admission)=self.measure_admission.as_mut(){
   if admission.terminal_is_empty(){if !metadata(cx)?{return Ok(false)}self.measure_admission=None;return Ok(false)}
   if admission.phase()=="ready"{let d=admission.take_output_demand();act(cx,d,|effect|{let step=admission.take_output(&mut self.measure,effect).result?;Ok(((),step.progress()))})?;return Ok(false)}
   if admission.projection_result()==Some(true){let d=admission.discard_projection_demand();act(cx,d,|effect|{let step=admission.discard_projection(effect).result?;Ok(((),step.progress()))})?;return Ok(false)}
   let d=admission.next_return_demand()?;let destination=&mut self.owners.as_mut().and_then(|owners|owners.original_mut()).ok_or_else(||invalid("presented roster owners are retiring"))?.slots;
   act(cx,d,|effect|{let mut returned=None;let step=admission.return_inputs(&mut returned,effect).result?;if let Some((slots,()))=returned{*destination=slots}Ok(((),step.progress()))})?;return Ok(false)
  }
  if let Some(source)=self.measure.as_mut(){if source.terminal_is_empty(){if !metadata(cx)?{return Ok(false)}self.measure=None;return Ok(false)}let body=cx.retained_grant().maximum_copy_bytes;let demand=source.next_close_demand(body)?;let _=semio_framework_job::close_original_effect_step(cx,demand,|effect|source.close_step(body,effect))?;return Ok(false)}
  if let Some(params)=self.params.as_mut(){if !params.close_step(cx)?{return Ok(false)}if !metadata(cx)?{return Ok(false)}self.params=None;self.decoding=None;return Ok(false)}
  if let Some(assembly)=self.assembly.as_mut(){if !assembly.close_step(cx)?{return Ok(false)}if !metadata(cx)?{return Ok(false)}self.assembly=None;return Ok(false)}
  if self.json_failure.is_some(){if let Some(original)=admit_staged(&mut self.json_failure,&mut self.json_place,cx)?{return Err(original)}return Ok(false)}
  if let Some(owner)=self.owners.as_mut(){if !owner.terminal_is_empty(){let bytes=cx.retained_grant().maximum_copy_bytes;let demand=owner.selected_demand(bytes)?;let _=semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(bytes,effect))?;return Ok(false)}}
  for loan in self.loans.iter_mut().flatten(){if !engine.return_presented_tree_source(loan,cx)?{return Ok(false)}}if self.loans.iter().any(Option::is_some){if !metadata(cx)?{return Ok(false)}self.loans=std::array::from_fn(|_|None);return Ok(false)}
  Ok(true)}
 pub fn close_step(&mut self,engine:&mut Ui,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.initial_failure.is_some()||self.compound.is_some(){return self.close_failed_step(engine,cx)}
  match self.close_source_step(engine,cx){Ok(closed)=>Ok(closed),Err(original)=>{self.initial_failure=Some(original);Ok(false)}}
 }
 fn close_failed_step(&mut self,engine:&mut Ui,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.check(cx)?;
  if self.compound.is_some(){if let Some(original)=admit_staged(&mut self.compound,&mut self.compound_place,cx)?{self.initial_failure=Some(original)}return Ok(false)}
  if self.closure_failure.is_some(){if !metadata(cx)?{return Ok(false)}self.compound=Some(semio_framework_job::OriginalClosureFailure{initial:self.initial_failure.take().ok_or_else(||invalid("original media initial failure custody is absent"))?,closure:self.closure_failure.take().unwrap()});return Ok(false)}
  match self.close_source_step(engine,cx){Ok(false)=>Ok(false),Err(original)=>{self.closure_failure=Some(original);Ok(false)},Ok(true)=>{if !metadata(cx)?{return Ok(false)}Err(self.initial_failure.take().ok_or_else(||invalid("original media failure custody was lost before publication"))?)}}
 }
 pub fn terminal_is_empty(&self)->bool{self.initial_failure.is_none()&&self.closure_failure.is_none()&&self.compound.is_none()&&self.measure.is_none()&&self.measure_projection.is_none()&&self.measure_admission.is_none()&&self.measure_projecting.terminal_is_empty()&&self.json_place.terminal_is_empty()&&self.compound_place.terminal_is_empty()&&self.measure_tree.is_none()&&self.params.is_none()&&self.assembly.is_none()&&self.decoding.is_none()&&self.json_failure.is_none()&&self.owners.as_ref().is_none_or(|owner|owner.terminal_is_empty())&&self.loans.iter().all(Option::is_none)}
}

const MEDIA_UNITS_PER_TURN: usize = 256;

fn drive_slice(cx:&mut StepContext<'_>,retirement:bool,mut step:impl FnMut(&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
    for _ in 0..MEDIA_UNITS_PER_TURN {
        let should_yield = if retirement { cx.retirement_should_yield() } else { cx.should_yield() };
        if should_yield {
            break;
        }
        let before = (cx.retained_progress(), cx.fuel_remaining());
        if step(cx)? {
            return Ok(true);
        }
        if before == (cx.retained_progress(), cx.fuel_remaining()) {
            break;
        }
    }
    Ok(false)
}

impl Drop for OriginalPresentedRoster{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original presented roster requires full paid source retirement before Drop")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod original_roster_tests;
