//! 🧵️ Original-Source paid byte access to an actual retained scene lane.
use super::PreparedScenePages;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use std::mem::size_of;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"retained scene lane authority changed")}

/// 🚦️ A funded byte, a retry, or the end of the retained lane.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalSceneLaneRead{Pending,End,Byte(u8)}

/// 🪟️ A lifetime-bound borrow of the exact scene-page owner and one original lane.
pub struct OriginalSceneLane<'a,T:semio_ui_scene::SceneDoc,S>{
 pages:&'a PreparedScenePages<T,S>,index:usize,source:OriginalSourceTurnIdentity,operation:u64,generation:u64,
}
impl<T:semio_ui_scene::SceneDoc,S> OriginalSceneLane<'_,T,S>{
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if cx.original_source_turn_identity()!=Some(self.source)||cx.operation().0!=self.operation||cx.generation().0!=self.generation||cx.is_cancelled(){return Err(invalid().into())}Ok(())}
 /// 📏️ Number of original lane bytes, without copying its payload.
 pub fn len(&self)->usize{self.pages.lanes[self.index].1.len()}
 pub fn is_empty(&self)->bool{self.len()==0}
 /// 🔤️ The immutable declared lane key.
 pub fn key(&self)->&'static str{self.pages.lanes[self.index].0}
 /// 👣️ Reads one byte only after the same original Source funds its copy and work.
 pub fn read_byte(&self,offset:usize,cx:&mut StepContext<'_>)->Result<OriginalSceneLaneRead,OriginalTurnFailure>{
  self.validate(cx)?;
  if offset>=self.len(){return Ok(OriginalSceneLaneRead::End)}
  let demand=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(OriginalSceneLaneRead::Pending)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})?;cx.consume_fuel(1);Ok(OriginalSceneLaneRead::Byte(self.pages.lanes[self.index].1.as_bytes()[offset]))
 }
}
impl<T:semio_ui_scene::SceneDoc,S> PreparedScenePages<T,S>{
 /// 🔢️ The fixed-index lane count, with no lane payload copy.
 pub fn original_lane_count(&self)->usize{self.lanes.len()}
 /// 🔤️ One declared lane key, without inspecting its payload.
 pub fn original_lane_key(&self,index:usize)->Option<&'static str>{self.lanes.get(index).map(|row|row.0)}
 /// 🌱️ Borrows the exact retained pages and matching lane for their original window and pane.
 pub fn borrow_lane_on_original<'a>(&'a self,index:usize,window:&str,pane:&str,lane:&str,cx:&mut StepContext<'_>)->Result<Option<OriginalSceneLane<'a,T,S>>,OriginalTurnFailure>{
  let source=cx.original_source_turn_identity().ok_or_else(invalid)?;cx.original_source_parent()?;
  if cx.is_cancelled()||window.len()>1024||pane.len()>1024||lane.len()>256{return Err(invalid().into())}
  let demand=RetirementDemand{copy_bytes:size_of::<OriginalSceneLane<'a,T,S>>(),depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()<4096||!cx.retained_work_can_enter(demand){return Ok(None)}
  cx.consume_fuel(4096);
  if self.window_id!=window||self.id!=pane||self.lanes.get(index).is_none_or(|row|row.0!=lane){return Err(invalid().into())}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;
  Ok(Some(OriginalSceneLane{pages:self,index,source,operation:cx.operation().0,generation:cx.generation().0}))
 }
}

/// 🧾️ One exact candidate object span; JSON grammar validation is still required.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalSceneRecordSpan{pub start:usize,pub end:usize}
/// 🚦️ A bounded framing turn, a record awaiting handoff, or the end of the lane.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalSceneRecordStep{Pending,Record,Complete}
/// 🪟️ A bounded candidate borrows its original framer and immutable scene owner.
pub struct OriginalSceneRecord<'f,'a,T:semio_ui_scene::SceneDoc,S>{frames:&'f OriginalSceneRecordFrames<'a,T,S>,span:OriginalSceneRecordSpan}
impl<'f,'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneRecord<'f,'a,T,S>{
 pub fn len(&self)->usize{self.span.end-self.span.start}
 pub fn is_empty(&self)->bool{self.len()==0}
 fn json_source(&self)->Result<&str,ValueError>{self.frames.lane.pages.lanes[self.frames.lane.index].1.get(self.span.start..self.span.end).ok_or_else(invalid)}
 /// 🛬️ Admits the existing paid grammar against this exact original candidate.
 pub fn admit_json(&self,limits:semio_framework_pack_json::JsonReadLimits,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<(semio_framework_pack_json::JsonPaidGrammarReceiver<semio_framework_pack_json::Value>,RetainedCloneProgress)>,ValueError>{
  if effect.work_source_turn()!=Some(self.frames.lane.source){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  let source=match self.json_source(){Ok(source)=>source,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}};
  semio_framework_pack_json::JsonPaidGrammarReceiver::admit(source,semio_framework_pack_json::JsonMemberPolicy::Reject,limits,control,effect)
 }
 /// ▶️ Advances the same Source-bound grammar on this exact immutable record.
 pub fn advance_json(&self,session:&mut semio_framework_pack_json::JsonPaidGrammarSession<semio_framework_pack_json::Value>,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_pack_json::JsonPaidSessionStep,semio_framework_pack_json::JsonError>{
  if effect.work_source_turn()!=Some(self.frames.lane.source)||session.source_turn()!=Some(self.frames.lane.source){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid().into()),work:0}}
  let source=match self.json_source(){Ok(source)=>source,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
  if let Err(error)=session.validate_source(source){return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}
  session.advance(source,control,effect)
 }
 /// 📤️ Takes a validated parsed value only from the session bound to this exact record.
 pub fn take_json(&self,session:&mut semio_framework_pack_json::JsonPaidGrammarSession<semio_framework_pack_json::Value>,output:&mut Option<semio_framework_pack_json::Value>,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  if effect.work_source_turn()!=Some(self.frames.lane.source)||session.source_turn()!=Some(self.frames.lane.source){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  let source=match self.json_source(){Ok(source)=>source,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}};
  if let Err(error)=session.validate_source(source){return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
  session.take_output_into(output,control,effect)
 }
 /// 🧾️ Moves this exact parsed record into a Source-bound meshId comparison.
 fn take_mesh_match<'r,'k>(&'r self,key:&'k semio_ui_contract::UiText,session:&mut semio_framework_pack_json::JsonPaidGrammarSession<semio_framework_pack_json::Value>,output:&mut Option<OriginalSceneRecordMeshMatch<'r,'k,'f,'a,T,S>>,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  let boundary=effect.performed_boundary();let result=(||{
   if effect.work_source_turn()!=Some(self.frames.lane.source)||session.source_turn()!=Some(self.frames.lane.source)||output.is_some()||key.is_empty()||session.member_policy()!=Some(semio_framework_pack_json::JsonMemberPolicy::Reject){return Err(invalid())}
   let source=self.json_source()?;session.validate_source(source)?;let (mut demand,work)=session.slot_handoff_demand()?.ok_or_else(invalid)?;
   let extra=size_of::<Option<OriginalSceneRecordMeshMatch<'r,'k,'f,'a,T,S>>>()+size_of::<Option<(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>)>>();demand.copy_bytes=demand.copy_bytes.checked_add(extra).ok_or_else(invalid)?;let work=work.checked_add(2).ok_or_else(invalid)?;
   if effect.grant().maximum_items==0||!effect.funds(demand,work)?{return Ok(None)}control.checkpoint()?;if !effect.performed(2)?{return Ok(None)}
   let mut grant=effect.grant();grant.maximum_copy_bytes-=extra;let mut value=None;let mut nested=effect.nested(grant);let turn=session.take_output_into(&mut value,control,&mut nested);let Some(mut progress)=turn.result? else{return Ok(None)};
   progress.copied_bytes=progress.copied_bytes.checked_add(extra).ok_or_else(invalid)?;
   *output=Some(OriginalSceneRecordMeshMatch{record:self,key,value:semio_framework_value::retirement::controlled::ControlledRetirement::retain(value.ok_or_else(invalid)?),member:0,offset:0,comparing:false,matched:false,complete:false,issued:false,issuer:Some((control.ledger_identity(),control.retirement_recipient_identity()))});Ok(Some(progress))
  })();match effect.performed_since(boundary){Ok(work)=>semio_framework_value::RetainedWorkOutcome{result,work},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
 }
 /// 👣️ Reads a paid original byte within this exact candidate.
 pub fn read_byte(&self,offset:usize,cx:&mut StepContext<'_>)->Result<OriginalSceneLaneRead,OriginalTurnFailure>{if offset>=self.len(){self.frames.lane.validate(cx)?;return Ok(OriginalSceneLaneRead::End)}self.frames.lane.read_byte(self.span.start+offset,cx)}
}
/// 🔎️ Owns one validated parsed record and compares its meshId without cloning it.
pub struct OriginalSceneRecordMeshMatch<'r,'k,'f,'a,T:semio_ui_scene::SceneDoc,S>{
 record:&'r OriginalSceneRecord<'f,'a,T,S>,key:&'k semio_ui_contract::UiText,value:semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::Value>,member:usize,offset:usize,comparing:bool,matched:bool,complete:bool,issued:bool,issuer:Option<(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>)>,
}
impl<'r,'k,'f,'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneRecordMeshMatch<'r,'k,'f,'a,T,S>{
 /// 👣️ Scans one object member or one value byte under the original Source.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{
  self.record.frames.lane.validate(cx)?;if self.complete{return Ok(Some(self.matched))}
  let demand=RetirementDemand{copy_bytes:size_of::<usize>()*2+2,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()<8||!cx.retained_work_can_enter(demand){return Ok(None)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(8);
  let value=self.value.original().ok_or_else(invalid)?;let Some(object)=value.as_object()else{self.complete=true;return Ok(Some(false))};
  let Some((name,value))=object.member_at(self.member)else{self.complete=true;return Ok(Some(self.matched))};
  if !self.comparing{if name!="meshId"{self.member+=1;return Ok(None)}let Some(value)=value.as_str()else{self.member+=1;return Ok(None)};if value.len()!=self.key.len(){self.member+=1;return Ok(None)}self.offset=0;self.comparing=true;return Ok(None)}
  let value=value.as_str().ok_or_else(invalid)?;if value.as_bytes()[self.offset]!=self.key.as_str().as_bytes()[self.offset]{self.comparing=false;self.member+=1;return Ok(None)}
  self.offset+=1;if self.offset==value.len(){self.matched=true;self.comparing=false;self.member+=1;}Ok(None)
 }
 /// 🧾️ Issues one record receipt only after matching and paid parsed-value retirement.
 pub fn take_receipt(&mut self,output:&mut Option<OriginalSceneInstanceRecordReceipt<'a,'k,T,S>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.record.frames.lane.validate(cx)?;if !self.complete||!self.value.terminal_is_empty()||self.issued||output.is_some(){return Err(invalid().into())}
  let copy=size_of::<Option<OriginalSceneInstanceRecordReceipt<'a,'r,T,S>>>()+size_of::<bool>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);
  let lane=&self.record.frames.lane;*output=Some(OriginalSceneInstanceRecordReceipt{pages:lane.pages,lane:lane.index,span:self.record.span,key:self.key,source:lane.source,operation:lane.operation,generation:lane.generation,matched:self.matched});self.issued=true;Ok(true)
 }
 /// ♻️ Retires the parsed value under the same original Source.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.issuer.is_some(){return Err(invalid().into())}
  if cx.original_source_turn_identity()!=Some(self.record.frames.lane.source)||cx.operation().0!=self.record.frames.lane.operation||cx.generation().0!=self.record.frames.lane.generation{return Err(invalid().into())}
  cx.with_original_retirement(|cx|{if self.value.terminal_is_empty(){return Ok(true)}let body=cx.retained_grant().maximum_copy_bytes;let demand=self.value.next_demand(body)?;if cx.retirement_should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}semio_framework_job::close_original_source_effect_step(cx,demand,|effect|self.value.step(body,effect))?;Ok(false)})
 }
 pub fn terminal_is_empty(&self)->bool{self.value.terminal_is_empty()}
}
/// 🧵️ Frames a top-level instance array without copying any original lane bytes.
pub struct OriginalSceneRecordFrames<'a,T:semio_ui_scene::SceneDoc,S>{
 lane:OriginalSceneLane<'a,T,S>,offset:usize,start:usize,stack:[u8;64],depth:usize,state:u8,string:bool,escape:bool,record:Option<OriginalSceneRecordSpan>,
}
impl<'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneRecordFrames<'a,T,S>{
 /// 🌱️ Moves the original lane borrow into a paid, fixed-depth framing cursor.
 pub fn admit(lane:&mut Option<OriginalSceneLane<'a,T,S>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let original=lane.as_ref().ok_or_else(invalid)?;original.validate(cx)?;if output.is_some(){return Err(invalid().into())}
  let copy=size_of::<Option<Self>>()+size_of::<Option<OriginalSceneLane<'a,T,S>>>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);
  *output=Some(Self{lane:lane.take().expect("validated lane"),offset:0,start:0,stack:[0;64],depth:0,state:0,string:false,escape:false,record:None});Ok(true)
 }
 fn refuse(&mut self)->OriginalTurnFailure{self.state=7;invalid().into()}
 /// 🪟️ Borrows the same retained lane for a separately funded JSON grammar.
 pub fn lane(&self)->&OriginalSceneLane<'a,T,S>{&self.lane}
 /// 👣️ Consumes one original byte while preserving exact JSON string and nesting boundaries.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<OriginalSceneRecordStep,OriginalTurnFailure>{
  self.lane.validate(cx)?;if self.state==7{return Err(self.refuse())}if self.record.is_some(){return Ok(OriginalSceneRecordStep::Record)}if self.state==6{return Ok(OriginalSceneRecordStep::Complete)}
  let demand=RetirementDemand{copy_bytes:size_of::<Self>()+1,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(OriginalSceneRecordStep::Pending)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
  if self.offset==self.lane.len(){if self.state==5{self.state=6;return Ok(OriginalSceneRecordStep::Complete)}return Err(self.refuse())}
  let byte=self.lane.pages.lanes[self.lane.index].1.as_bytes()[self.offset];let position=self.offset;self.offset+=1;let white=matches!(byte,b' '|b'\t'|b'\r'|b'\n');
  match self.state{
   0=>{if white{}else if byte==b'['{self.state=1}else{return Err(self.refuse())}},
   1|2=>{if white{}else if byte==b']'&&self.state==1{self.state=5}else if byte==b'{'{self.start=position;self.stack[0]=b'}';self.depth=1;self.state=3}else{return Err(self.refuse())}},
   3=>{if self.string{if self.escape{self.escape=false}else if byte==b'\\'{self.escape=true}else if byte==b'"'{self.string=false}else if byte<0x20{return Err(self.refuse())}}else{match byte{b'"'=>self.string=true,b'{'|b'['=>{if self.depth==self.stack.len(){return Err(self.refuse())}self.stack[self.depth]=if byte==b'{'{b'}'}else{b']'};self.depth+=1},b'}'|b']'=>{if self.depth==0||self.stack[self.depth-1]!=byte{return Err(self.refuse())}self.depth-=1;if self.depth==0{self.record=Some(OriginalSceneRecordSpan{start:self.start,end:self.offset});self.state=4;return Ok(OriginalSceneRecordStep::Record)}},_=>{}}}},
   4=>{if white{}else if byte==b','{self.state=2}else if byte==b']'{self.state=5}else{return Err(self.refuse())}},
   5=>{if !white{return Err(self.refuse())}},_=>return Err(self.refuse()),
  }Ok(OriginalSceneRecordStep::Pending)
 }
 /// 🪟️ Borrows the pending candidate without allowing its framer to advance.
 pub fn borrow_record<'f>(&'f self,cx:&mut StepContext<'_>)->Result<Option<OriginalSceneRecord<'f,'a,T,S>>,OriginalTurnFailure>{
  self.lane.validate(cx)?;let span=self.record.ok_or_else(invalid)?;let copy=size_of::<OriginalSceneRecord<'f,'a,T,S>>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(None)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);Ok(Some(OriginalSceneRecord{frames:self,span}))
 }
 /// 📤️ Returns the exact candidate range; the caller must validate it with the JSON grammar.
 pub fn take(&mut self,output:&mut Option<OriginalSceneRecordSpan>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lane.validate(cx)?;if output.is_some()||self.record.is_none(){return Err(invalid().into())}let copy=2*size_of::<Option<OriginalSceneRecordSpan>>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);*output=self.record.take();Ok(true)
 }
}

/// 🧾️ A single non-forgeable result for one exact grammar-validated scene record.
pub struct OriginalSceneInstanceRecordReceipt<'a,'k,T:semio_ui_scene::SceneDoc,S>{
 pages:&'a PreparedScenePages<T,S>,lane:usize,span:OriginalSceneRecordSpan,key:&'k semio_ui_contract::UiText,source:OriginalSourceTurnIdentity,operation:u64,generation:u64,matched:bool,
}
/// 🚦️ Lane proof awaits a record, another paid turn, or its final semantic result.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalSceneInstanceProofStep{Pending,Record,Complete{matched:bool,records:u64}}
/// 🧾️ A completed positive instance-lane result bound to exact pages, key and Source.
pub struct OriginalSceneInstanceLaneWitness<'a,'k,T:semio_ui_scene::SceneDoc,S>{pages:&'a PreparedScenePages<T,S>,lane:usize,key:&'k semio_ui_contract::UiText,source:OriginalSourceTurnIdentity,operation:u64,generation:u64,records:u64}
impl<T:semio_ui_scene::SceneDoc,S> OriginalSceneInstanceLaneWitness<'_,'_,T,S>{
 /// 🪪️ Checks the exact retained pages, borrowed key and original Source.
 pub fn matches(&self,pages:&PreparedScenePages<T,S>,key:&semio_ui_contract::UiText,cx:&StepContext<'_>)->Result<bool,OriginalTurnFailure>{if cx.original_source_turn_identity()!=Some(self.source)||cx.operation().0!=self.operation||cx.generation().0!=self.generation||cx.is_cancelled(){return Err(invalid().into())}Ok(std::ptr::eq(self.pages,pages)&&std::ptr::eq(self.key,key)&&self.pages.lanes.get(self.lane).is_some_and(|row|row.0=="framework.scene.world3d.instances"))}
 pub fn records(&self)->u64{self.records}
}
/// 🧳️ Holds the exact framed lane until every candidate has a grammar-bound result.
pub struct OriginalSceneInstanceLaneProof<'a,'k,T:semio_ui_scene::SceneDoc,S>{
 frames:OriginalSceneRecordFrames<'a,T,S>,key:&'k semio_ui_contract::UiText,pending:Option<OriginalSceneInstanceRecordReceipt<'a,'k,T,S>>,span:Option<OriginalSceneRecordSpan>,found:bool,records:u64,complete:bool,issued:bool,
}
impl<'a,'k,T:semio_ui_scene::SceneDoc,S> OriginalSceneInstanceLaneProof<'a,'k,T,S>{
 /// 🌱️ Binds the exact framed World3D instance lane, mounted window and borrowed key.
 pub fn admit(frames:&mut Option<OriginalSceneRecordFrames<'a,T,S>>,key:&'k semio_ui_contract::UiText,window:&str,pane:&str,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let original=frames.as_ref().ok_or_else(invalid)?;original.lane.validate(cx)?;
  if output.is_some()||key.is_empty()||window.len()>1024||pane.len()>1024||original.offset!=0||original.state!=0||original.record.is_some()||original.depth!=0{return Err(invalid().into())}
  let copy=size_of::<Option<Self>>()+size_of::<Option<OriginalSceneRecordFrames<'a,T,S>>>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()<4096||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_fuel(4096);
  if original.lane.key()!="framework.scene.world3d.instances"||original.lane.pages.window_id!=window||original.lane.pages.id!=pane{return Err(invalid().into())}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;
  *output=Some(Self{frames:frames.take().expect("validated frames"),key,pending:None,span:None,found:false,records:0,complete:false,issued:false});Ok(true)
 }
 /// 📤️ Issues the positive witness once, only after complete lane validation.
 pub fn take_witness(&mut self,output:&mut Option<OriginalSceneInstanceLaneWitness<'a,'k,T,S>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.frames.lane.validate(cx)?;if !self.complete||!self.found||self.issued||output.is_some(){return Err(invalid().into())}
  let copy=size_of::<Option<OriginalSceneInstanceLaneWitness<'a,'k,T,S>>>()+size_of::<bool>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);let lane=&self.frames.lane;*output=Some(OriginalSceneInstanceLaneWitness{pages:lane.pages,lane:lane.index,key:self.key,source:lane.source,operation:lane.operation,generation:lane.generation,records:self.records});self.issued=true;Ok(true)
 }
 /// 🪟️ Borrows only the current framed record for the paid JSON grammar.
 pub fn borrow_record<'f>(&'f self,cx:&mut StepContext<'_>)->Result<Option<OriginalSceneRecord<'f,'a,T,S>>,OriginalTurnFailure>{
  if self.pending.is_some()||self.complete{return Err(invalid().into())}self.frames.borrow_record(cx)
 }
 /// 📥️ Accepts only the one issued result for this exact lane, span, key and Source.
 pub fn accept(&mut self,receipt:&mut Option<OriginalSceneInstanceRecordReceipt<'a,'k,T,S>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.frames.lane.validate(cx)?;let original=receipt.as_ref().ok_or_else(invalid)?;let lane=&self.frames.lane;
  if self.complete||self.pending.is_some()||self.span.is_some()||self.frames.record!=Some(original.span)||!std::ptr::eq(original.pages,lane.pages)||original.lane!=lane.index||!std::ptr::eq(original.key,self.key)||original.source!=lane.source||original.operation!=lane.operation||original.generation!=lane.generation{return Err(invalid().into())}
  let copy=2*size_of::<Option<OriginalSceneInstanceRecordReceipt<'a,'k,T,S>>>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);self.pending=receipt.take();Ok(true)
 }
 /// 👣️ Drives the actual lane and issues a result only after every record was accepted.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<OriginalSceneInstanceProofStep,OriginalTurnFailure>{
  self.frames.lane.validate(cx)?;if self.complete{return Ok(OriginalSceneInstanceProofStep::Complete{matched:self.found,records:self.records})}
  if self.pending.is_some(){
   if self.span.is_none(){self.frames.take(&mut self.span,cx)?;return Ok(OriginalSceneInstanceProofStep::Pending)}
   let next=self.records.checked_add(1).ok_or_else(invalid)?;let copy=size_of::<Option<OriginalSceneInstanceRecordReceipt<'a,'k,T,S>>>()+size_of::<Option<OriginalSceneRecordSpan>>()+size_of::<u64>()+size_of::<bool>();let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
   if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(OriginalSceneInstanceProofStep::Pending)}
   let receipt=self.pending.as_ref().ok_or_else(invalid)?;if self.span!=Some(receipt.span){return Err(invalid().into())}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);
   self.found|=receipt.matched;self.records=next;self.pending.take();self.span.take();return Ok(OriginalSceneInstanceProofStep::Pending)
  }
  match self.frames.advance(cx)?{OriginalSceneRecordStep::Pending=>Ok(OriginalSceneInstanceProofStep::Pending),OriginalSceneRecordStep::Record=>Ok(OriginalSceneInstanceProofStep::Record),OriginalSceneRecordStep::Complete=>{let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(OriginalSceneInstanceProofStep::Pending)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);self.complete=true;Ok(OriginalSceneInstanceProofStep::Complete{matched:self.found,records:self.records})}}
 }
}

#[cfg(test)]
#[path="native-scene-match-tests.rs"]
mod match_tests;

/// 🧳️ Owns the genuine decoder recipient and paid grammar for one original scene record.
pub struct OriginalSceneRecordGrammar<'r,'f,'a,T:semio_ui_scene::SceneDoc,S>{
 record:&'r OriginalSceneRecord<'f,'a,T,S>,limits:semio_framework_pack_json::JsonReadLimits,issuer:Option<(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>)>,
 source:semio_framework_pack_json_output_receiving::OriginalJsonOutputSource<semio_framework_value::DslValue>,
 receiver:semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarReceiver<semio_framework_pack_json::Value>>,
 session:semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pack_json::JsonPaidGrammarSession<semio_framework_pack_json::Value>>,
}
/// 🚦️ One native decoder turn, a retry, or a completely validated record.
pub enum OriginalSceneGrammarStep{
 Pending,
 Setup(semio_framework_pack_json_output_receiving::OriginalJsonOutputOutcome),
 Parse(semio_framework_job_native_decode::OriginalNativeDecodeOutcome<semio_framework_value::RetainedCloneStep,semio_framework_pack_json::JsonError>),
 Ready,
 Published,
 Fault,
}
/// 📪️ One paid decoder retirement turn.
pub enum OriginalSceneGrammarClose{
 Owner(Option<semio_framework_job_native_decode::OriginalNativeDecodeOutcome<semio_framework_value::RetainedCloneStep>>),
 Source(semio_framework_pack_json_output_receiving::OriginalJsonOutputClose),
}
impl<'r,'f,'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneRecordGrammar<'r,'f,'a,T,S>{
 /// 🌱️ Admits fixed inline custody only after the actual source pays for it.
 pub fn admit(record:&'r OriginalSceneRecord<'f,'a,T,S>,limits:semio_framework_pack_json::JsonReadLimits,maximum_owned_bytes:usize,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  record.frames.lane.validate(cx)?;if output.is_some()||maximum_owned_bytes==0{return Err(invalid().into())}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
  *output=Some(Self{record,limits,issuer:None,source:semio_framework_pack_json_output_receiving::OriginalJsonOutputSource::new(semio_framework_job_native_decode::OriginalNativeDecodePolicy{maximum_owned_bytes},limits),receiver:semio_framework_value::retirement::controlled::ControlledRetirement::empty(),session:semio_framework_value::retirement::controlled::ControlledRetirement::empty()});Ok(true)
 }
 /// ▶️ Drives the real strict decoder on the unchanged original span; returned receipts remain caller-owned.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<OriginalSceneGrammarStep,OriginalTurnFailure>{
  self.record.frames.lane.validate(cx)?;let input=self.record.json_source()?;
  if let Some(session)=self.session.original(){return match session.phase(){
   "ready"=>Ok(OriginalSceneGrammarStep::Ready),"published"=>Ok(OriginalSceneGrammarStep::Published),"fault"=>Ok(OriginalSceneGrammarStep::Fault),
   _=>Ok(match self.source.paid_session_advance(input,&mut self.session,cx)?{Some(outcome)=>OriginalSceneGrammarStep::Parse(outcome),None=>OriginalSceneGrammarStep::Pending})}}
  if self.receiver.original().is_some(){return Ok(match self.source.paid_session_step(&mut self.receiver,&mut self.session,cx)?{Some(outcome)=>OriginalSceneGrammarStep::Setup(outcome),None=>OriginalSceneGrammarStep::Pending})}
  Ok(match self.source.paid_receiver_step(input,semio_framework_pack_json::JsonMemberPolicy::Reject,self.limits,&mut self.receiver,cx)?{Some(outcome)=>OriginalSceneGrammarStep::Setup(outcome),None=>OriginalSceneGrammarStep::Pending})
 }
 /// 🪡️ Moves the validated value into the exact record/key matcher under this decoder's recipient.
 pub fn take_match<'k>(&mut self,key:&'k semio_ui_contract::UiText,output:&mut Option<OriginalSceneRecordMeshMatch<'r,'k,'f,'a,T,S>>,cx:&mut StepContext<'_>)->Result<Option<semio_framework_job_native_decode::OriginalNativeDecodeOutcome<semio_framework_value::RetainedCloneStep>>,OriginalTurnFailure>{
  self.record.frames.lane.validate(cx)?;let session=self.session.original_mut().ok_or_else(invalid)?;let record=self.record;let issuer=&mut self.issuer;
  self.source.receive_effect_step(cx,|control,effect|{let grant=effect.grant();let turn=record.take_mesh_match(key,session,output,control,effect);if matches!(&turn.result,Ok(Some(_))){*issuer=Some((control.ledger_identity(),control.retirement_recipient_identity()))}let value=turn.result.map(|progress|match progress{Some(progress)=>semio_framework_value::RetainedCloneStep::Complete(progress),None=>semio_framework_value::RetainedCloneStep::Progress(Default::default())});let progress=value.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());semio_framework_job_native_decode::OriginalNativeDecodeIssued{value,grant,progress,work:u64::try_from(turn.work).unwrap_or(u64::MAX)}})
 }
 /// ♻️ Returns the parsed value through the same actual decoder recipient before yielding its receipt.
 pub fn close_match<'k>(&mut self,matcher:&mut OriginalSceneRecordMeshMatch<'r,'k,'f,'a,T,S>,cx:&mut StepContext<'_>)->Result<Option<semio_framework_job_native_decode::OriginalNativeDecodeOutcome<semio_framework_value::RetainedCloneStep>>,OriginalTurnFailure>{
  if self.issuer.is_none()||self.issuer!=matcher.issuer||!std::ptr::eq(matcher.record,self.record)||cx.original_source_turn_identity()!=Some(self.record.frames.lane.source){return Err(invalid().into())}
  if matcher.value.terminal_is_empty(){return cx.with_original_retirement(|cx|{let demand=RetirementDemand{copy_bytes:std::mem::size_of_val(&self.issuer),depth:1,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(None)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);self.issuer=None;Ok(None)})}
  self.source.close_owned_step(&mut matcher.value,cx)
 }
 /// 🪪️ Reports whether the matched value has returned to this decoder recipient.
 pub fn matcher_released(&self)->bool{self.issuer.is_none()}
 /// 📪️ Returns a caller-held native outcome or other owned payload to this actual decoder recipient.
 pub fn close_owned<U:semio_framework_value::retirement::RetireOwned>(&mut self,owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<U>,cx:&mut StepContext<'_>)->Result<Option<semio_framework_job_native_decode::OriginalNativeDecodeOutcome<semio_framework_value::RetainedCloneStep>>,OriginalTurnFailure>{
  if cx.original_source_turn_identity()!=Some(self.record.frames.lane.source){return Err(invalid().into())}self.source.close_owned_step(owner,cx)
 }
 /// 🧹️ Retires partial grammar and then the original decoder recipient, including cancellation.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<OriginalSceneGrammarClose,OriginalTurnFailure>{
  if cx.original_source_turn_identity()!=Some(self.record.frames.lane.source)||self.issuer.is_some(){return Err(invalid().into())}
  if !self.session.terminal_is_empty(){return Ok(OriginalSceneGrammarClose::Owner(self.source.close_owned_step(&mut self.session,cx)?))}
  if !self.receiver.terminal_is_empty(){return Ok(OriginalSceneGrammarClose::Owner(self.source.close_owned_step(&mut self.receiver,cx)?))}
  Ok(OriginalSceneGrammarClose::Source(self.source.close_step(cx)?))
 }
 pub fn terminal_is_empty(&self)->bool{self.issuer.is_none()&&self.session.terminal_is_empty()&&self.receiver.terminal_is_empty()&&self.source.terminal_is_empty()}
}

/// 🏷️ Reconstructs one actual scene segment's resource address one original byte per turn.
pub struct OriginalSceneResourceCursor<'l,'a,T:semio_ui_scene::SceneDoc,S>{
 lane:&'l OriginalSceneLane<'a,T,S>,segment:usize,scan:usize,ordinal:usize,remaining:usize,digits:[u8;20],digit_count:usize,
 phase:u8,at:usize,owner:u64,digest:u64,result:Option<super::window_resource::WindowResource>,taken:bool,
}
impl<'l,'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneResourceCursor<'l,'a,T,S>{
 /// 🌱️ Binds to an actual retained segment and original Source without copying its payload or path.
 pub fn admit(lane:&'l OriginalSceneLane<'a,T,S>,segment:usize,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  lane.validate(cx)?;let part=lane.pages.segments.get(segment).ok_or_else(invalid)?;let payload=&lane.pages.lanes[lane.index].1;
  if output.is_some()||part.lane!=lane.index||part.start>=part.end||part.end>payload.len()||part.end-part.start>super::window_resource::WINDOW_RESOURCE_MAX_BYTES||!payload.is_char_boundary(part.start)||!payload.is_char_boundary(part.end){return Err(invalid().into())}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
  *output=Some(Self{lane,segment,scan:segment,ordinal:0,remaining:0,digits:[0;20],digit_count:0,phase:0,at:0,owner:0xcbf2_9ce4_8422_2325,digest:0xcbf2_9ce4_8422_2325,result:None,taken:false});Ok(true)
 }
 fn hash(value:&mut u64,byte:u8){*value=(*value^u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)}
 /// 👣️ Pays for one predecessor inspection, decimal digit, original byte, or phase transition.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lane.validate(cx)?;if self.taken{return Err(invalid().into())}if self.result.is_some(){return Ok(true)}
  let demand=RetirementDemand{copy_bytes:size_of::<Self>()+1,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
  let pages=self.lane.pages;let part=&pages.segments[self.segment];
  match self.phase{
   0=>{if self.scan>0&&pages.segments[self.scan-1].lane==self.lane.index{self.scan-=1;self.ordinal+=1}else{self.remaining=self.ordinal;self.phase=1}},
   1=>{if self.digit_count>=self.digits.len(){return Err(invalid().into())}self.digits[self.digit_count]=b'0'+(self.remaining%10)as u8;self.digit_count+=1;self.remaining/=10;if self.remaining==0{self.phase=2;self.at=0}},
   2=>{if let Some(&byte)=pages.window_id.as_bytes().get(self.at){Self::hash(&mut self.owner,byte);self.at+=1}else{self.phase=3}},
   3=>{Self::hash(&mut self.owner,0);self.phase=4;self.at=0},
   4=>{if let Some(&byte)=pages.id.as_bytes().get(self.at){Self::hash(&mut self.owner,byte);self.at+=1}else{self.phase=5}},
   5=>{Self::hash(&mut self.owner,b'/');self.phase=6;self.at=0},
   6=>{if let Some(&byte)=self.lane.key().as_bytes().get(self.at){Self::hash(&mut self.owner,byte);self.at+=1}else{self.phase=7}},
   7=>{Self::hash(&mut self.owner,b'/');self.phase=8;self.at=0},
   8=>{if self.at<self.digit_count{Self::hash(&mut self.owner,self.digits[self.digit_count-1-self.at]);self.at+=1}else{self.phase=9;self.at=part.start}},
   9=>{if self.at<part.end{Self::hash(&mut self.digest,pages.lanes[self.lane.index].1.as_bytes()[self.at]);self.at+=1}else{self.phase=10}},
   10=>{let resource=super::window_resource::WindowResource{owner:self.owner,digest:self.digest,bytes:u32::try_from(part.end-part.start).map_err(|_|invalid())?};if resource!=part.resource{return Err(invalid().into())}self.result=Some(resource)},
   _=>return Err(invalid().into()),
  }Ok(self.result.is_some())
 }
 /// 📦️ Transfers the exact computed address after its original segment has verified it.
 pub fn take(&mut self,output:&mut Option<super::window_resource::WindowResource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lane.validate(cx)?;if self.taken||output.is_some(){return Err(invalid().into())}if self.result.is_none(){return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<super::window_resource::WindowResource>>()*2,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);*output=self.result.take();self.taken=true;Ok(true)
 }
}

/// 🪪️ Incrementally constructs the scene spine's exact full-lane FNV digest.
pub struct OriginalSceneLaneDigest<'l,'a,T:semio_ui_scene::SceneDoc,S>{lane:&'l OriginalSceneLane<'a,T,S>,offset:usize,hash:u64,taken:bool}
impl<'l,'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneLaneDigest<'l,'a,T,S>{
 /// 🌱️ Binds fixed digest state to the actual original lane and Source.
 pub fn admit(lane:&'l OriginalSceneLane<'a,T,S>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  lane.validate(cx)?;if output.is_some(){return Err(invalid().into())}let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);*output=Some(Self{lane,offset:0,hash:0xcbf2_9ce4_8422_2325,taken:false});Ok(true)
 }
 /// 👣️ Hashes at most one original byte after its actual Source pays for the work.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lane.validate(cx)?;if self.taken{return Err(invalid().into())}if self.offset==self.lane.len(){return Ok(true)}let demand=RetirementDemand{copy_bytes:size_of::<u64>()+size_of::<usize>()+1,depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);let byte=self.lane.pages.lanes[self.lane.index].1.as_bytes()[self.offset];self.hash=(self.hash^u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);self.offset+=1;Ok(self.offset==self.lane.len())
 }
 /// 📦️ Emits the exact fixed-width lowercase digest without allocating a string.
 pub fn take(&mut self,output:&mut Option<[u8;16]>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lane.validate(cx)?;if self.taken||output.is_some(){return Err(invalid().into())}if self.offset!=self.lane.len(){return Ok(false)}let demand=RetirementDemand{copy_bytes:size_of::<Option<[u8;16]>>()+size_of::<bool>(),depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()<16||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(16);let mut text=[0;16];let digits=b"0123456789abcdef";for (i,byte) in text.iter_mut().enumerate(){*byte=digits[((self.hash>>((15-i)*4))&15)as usize]}*output=Some(text);self.taken=true;Ok(true)
 }
}

pub type OriginalScenePagedText=semio_framework_value::paged::PagedUtf8<{usize::MAX}>;
type OriginalScenePagedLease=semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::retirement::arc_custody::ArcLease<OriginalScenePagedText>>;
/// 🧳️ Holds a paid paged copy of one exact original scene lane under its original Source.
pub struct OriginalSceneLaneCopy<'l,'a,T:semio_ui_scene::SceneDoc,S>{
 lane:&'l OriginalSceneLane<'a,T,S>,owner:Option<OriginalScenePagedLease>,append:semio_framework_value::paged::PagedUtf8AppendCursor,closing:bool,
}
impl<'l,'a,T:semio_ui_scene::SceneDoc,S> OriginalSceneLaneCopy<'l,'a,T,S>{
 /// 🌱️ Admits fixed custody before allocating a page or copying the lane.
 pub fn admit(lane:&'l OriginalSceneLane<'a,T,S>,maximum_bytes:usize,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  lane.validate(cx)?;if output.is_some()||lane.len()>maximum_bytes{return Err(invalid().into())}let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);*output=Some(Self{lane,owner:None,append:Default::default(),closing:false});Ok(true)
 }
 fn backing_demand()->Result<RetirementDemand,ValueError>{let mut demand=semio_framework_value::retirement::allocation_return::shared_uninitialized_demand::<OriginalScenePagedText>()?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<OriginalScenePagedText>()+size_of::<Option<OriginalScenePagedLease>>()).ok_or_else(invalid)?;Ok(demand)}
 /// 👣️ Allocates genuine stable page custody, then copies one funded UTF-8 chunk per turn.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lane.validate(cx)?;if self.closing{return Err(invalid().into())}if self.append.complete{return Ok(true)}
  if self.owner.is_none(){
   let demand=Self::backing_demand()?;if cx.should_yield()||cx.fuel_remaining()<2||!cx.retained_work_can_enter(demand){return Ok(false)}let grant=cx.retained_grant();
   let Some((turn,_))=cx.with_original_source_effect(grant,|_,effect|{let before=effect.performed_boundary();let result:Result<_,ValueError>=(||{if !effect.funds(demand,2)?{return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}let mut target=None;let turn=semio_framework_value::retirement::allocation_return::try_uninitialized_arc_into::<OriginalScenePagedText>(&mut target,effect);let mut progress=turn.result?.progress();let Some(mut target)=target else{return Ok(semio_framework_value::RetainedCloneStep::Progress(progress))};assert!(effect.performed(1).expect("sealed page birth work"));std::sync::Arc::get_mut(&mut target).expect("new page backing is unique").write(OriginalScenePagedText::new());let target=unsafe{target.assume_init()};self.owner=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(semio_framework_value::retirement::arc_custody::ArcLease::new(target)));progress.copied_bytes=demand.copy_bytes;Ok(semio_framework_value::RetainedCloneStep::Progress(progress))})();semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same page birth receipt")}})? else{return Ok(false)};semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)
  }
  let owner=self.owner.as_mut().and_then(|owner|owner.original_mut()).and_then(|lease|lease.0.as_mut()).and_then(std::sync::Arc::get_mut).ok_or_else(invalid)?;let input=&self.lane.pages.lanes[self.lane.index].1;let body=cx.retained_grant().maximum_copy_bytes;let demand=self.append.next_advance_demand(input,owner,body)?;let work=self.append.next_advance_work_demand(input,owner)?;
  if cx.should_yield()||cx.fuel_remaining()<work||!cx.retained_work_can_enter(demand){return Ok(false)}let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_source_effect(grant,|_,effect|self.append.advance_funded(input,owner,body,effect))? else{return Ok(false)};semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(self.append.complete)
 }
 /// 📖️ Borrows the genuine paid output only after the full original lane has copied.
 pub fn output(&self,cx:&StepContext<'_>)->Result<Option<&OriginalScenePagedText>,OriginalTurnFailure>{self.lane.validate(cx)?;if !self.append.complete||self.closing{return Ok(None)}Ok(self.owner.as_ref().and_then(|owner|owner.original()).and_then(|lease|lease.0.as_deref()))}
 /// ♻️ Returns append fragments and the actual paged backing, even after cancellation.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.original_source_turn_identity()!=Some(self.lane.source)||cx.operation().0!=self.lane.operation||cx.generation().0!=self.lane.generation{return Err(invalid().into())}
  cx.with_original_retirement(|cx|{
   if !self.closing{let demand=RetirementDemand{copy_bytes:3*size_of::<bool>(),depth:1,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);self.closing=true;self.append.begin_close();return Ok(false)}
   if !self.append.terminal_is_empty(){let body=cx.retained_grant().maximum_copy_bytes;let demand=RetirementDemand{copy_bytes:self.append.next_close_copy_byte_demand()?,capacity_bytes:self.append.next_close_capacity_byte_demand(body)?,release_bytes:self.append.next_close_release_byte_demand()?,depth:self.append.next_depth_demand()?};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}semio_framework_job::close_original_source_effect_step(cx,demand,|effect|self.append.close_step(body,effect))?;return Ok(false)}
   if let Some(owner)=self.owner.as_mut(){if !owner.terminal_is_empty(){let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;if cx.retirement_should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}semio_framework_job::close_original_source_effect_step(cx,demand,|effect|owner.step(body,effect))?;return Ok(false)}let demand=RetirementDemand{copy_bytes:size_of::<Option<OriginalScenePagedLease>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);self.owner.take();return Ok(false)}Ok(true)
  })
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.owner.is_none()&&self.append.terminal_is_empty()}
}
impl<T:semio_ui_scene::SceneDoc,S> Drop for OriginalSceneLaneCopy<'_,'_,T,S>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original scene lane copy requires paid close")}}
