//! 🚪️ The registered inference gateway retains one original caller and whole decoded request.
use semio_plugin_decl_registry::WireArtifactInferenceBudget;
use crate::artifact_inference::artifact_inference_service;
use semio_plugin_decl_registry::WireArtifactInferenceCacheMode;
use semio_plugin_decl_registry::ArtifactInferenceExecution;
use semio_plugin_plugin_program::ARTIFACT_INFERENCE_WIRE_VERSION;
use semio_plugin_decl_registry::ArtifactInferenceExecutionError;
use semio_plugin_decl_registry::ArtifactInferenceExecutionRequest;
use semio_plugin_decl_registry::{ArtifactInferenceExecutionStep, RetainedArtifactInference, RetainedArtifactInferenceFactory};
use semio_plugin_plugin_program::WireArtifactInferenceRequest;
use semio_plugin_plugin_program::active_artifact_inferences;
use semio_plugin_plugin_program::cancelled_artifact_inferences;
use crate::artifact_inference::ArtifactInferenceGatewayFailure;
use semio_framework_value::{ValueError, ValueRefusalKind, ErasedSnapshotRetirement, NativeEncodeContinuation, NativeEncodeControl, RetainedAllocationEffect, RetirementDemand};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_native_owned::native_decoding::NativeDecodeContinuation;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_pack_json::{Value, Number, JsonError, JsonGrammarCursor, JsonSourceCursor, JsonReadLimits, JsonMemberPolicy, JsonWriteCursor, JsonWriteSource, JsonWriteNode};

/// 🧾️ Absence retains the gateway source; a refusal transfers its original typed cause.
pub struct ArtifactInferenceGatewayStep{pub payload:Option<Vec<u8>>,pub partial:Option<Vec<u8>>,pub retained_progress:RetainedCloneProgress,pub refusal:Option<crate::artifact_inference::ArtifactInferenceGatewayRefusal>}

/// 📦️ The original request and execution are borrowed directly by the response codec.
#[derive(semio_framework_value::RetireOwned)]
struct InferenceEnvelopeSource{pub request:WireArtifactInferenceRequest,pub execution:ArtifactInferenceExecution,pub oversized:bool}
/// ✂️ The largest canonical payload of an intermediate result that is published; a larger one is skipped, never cut.
///
/// @see `🧬️schema/💡️partial-result/🔣️.json`
pub const ARTIFACT_INFERENCE_PARTIAL_MAXIMUM_BYTES:usize=1<<20;
const PARTIAL_TOO_LARGE:[&str;3]=["partial-too-large","the intermediate result exceeds 1048576 bytes and was skipped","warning"];
const REQUEST_KEYS:[&str;20]=["wireVersion","owner","artifactKind","artifactSchema","artifactSchemaVersion","inferenceSchema","inferenceSchemaVersion","algorithmVersion","policyVersion","revision","generation","sourceDialect","policy","budgets","retained","cancellationId","previousState","requestedCacheMode","canonicalPayload","dependencies"];
const RESULT_KEYS:[&str;27]=["algorithmVersion","artifactKind","artifactSchema","artifactSchemaVersion","actualCacheMode","budgets","cancellationId","canonicalPayload","complete","dependencies","diagnostics","generation","inferenceSchema","inferenceSchemaVersion","owner","policy","policyVersion","previousState","provenance","quality","requestedCacheMode","retained","retirementProgress","revision","sourceDialect","validity","wireVersion"];
const GRANT_KEYS:[&str;5]=["maximumItems","maximumCopyBytes","maximumCapacityBytes","maximumReleaseBytes","maximumDepth"];
const BUDGET_KEYS:[&str;3]=["allocationBytes","workUnits","recursionDepth"];
const RECEIPT_KEYS:[&str;4]=["copiedItems","copiedBytes","retainedCapacityBytes","releasedBytes"];
#[doc(hidden)]
pub fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"original inference wire field has a different declared type")}
#[doc(hidden)]
pub fn uint(value:u64)->JsonWriteNode<'static>{JsonWriteNode::Number(semio_framework_value::Number::UInt(value))}
#[doc(hidden)]
pub fn cache(value:&WireArtifactInferenceCacheMode)->&'static str{match value{WireArtifactInferenceCacheMode::Cold=>"cold",WireArtifactInferenceCacheMode::Incremental=>"incremental",WireArtifactInferenceCacheMode::Bypass=>"bypass"}}
impl JsonWriteSource for InferenceEnvelopeSource{
 fn node_at_path<'a>(&'a self,path:&[usize])->Result<JsonWriteNode<'a>,ValueError>{
  let r=&self.request;let e=&self.execution;
  let Some(field)=path.first()else{return if path.is_empty(){Ok(JsonWriteNode::Object(27))}else{Err(invalid())}};
  if path.len()==1{return Ok(match *field{
   0=>uint(u64::from(r.algorithm_version)),1=>JsonWriteNode::String(&r.artifact_kind),2=>JsonWriteNode::String(&r.artifact_schema),3=>uint(u64::from(r.artifact_schema_version)),4=>JsonWriteNode::String(cache(&e.actual_cache_mode)),5=>JsonWriteNode::Object(3),6=>JsonWriteNode::String(&r.cancellation_id),7=>e.canonical_payload.as_ref().filter(|_|!self.oversized).map_or(JsonWriteNode::Null,|bytes|uint(bytes.len() as u64)),8=>JsonWriteNode::Bool(e.complete),9=>JsonWriteNode::Array(r.dependencies.len()),10=>JsonWriteNode::Array(if self.oversized{1}else{e.diagnostics.len()}),11=>uint(r.generation),12=>JsonWriteNode::String(&r.inference_schema),13=>uint(u64::from(r.inference_schema_version)),14=>JsonWriteNode::String(&r.owner),15=>uint(r.policy.len() as u64),16=>uint(u64::from(r.policy_version)),17=>r.previous_state.as_ref().map_or(JsonWriteNode::Null,|bytes|uint(bytes.len() as u64)),18=>JsonWriteNode::Object(5),19=>JsonWriteNode::String(&e.quality),20=>JsonWriteNode::String(cache(&r.requested_cache_mode)),21=>JsonWriteNode::Object(5),22=>JsonWriteNode::Object(4),23=>uint(r.revision),24=>JsonWriteNode::String(&r.source_dialect),25=>JsonWriteNode::String(&e.validity),26=>uint(u64::from(ARTIFACT_INFERENCE_WIRE_VERSION)),_=>return Err(invalid())});}
  match (*field,&path[1..]){
   (5,[index])=>Ok(uint(match index{0=>r.budgets.allocation_bytes,1=>r.budgets.work_units,2=>u64::from(r.budgets.recursion_depth),_=>return Err(invalid())})),
   (18,[index])=>Ok(match index{0=>JsonWriteNode::String(&r.owner),1=>JsonWriteNode::String(&r.inference_schema),2=>uint(u64::from(r.algorithm_version)),3=>uint(u64::from(r.policy_version)),4=>JsonWriteNode::String(&r.source_dialect),_=>return Err(invalid())}),
   (21,[index])=>Ok(uint(match index{0=>r.retained.maximum_items as u64,1=>r.retained.maximum_copy_bytes as u64,2=>r.retained.maximum_capacity_bytes as u64,3=>r.retained.maximum_release_bytes as u64,4=>r.retained.maximum_depth as u64,_=>return Err(invalid())})),
   (22,[index])=>Ok(uint(match index{0=>e.retirement_progress.copied_items as u64,1=>e.retirement_progress.copied_bytes as u64,2=>e.retirement_progress.retained_capacity_bytes as u64,3=>e.retirement_progress.released_bytes as u64,_=>return Err(invalid())})),
   (9,[index])=>r.dependencies.get(*index).map(|_|JsonWriteNode::Array(2)).ok_or_else(invalid),
   (9,[index,0])=>r.dependencies.get(*index).map(|(key,_)|JsonWriteNode::String(key)).ok_or_else(invalid),
   (9,[index,1])=>r.dependencies.get(*index).map(|(_,bytes)|uint(bytes.len() as u64)).ok_or_else(invalid),
   (10,[0])if self.oversized=>Ok(JsonWriteNode::Object(4)),
   (10,[0,field])if self.oversized=>Ok(match field{0..=2=>JsonWriteNode::String(PARTIAL_TOO_LARGE[*field]),3=>JsonWriteNode::Object(0),_=>return Err(invalid())}),
   (10,[index])=>e.diagnostics.get(*index).map(|_|JsonWriteNode::Object(4)).ok_or_else(invalid),
   (10,[index,field])=>{let d=e.diagnostics.get(*index).ok_or_else(invalid)?;Ok(match field{0=>JsonWriteNode::String(&d.code),1=>JsonWriteNode::String(&d.message),2=>JsonWriteNode::String(&d.severity),3=>JsonWriteNode::Object(d.parameters.len()),_=>return Err(invalid())})},
   (10,[index,3,parameter])=>e.diagnostics.get(*index).and_then(|d|d.parameters.values().nth(*parameter)).map(|value|JsonWriteNode::String(value)).ok_or_else(invalid),
   _=>Err(invalid()),
  }
 }
 fn object_key_at_path<'a>(&'a self,path:&[usize],index:usize)->Result<&'a str,ValueError>{
  match path{
   []=>RESULT_KEYS.get(index).copied().filter(|_|index<27).ok_or_else(invalid),[5]=>BUDGET_KEYS.get(index).copied().ok_or_else(invalid),[18]=>["owner","inferenceSchema","algorithmVersion","policyVersion","sourceDialect"].get(index).copied().ok_or_else(invalid),[21]=>GRANT_KEYS.get(index).copied().ok_or_else(invalid),[22]=>RECEIPT_KEYS.get(index).copied().ok_or_else(invalid),[10,_]=>["code","message","severity","parameters"].get(index).copied().ok_or_else(invalid),[10,d,3]=>self.execution.diagnostics.get(*d).and_then(|d|d.parameters.keys().nth(index)).map(String::as_str).ok_or_else(invalid),_=>Err(invalid())
  }
 }
}

/// 🪪️ A single resource slot pins the original raw caller and typed request through publication.
pub struct ArtifactInferenceGateway{
 pub operation:u64,pub generation:u64,pub pointer:usize,pub length:usize,pub stage:u8,
 pub parser:Option<JsonGrammarCursor<Value>>,pub decoding:Option<NativeDecodeContinuation>,pub root:Option<Value>,
 pub request:Option<WireArtifactInferenceRequest>,pub field:usize,pub required:u32,pub nested:usize,pub position:usize,pub widest_capacity:usize,born:bool,pub dependency:usize,
 execution_work_spent:u64,normal_progress:RetainedCloneProgress,retained_route:Option<Box<dyn RetainedArtifactInference>>,pub discarded_execution:Option<ArtifactInferenceExecution>,pub writer:Option<JsonWriteCursor<InferenceEnvelopeSource>>,pub encoding:Option<NativeEncodeContinuation>,pub wire:Option<String>,pub active:Option<Box<dyn ErasedSnapshotRetirement>>,pub child_live:bool,pub closing:bool,intermediate:bool,partial_ready:bool,
 /// 🖼️ Where the header JSON ends in the job input; the segments it describes follow.
 pub body:usize,
 /// 📄️ The canonical payload as `(offset, length)` of the job input; it is read there and never copied.
 pub payload:(usize,usize),
 /// 🧩️ The result frame bytes already handed over, and the output being filled.
 emitted:usize,chunk:Option<Vec<u8>>,
}
impl ArtifactInferenceGateway{
 const JSON_UNITS_PER_STEP:usize=64;
 pub fn new(operation:u64,generation:u64,source:&[u8])->Self{Self{operation,generation,pointer:source.as_ptr()as usize,length:source.len(),stage:0,parser:None,decoding:None,root:None,request:None,field:0,required:0,nested:0,position:0,widest_capacity:0,born:false,dependency:0,execution_work_spent:0,normal_progress:Default::default(),retained_route:None,discarded_execution:None,writer:None,encoding:None,wire:None,active:None,child_live:false,closing:false,intermediate:false,partial_ready:false,body:semio_framework::split_inference_frame(source).map_or(0,|(header,_)|semio_framework::INFERENCE_FRAME_PREFIX_BYTES+header.len()),payload:(0,0),emitted:0,chunk:None}}
 /// 📄️ The canonical payload the request frame carries in `source`.
 pub fn canonical<'a>(&self,source:&'a [u8])->&'a [u8]{&source[self.payload.0..self.payload.0+self.payload.1]}
 pub fn matches(&self,operation:u64,generation:u64,source:&[u8])->bool{self.operation==operation&&self.generation==generation&&self.pointer==source.as_ptr()as usize&&self.length==source.len()}
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn child_closed(&mut self){self.child_live=false;}
 pub fn terminal_is_empty(&self)->bool{!self.child_live&&self.retained_route.is_none()&&self.parser.is_none()&&self.decoding.is_none()&&self.root.is_none()&&self.request.is_none()&&self.discarded_execution.is_none()&&self.writer.is_none()&&self.encoding.is_none()&&self.wire.is_none()&&self.chunk.is_none()&&self.active.is_none()}
 pub fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  if let Some(active)=&self.active{return semio_framework_value::factory_ticket_demands(active,copy);}
  if self.abandons_partial(){return Ok(RetirementDemand{depth:1,..Default::default()});}
  if let Some(route)=self.retained_route.as_deref(){return if route.terminal_is_empty(){Ok(route_release_demand(route))}else{route.retirement_demands(copy)};}
  if self.parser.is_some(){return Ok(birth::<JsonGrammarCursor<Value>>());}if self.root.is_some(){return Ok(birth::<Value>());}if self.discarded_execution.is_some(){return Ok(birth::<ArtifactInferenceExecution>());}if self.request.is_some(){return Ok(birth::<WireArtifactInferenceRequest>());}if self.writer.is_some(){return Ok(birth::<JsonWriteCursor<InferenceEnvelopeSource>>());}if self.wire.is_some(){return Ok(birth::<String>());}if self.chunk.is_some(){return Ok(birth::<Vec<u8>>());}Ok(RetirementDemand{depth:usize::from(self.decoding.is_some()||self.encoding.is_some()),..Default::default()})
 }
 pub fn retirement_demands_with_context(&self,context:Option<&dyn std::any::Any>,source:&[u8],copy:usize)->Result<RetirementDemand,ValueError>{
  if !self.child_live||self.retained_route.is_some()||self.active.is_some()||self.discarded_execution.is_some()||self.intermediate&&self.request.is_none(){return self.retirement_demands(copy)}
  let request=self.request.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"live original inference child lost its request"))?;
  let service=artifact_inference_service(&request.artifact_kind,&request.inference_schema)?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"live original inference child lost its registered service"))?;
  let view=ArtifactInferenceExecutionRequest{operation:self.operation,generation:self.generation,cancelled:true,policy:&request.policy,budgets:&request.budgets,retained:request.retained,cancellation_id:&request.cancellation_id,previous_state:request.previous_state.as_deref(),requested_cache_mode:request.requested_cache_mode.clone(),canonical_payload:self.canonical(source),dependencies:&request.dependencies};
  service.retirement_demands(&view,context,copy)
 }
 fn abandons_partial(&self)->bool{self.closing&&self.retained_route.is_none()&&self.writer.as_ref().is_some_and(|writer|self.intermediate&&writer.source.is_some())}
 fn return_partial_source(&mut self){
  if let Some(source)=self.writer.as_mut().and_then(|writer|writer.source.take()){self.request=Some(source.request);self.discarded_execution=Some(source.execution);}
 }
 fn close_ticket(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let body=effect.grant().maximum_copy_bytes;semio_plugin_ownership::bounded_ownership::plugin_poll_outcome(semio_framework_value::close_factory_ticket(&mut self.active,body,effect)).result
 }
 fn close_discarded_execution(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.active.is_some(){self.close_ticket(effect)}else{admit(&mut self.discarded_execution,&mut self.active,effect)}
 }
 fn close_retained_route(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ArtifactInferenceGatewayFailure>{
  let route=self.retained_route.as_deref_mut().expect("retained route exists");
  if !route.terminal_is_empty(){return route.close_step(cx).map_err(|failure|ArtifactInferenceGatewayFailure::Execution(ArtifactInferenceExecutionError::original(failure,false)));}
  let demand=route_release_demand(route);
  Ok(self.with_effect(cx,grant,|this,effect|{
   if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(Default::default());}
   drop(this.retained_route.take());
   this.child_live=false;
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})
  })?.unwrap_or_default())
 }
 fn with_effect<T>(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant,operation:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->Result<Option<T>,ArtifactInferenceGatewayFailure>{
  let Some((result,performed))=cx.with_original_effect(grant,|_,effect|operation(self,effect))? else{return Ok(None)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));Ok(Some(result?))
 }
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();
  if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
  if self.active.is_some()||self.discarded_execution.is_some(){return self.close_discarded_execution(effect);}
  if self.child_live||self.retained_route.is_some(){return Ok(RetainedCloneStep::Progress(Default::default()));}
  if self.parser.is_some(){return admit(&mut self.parser,&mut self.active,effect);}if self.root.is_some(){return admit(&mut self.root,&mut self.active,effect);}if self.request.is_some(){return admit(&mut self.request,&mut self.active,effect);}if self.writer.is_some(){return admit(&mut self.writer,&mut self.active,effect);}if self.wire.is_some(){return admit(&mut self.wire,&mut self.active,effect);}if self.chunk.is_some(){return admit(&mut self.chunk,&mut self.active,effect);}
  if self.decoding.is_some()||self.encoding.is_some(){if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original inference continuation requires depth"));}if self.decoding.is_some(){self.decoding=None;}else{self.encoding=None;}return Ok(RetainedCloneStep::Progress(item()));}Ok(RetainedCloneStep::Complete(Default::default()))
 }
 /// 🐘️ Refuses, by name and size, a member whose exact buffer no turn's memory grant seen so far could hold; without this the run would never advance.
 pub fn fits_one_turn(member:&str,size:usize,widest_capacity:usize)->Result<(),ValueError>{
  if size<=widest_capacity{return Ok(());}
  Err(ValueError::new(ValueRefusalKind::AllocationFailed,format!("{}: member `{member}` has {size} bytes, one turn grants {widest_capacity}",semio_framework::INFERENCE_MEMBER_TOO_LARGE)))
 }
 /// 📦️ Copies one frame segment into an exactly reserved buffer, at most the granted bytes per turn.
 pub fn copy(source:&[u8],destination:&mut Vec<u8>,position:&mut usize,born:&mut bool,grant:RetainedCloneGrant)->Result<(bool,RetainedCloneProgress),ValueError>{
  if !*born{if grant.maximum_capacity_bytes<source.len(){return Ok((false,Default::default()));}destination.try_reserve_exact(source.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"inference original byte destination allocation failed"))?;*born=true;return Ok((false,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:destination.capacity(),..Default::default()}));}
  let count=grant.maximum_copy_bytes.min(source.len().saturating_sub(*position));if count==0&&*position!=source.len(){return Ok((false,Default::default()));}
  destination.extend_from_slice(&source[*position..*position+count]);
  *position+=count;Ok((*position==source.len(),RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()}))
 }
 fn dependency_rows<'a>(&self,root:&'a Value)->Result<Vec<&'a Value>,ValueError>{
  let Value::Object(members)=root else{return Err(invalid());};
  let Some(Value::Array(rows))=members.iter().find(|(key,_)|*key=="dependencies").map(|(_,value)|value) else{return Err(invalid());};
  Ok(rows.iter().collect())
 }
 /// 📏️ The `(offset, length)` of frame segment `index` in the job input: policy, previous state, canonical payload, then each dependency.
 fn segment(&self,root:&Value,index:usize,source:&[u8])->Result<(usize,usize),ValueError>{
  let Value::Object(members)=root else{return Err(invalid());};
  let member=|name:&str|members.iter().find(|(key,_)|*key==name).map(|(_,value)|value).ok_or_else(invalid);
  let length=|value:&Value|match value{Value::Number(Number::UInt(number))=>usize::try_from(*number).map_err(|_|invalid()),Value::Null=>Ok(0),_=>Err(invalid())};
  let Value::Array(rows)=member("dependencies")? else{return Err(invalid());};
  let row=|row:&Value|match row{Value::Array(fields)if fields.len()==2=>length(&fields[1]),_=>Err(invalid())};
  let mut offset=self.body;let mut size=0;
  for position in 0..=index{
   offset=offset.checked_add(size).ok_or_else(invalid)?;
   size=match position{0=>length(member("policy")?)?,1=>length(member("previousState")?)?,2=>length(member("canonicalPayload")?)?,_=>row(rows.iter().nth(position-3).ok_or_else(invalid)?)?};
  }
  if offset.checked_add(size).is_none_or(|end|end>source.len()){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original inference frame body is shorter than its header declares"));}
  Ok((offset,size))
 }
 pub fn decode(&mut self,source:&[u8],grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  if grant.maximum_depth<2{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original inference object requires admitted depth"));}
  self.widest_capacity=self.widest_capacity.max(grant.maximum_capacity_bytes);
  if self.request.is_none(){self.request=Some(WireArtifactInferenceRequest{wire_version:0,owner:String::new(),artifact_kind:String::new(),artifact_schema:String::new(),artifact_schema_version:0,inference_schema:String::new(),inference_schema_version:0,algorithm_version:0,policy_version:0,revision:0,generation:0,source_dialect:String::new(),policy:Vec::new(),budgets:WireArtifactInferenceBudget{allocation_bytes:0,work_units:0,recursion_depth:0},retained:grant,cancellation_id:String::new(),previous_state:None,requested_cache_mode:WireArtifactInferenceCacheMode::Cold,canonical_payload:Vec::new(),dependencies:Vec::new()});return Ok(item());}
  let root=self.root.as_ref().ok_or_else(invalid)?;
  let Value::Object(members)=root else{return Err(invalid());};
  let Some((key,_))=members.iter().nth(self.field)else{
   if self.required!=(1u32<<20)-1{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original inference request requires all declared fields"));}
   let Value::Object(members)=root else{return Err(invalid());};
   let Some(Value::Array(rows))=members.iter().find(|(key,_)|*key=="dependencies").map(|(_,value)|value) else{return Err(invalid());};
   let(offset,size)=self.segment(root,2+rows.len(),source)?;
   if offset+size!=source.len(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original inference frame body is longer than its header declares"));}
   self.stage=2;return Ok(item());
  };
  let index=REQUEST_KEYS.iter().position(|name|*name==key).ok_or_else(invalid)?;
  let segment=match index{12=>Some(self.segment(root,0,source)?),16=>Some(self.segment(root,1,source)?),18=>Some(self.segment(root,2,source)?),19 if !self.dependency_rows(root)?.is_empty()&&self.dependency<self.dependency_rows(root)?.len()=>Some(self.segment(root,3+self.dependency,source)?),_=>None};
  let Value::Object(members)=self.root.as_mut().ok_or_else(invalid)?else{return Err(invalid());};
  let Some((_,value))=members.iter_mut().nth(self.field)else{return Err(invalid());};
  let r=self.request.as_mut().unwrap();
  let destination=match index{1=>Some(&mut r.owner),2=>Some(&mut r.artifact_kind),3=>Some(&mut r.artifact_schema),5=>Some(&mut r.inference_schema),11=>Some(&mut r.source_dialect),15=>Some(&mut r.cancellation_id),_=>None};
  if let Some(destination)=destination{if !matches!(value,Value::String(_)){return Err(invalid());}let Value::String(original)=std::mem::replace(value,Value::Null)else{unreachable!()};*destination=original;}
  else if index==18{
   if !matches!(value,Value::Number(Number::UInt(_))){return Err(invalid());}
   self.payload=segment.ok_or_else(invalid)?;
  }else if matches!(index,12|16){
   if index==16&&matches!(value,Value::Null){}else{let(offset,size)=segment.ok_or_else(invalid)?;if !self.born{Self::fits_one_turn(if index==12{"policy"}else{"previousState"},size,self.widest_capacity)?;}let destination=match index{12=>&mut r.policy,_=>r.previous_state.get_or_insert_with(Vec::new)};let (done,receipt)=Self::copy(&source[offset..offset+size],destination,&mut self.position,&mut self.born,grant)?;if !done{return Ok(receipt);}self.position=0;self.born=false;self.required|=1<<index;self.field+=1;return Ok(receipt);}
  }else if index==13||index==14{
   let Value::Object(object)=value else{return Err(invalid());};let Some((axis,value))=object.iter().nth(self.nested)else{if self.nested!=if index==13{3}else{5}{return Err(invalid());}self.nested=0;self.required|=1<<index;self.field+=1;return Ok(item());};let Value::Number(Number::UInt(number))=value else{return Err(invalid());};
   if index==13{match axis{"allocationBytes"=>r.budgets.allocation_bytes=*number,"workUnits"=>r.budgets.work_units=*number,"recursionDepth"=>r.budgets.recursion_depth=u32::try_from(*number).map_err(|_|invalid())?,_=>return Err(invalid())}}
   else{let number=usize::try_from(*number).map_err(|_|invalid())?;match axis{"maximumItems"=>r.retained.maximum_items=number,"maximumCopyBytes"=>r.retained.maximum_copy_bytes=number,"maximumCapacityBytes"=>r.retained.maximum_capacity_bytes=number,"maximumReleaseBytes"=>r.retained.maximum_release_bytes=number,"maximumDepth"=>r.retained.maximum_depth=number,_=>return Err(invalid())}}
   self.nested+=1;return Ok(item());
  }else if index==17{let Value::String(mode)=value else{return Err(invalid());};r.requested_cache_mode=match mode.as_str(){"cold"=>WireArtifactInferenceCacheMode::Cold,"incremental"=>WireArtifactInferenceCacheMode::Incremental,"bypass"=>WireArtifactInferenceCacheMode::Bypass,_=>return Err(invalid())};}
  else if index==19{
   let Value::Array(rows)=value else{return Err(invalid());};
   if r.dependencies.capacity()==0&&!rows.is_empty(){let bytes=rows.len().checked_mul(size_of::<(String,Vec<u8>)>()).ok_or_else(invalid)?;if grant.maximum_capacity_bytes<bytes{return Ok(Default::default());}r.dependencies.try_reserve_exact(rows.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original dependency rows allocation failed"))?;return Ok(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:r.dependencies.capacity()*size_of::<(String,Vec<u8>)>(),..Default::default()});}
   if let Some(row)=rows.get_mut(self.dependency){let Value::Array(fields)=row else{return Err(invalid());};if fields.len()!=2{return Err(invalid());}
    if r.dependencies.len()==self.dependency{if !matches!(fields[0],Value::String(_)){return Err(invalid());}let Value::String(original)=std::mem::replace(&mut fields[0],Value::Null)else{unreachable!()};r.dependencies.push((original,Vec::new()));return Ok(item());}
    let(offset,size)=segment.ok_or_else(invalid)?;if !self.born{Self::fits_one_turn(&r.dependencies[self.dependency].0,size,self.widest_capacity)?;}let (done,receipt)=Self::copy(&source[offset..offset+size],&mut r.dependencies[self.dependency].1,&mut self.position,&mut self.born,grant)?;if done{self.dependency+=1;self.position=0;self.born=false;}return Ok(receipt);
   }
  }else{let Value::Number(Number::UInt(number))=value else{return Err(invalid());};match index{0=>r.wire_version=u32::try_from(*number).map_err(|_|invalid())?,4=>r.artifact_schema_version=u32::try_from(*number).map_err(|_|invalid())?,6=>r.inference_schema_version=u32::try_from(*number).map_err(|_|invalid())?,7=>r.algorithm_version=u32::try_from(*number).map_err(|_|invalid())?,8=>r.policy_version=u32::try_from(*number).map_err(|_|invalid())?,9=>r.revision=*number,10=>r.generation=*number,_=>return Err(invalid())}}
  self.required|=1<<index;self.field+=1;Ok(item())
 }
 pub fn advance(&mut self,source:&[u8],cx:&mut semio_framework_job::StepContext<'_>,context:Option<&dyn std::any::Any>)->Result<(Option<Vec<u8>>,RetainedCloneProgress),ArtifactInferenceGatewayFailure>{
  self.normal_progress=Default::default();let available=cx.retained_grant();let grant=RetainedCloneGrant{maximum_items:available.maximum_items.min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX)),..available};let cancelled=cx.is_cancelled();
  if cancelled{self.closing=true;}
  if self.retained_route.is_some()&&(self.closing||self.stage==4&&!self.intermediate){return Ok((None,self.close_retained_route(cx,grant)?));}
  if self.closing&&(self.active.is_some()||self.discarded_execution.is_some()){return Ok((None,self.with_effect(cx,grant,Self::close_discarded_execution)?.map_or_else(Default::default,|step|step.progress())));}
  if self.abandons_partial(){self.return_partial_source();self.stage=5;return Ok((None,item()));}
  if self.closing&&!self.child_live{return Ok((None,self.with_effect(cx,grant,Self::close_step)?.map_or_else(Default::default,|step|step.progress())));}
  if self.stage==0{
   let header=semio_framework::split_inference_frame(source).map(|(header,_)|header).ok_or(ArtifactInferenceGatewayFailure::Literal("original inference input is not an inference frame"))?;
   if self.parser.is_none(){let cursor=JsonSourceCursor::<_,Value>::new(header,JsonMemberPolicy::Reject,JsonReadLimits{maximum_bytes:header.len()as u64,maximum_allocation_bytes:header.len().saturating_mul(256).max(grant.maximum_capacity_bytes),maximum_depth:grant.maximum_depth,maximum_items:header.len()as u64})?;self.parser=Some(cursor.into_grammar().1);return Ok((None,item()));}
   let units=grant.maximum_items.min(Self::JSON_UNITS_PER_STEP);
   let stepped=cx.with_original_effect(grant,|turn,effect|->Result<_,ArtifactInferenceGatewayFailure>{
    let mut callback=|_|!turn.is_cancelled();
    let mut control=match self.decoding.take(){
     Some(original)=>match NativeDecodeControl::resume(original,&mut callback){
      Ok(control)=>control,
      Err((error,original))=>{self.decoding=Some(original);return Err(error.into());}
     },
     None=>NativeDecodeControl::new_retained(&mut callback),
    };
    let mut cursor=JsonSourceCursor::from_grammar(header,self.parser.take().unwrap());
    let result=cursor.step(units,&mut control,effect);
    self.normal_progress=cursor.normal_step_progress();
    self.parser=Some(cursor.into_grammar().1);
    self.decoding=Some(control.pause().map_err(|(error,_)|error)?);
    result.map_err(ArtifactInferenceGatewayFailure::Json)
   })?;
   let Some((result,performed))=stepped else{return Ok((None,Default::default()))};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
   if let Some(original)=result?{self.root=Some(original);self.stage=1;}
   return Ok((None,self.normal_progress));
  }
  if self.stage==1{return self.decode(source,grant).map(|receipt|(None,receipt)).map_err(Into::into);}
  if self.stage==2{
   let step=self.with_effect(cx,grant,|this,effect|if this.active.is_some(){this.close_ticket(effect)}else if this.parser.is_some(){admit(&mut this.parser,&mut this.active,effect)}else if this.root.is_some(){admit(&mut this.root,&mut this.active,effect)}else if this.decoding.is_some(){this.decoding=None;Ok(RetainedCloneStep::Progress(item()))}else{this.stage=3;Ok(RetainedCloneStep::Progress(item()))})?;return Ok((None,step.map_or_else(Default::default,|step|step.progress())));
  }
  if self.stage==3{
   let request=self.request.as_ref().unwrap();let service=artifact_inference_service(&request.artifact_kind,&request.inference_schema).map_err(ArtifactInferenceGatewayFailure::Native)?.ok_or(ArtifactInferenceGatewayFailure::Literal("original inference service is not registered"))?;
   if request.wire_version!=ARTIFACT_INFERENCE_WIRE_VERSION{return Err(ArtifactInferenceGatewayFailure::Literal("original inference wire version differs"));}
   let metadata=service.metadata();if request.owner!=metadata.owner||request.artifact_kind!=metadata.artifact_kind||request.artifact_schema!=metadata.artifact_schema||request.artifact_schema_version!=metadata.artifact_schema_version||request.inference_schema!=metadata.inference_schema||request.inference_schema_version!=metadata.inference_schema_version||request.algorithm_version!=metadata.algorithm_version||request.policy_version!=metadata.policy_version{return Err(ArtifactInferenceGatewayFailure::Literal("original inference request identity differs from its registered service"));}
   let retained=if self.closing{grant}else{intersect(grant,request.retained)};let view=ArtifactInferenceExecutionRequest{operation:self.operation,generation:self.generation,cancelled:cancelled||self.closing,policy:&request.policy,budgets:&request.budgets,retained,cancellation_id:&request.cancellation_id,previous_state:request.previous_state.as_deref(),requested_cache_mode:request.requested_cache_mode.clone(),canonical_payload:&source[self.payload.0..self.payload.0+self.payload.1],dependencies:&request.dependencies};
   let work=if self.closing{cx.fuel_remaining()}else{request.budgets.work_units.saturating_sub(self.execution_work_spent)};
   if work==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original inference request exhausted its initiating work").into())}
   let before_work=cx.original_work_units_spent();let deadline=cx.deadline_us();let mut outcome=None;
   let retained_route=&mut self.retained_route;
   let loan=cx.with_retained_loan(retained,|same|same.with_original_work_loan(work,deadline,|same|{
    let before_fuel=same.fuel_remaining();let mut result=if let Some(factory)=service.retained_factory(){
     match retained_route.as_deref_mut(){Some(route)=>route.step(&view,semio_framework_job::RevisionId(request.revision),same),None=>admit_retained_route(retained_route,factory,same)}
    }else{match context{Some(context)=>service.infer_with_context(&view,context,same),None=>service.infer(&view,same)}};
    if same.fuel_remaining()==before_fuel{let receipt=match &result{Ok(step)=>step.retained_progress,Err(error)=>error.retained_progress};same.consume_fuel(receipt.copied_items.max(1)as u64)}
    let original=match &mut result{Err(error)=>error.cause.take(),_=>None};outcome=Some(result);match original{Some(failure)=>Err(failure),None=>Ok(())}
   }));
   let spent=cx.original_work_units_spent().saturating_sub(before_work);self.execution_work_spent=self.execution_work_spent.saturating_add(u64::try_from(spent).unwrap_or(u64::MAX));
   let result=match(loan,outcome){
    (Ok(()),Some(result))=>result,
    (Err(failure),Some(Err(mut error)))=>{error.cause=Some(failure);Err(error)},
    (Err(failure),Some(Ok(result)))=>{self.child_live=!result.terminal;self.discarded_execution=result.execution;Err(ArtifactInferenceExecutionError::original(failure,result.terminal))},
    (Err(failure),None)=>Err(ArtifactInferenceExecutionError::original(failure,!self.child_live)),
    (Ok(()),None)=>unreachable!("original service loan always retains its callback outcome"),
   }.map_err(|error|{self.normal_progress=error.retained_progress;self.child_live=!error.terminal;ArtifactInferenceGatewayFailure::Execution(error)})?;
   let receipt=result.retained_progress;self.normal_progress=receipt;
   self.child_live=!result.terminal;
   let Some(execution)=result.execution else{if result.terminal&&!self.closing{return Err(ArtifactInferenceGatewayFailure::Literal("terminal original inference callback has no result"));}return Ok((None,receipt));};
   let intermediate=!result.terminal&&!execution.complete&&execution.canonical_payload.is_some();
   if !result.terminal&&!intermediate{self.discarded_execution=Some(execution);return Err(ArtifactInferenceGatewayFailure::Literal("original inference callback retains a live child before response publication"));}
   if self.closing{self.discarded_execution=Some(execution);return Ok((None,receipt));}
   let oversized=intermediate&&execution.canonical_payload.as_ref().is_some_and(|bytes|bytes.len()>ARTIFACT_INFERENCE_PARTIAL_MAXIMUM_BYTES);
   self.intermediate=intermediate;self.writer=Some(JsonWriteCursor::new(InferenceEnvelopeSource{request:self.request.take().unwrap(),execution,oversized}));
   if !receipt.fits(retained){return Err(ArtifactInferenceGatewayFailure::Literal("original inference callback exceeded remaining authority"));}
   self.stage=4;return Ok((None,receipt));
  }
  if self.stage==4{
   let units=grant.maximum_items.min(Self::JSON_UNITS_PER_STEP);
   let mut callback=|_|!cx.is_cancelled();
   let mut control=match self.encoding.take(){
    Some(original)=>match NativeEncodeControl::resume(original,&mut callback){
     Ok(control)=>control,
     Err((error,original))=>{self.encoding=Some(original);return Err(error.into());}
    },
    None=>NativeEncodeControl::new_retained(&mut callback),
   };
   let writer=self.writer.as_mut().unwrap();
   let result=writer.step(units,&mut control,grant);
   self.normal_progress=writer.normal_step_progress();
   self.encoding=Some(control.pause().map_err(|(error,_)|error)?);
   cx.consume_fuel(writer.state.last_turn_work());
   match result{
    Ok(Some(original))=>{self.wire=Some(original);self.stage=5;self.return_partial_source();},
    Ok(None)=>{},
    Err(error)=>return Err(error.into()),
   }
   return Ok((None,self.normal_progress));
  }
  if self.stage==5{
   if self.active.is_some(){return Ok((None,self.with_effect(cx,grant,Self::close_ticket)?.map_or_else(Default::default,|step|step.progress())));}
   if self.writer.is_some(){return Ok((None,self.with_effect(cx,grant,|this,effect|admit(&mut this.writer,&mut this.active,effect))?.map_or_else(Default::default,|step|step.progress())));}
   if self.encoding.is_some(){self.encoding=None;return Ok((None,item()));}
   self.stage=7;self.emitted=0;return Ok((None,item()));
  }
  if self.stage==7||self.stage==8{return self.emit(cx,grant);}
  Ok((None,Default::default()))
 }
 /// 📤️ Hands the result frame over: a partial as one output, a final result in outputs of at most [`semio_framework::INFERENCE_CHUNK_BYTES`],
 /// each but the last marked as a chunk. The frame is filled straight from the header and the result segments, a granted copy per turn.
 fn emit(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<(Option<Vec<u8>>,RetainedCloneProgress),ArtifactInferenceGatewayFailure>{
  if self.active.is_some(){return Ok((None,self.with_effect(cx,grant,Self::close_ticket)?.map_or_else(Default::default,|step|step.progress())));}
  if self.intermediate&&self.closing{
   if self.chunk.is_some(){return Ok((None,self.with_effect(cx,grant,|this,effect|admit(&mut this.chunk,&mut this.active,effect))?.map_or_else(Default::default,|step|step.progress())));}
   if self.wire.is_some(){return Ok((None,self.with_effect(cx,grant,|this,effect|admit(&mut this.wire,&mut this.active,effect))?.map_or_else(Default::default,|step|step.progress())));}
   if self.discarded_execution.is_some(){return Ok((None,self.with_effect(cx,grant,Self::close_discarded_execution)?.map_or_else(Default::default,|step|step.progress())));}
   self.intermediate=false;self.stage=3;return Ok((None,item()));
  }
  if self.stage==8{return self.release(cx,grant);}
  let header=self.wire.as_ref().ok_or(ArtifactInferenceGatewayFailure::Literal("original inference result has no header"))?.as_bytes();
  let prefix=semio_framework::inference_frame_prefix(header.len()).ok_or(ArtifactInferenceGatewayFailure::Literal("original inference result header cannot be framed"))?;
  let request=self.request.as_ref().ok_or(ArtifactInferenceGatewayFailure::Literal("original inference result lost its request"))?;
  let execution=self.discarded_execution.as_ref().ok_or(ArtifactInferenceGatewayFailure::Literal("original inference result lost its execution"))?;
  let oversized=self.intermediate&&execution.canonical_payload.as_ref().is_some_and(|bytes|bytes.len()>ARTIFACT_INFERENCE_PARTIAL_MAXIMUM_BYTES);
  let segments:[&[u8];5]=[&prefix,header,&request.policy,request.previous_state.as_deref().unwrap_or_default(),execution.canonical_payload.as_deref().filter(|_|!oversized).unwrap_or_default()];
  let total:usize=segments.iter().map(|segment|segment.len()).sum();
  let piece=if self.intermediate{total}else{(total-self.emitted).min(semio_framework::INFERENCE_CHUNK_BYTES)};
  let last=self.emitted+piece==total;
  let marker:&[u8]=if last{&[]}else{&semio_framework::INFERENCE_CHUNK_MAGIC};
  let size=marker.len()+piece;
  let Some(chunk)=self.chunk.as_mut()else{
   if grant.maximum_capacity_bytes<size||grant.maximum_copy_bytes<marker.len(){return Ok((None,Default::default()));}
   let mut chunk=Vec::new();chunk.try_reserve_exact(size).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original inference result chunk allocation failed"))?;
   chunk.extend_from_slice(marker);
   let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:marker.len(),retained_capacity_bytes:chunk.capacity(),..Default::default()};
   self.chunk=Some(chunk);return Ok((None,receipt));
  };
  if chunk.len()<size{
   let mut offset=self.emitted+chunk.len()-marker.len();
   let available=segments.iter().find_map(|segment|if offset<segment.len(){Some(&segment[offset..])}else{offset-=segment.len();None}).ok_or(ArtifactInferenceGatewayFailure::Literal("original inference result chunk exceeds its frame"))?;
   let count=available.len().min(size-chunk.len()).min(grant.maximum_copy_bytes);
   chunk.extend_from_slice(&available[..count]);
   return Ok((None,RetainedCloneProgress{copied_items:usize::from(count!=0),copied_bytes:count,..Default::default()}));
  }
  if !last{
   self.emitted+=piece;self.partial_ready=true;return Ok((self.chunk.take(),item()));
  }
  self.stage=8;Ok((None,item()))
 }
 /// ♻️ Retires what the filled last output was copied from, one owner per turn, then hands it over: a partial returns to its
 /// live child, a final result leaves the gateway terminal.
 fn release(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<(Option<Vec<u8>>,RetainedCloneProgress),ArtifactInferenceGatewayFailure>{
  if self.discarded_execution.is_some(){return Ok((None,self.with_effect(cx,grant,Self::close_discarded_execution)?.map_or_else(Default::default,|step|step.progress())));}
  if self.wire.is_some(){return Ok((None,self.with_effect(cx,grant,|this,effect|admit(&mut this.wire,&mut this.active,effect))?.map_or_else(Default::default,|step|step.progress())));}
  if self.intermediate{self.intermediate=false;self.stage=3;self.partial_ready=true;return Ok((self.chunk.take(),item()));}
  if self.request.is_some(){return Ok((None,self.with_effect(cx,grant,|this,effect|admit(&mut this.request,&mut this.active,effect))?.map_or_else(Default::default,|step|step.progress())));}
  self.stage=6;Ok((self.chunk.take(),item()))
 }
 pub fn step(&mut self,source:&[u8],cx:&mut semio_framework_job::StepContext<'_>,context:Option<&dyn std::any::Any>)->ArtifactInferenceGatewayStep{
  let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||cx.should_yield(){return ArtifactInferenceGatewayStep{payload:None,partial:None,retained_progress:Default::default(),refusal:None};}
  if !self.matches(cx.operation().0,cx.generation().0,source){return ArtifactInferenceGatewayStep{payload:None,partial:None,retained_progress:Default::default(),refusal:Some(ArtifactInferenceGatewayFailure::Literal("original inference gateway retains another caller").into())};}
  let before_fuel=cx.fuel_remaining();let before=cx.retained_progress();self.normal_progress=Default::default();let (payload,receipt,mut refusal)=match self.advance(source,cx,context){Ok((payload,receipt))=>(payload,receipt,None),Err(error)=>{self.closing=true;let receipt=if self.normal_progress!=Default::default(){self.normal_progress}else{match &error{ArtifactInferenceGatewayFailure::Native(error)=>error.retained_progress(),_=>Default::default()}};(None,receipt,Some(crate::artifact_inference::ArtifactInferenceGatewayRefusal::from(error)))}};
  let debit=semio_plugin_ownership::bounded_ownership::original_lifecycle_unposted(receipt,before,cx.retained_progress()).and_then(|unposted|cx.consume_retained(unposted));if let Err(error)=debit{match &mut refusal{Some(original)=>{assert!(original.receipt_refusal.is_none());original.receipt_refusal=Some(error)},None=>refusal=Some(error.into())}}if cx.fuel_remaining()==before_fuel{cx.consume_fuel(receipt.copied_items.max(1) as u64)}let(payload,partial)=if std::mem::take(&mut self.partial_ready){(None,payload)}else{(payload,None)};ArtifactInferenceGatewayStep{payload,partial,retained_progress:receipt,refusal}
 }
}

fn route_release_demand(route:&dyn RetainedArtifactInference)->RetirementDemand{
 RetirementDemand{copy_bytes:size_of::<Option<Box<dyn RetainedArtifactInference>>>(),release_bytes:std::mem::size_of_val(route),depth:1,..Default::default()}
}

fn admit_retained_route(slot:&mut Option<Box<dyn RetainedArtifactInference>>,factory:RetainedArtifactInferenceFactory,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactInferenceExecutionStep,ArtifactInferenceExecutionError>{
 let demand=RetirementDemand{copy_bytes:factory.size+size_of::<Option<Box<dyn RetainedArtifactInference>>>(),capacity_bytes:factory.size,depth:1,..Default::default()};
 let grant=cx.retained_grant();
 let mut step=ArtifactInferenceExecutionStep{execution:None,retained_progress:Default::default(),terminal:false};
 if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(step);}
 let Some((result,work))=cx.with_original_effect(grant,|_,effect|->Result<bool,ValueError>{
  if !effect.performed(1)?{return Ok(false);}
  let route=(factory.allocate)();
  *effect.actual()=Some(factory.size);
  *slot=Some(route);
  Ok(true)
 }).map_err(|error|ArtifactInferenceExecutionError::native(error,slot.is_none()))?else{return Ok(step);};
 cx.consume_work(work);
 if result.map_err(|error|ArtifactInferenceExecutionError::native(error,slot.is_none()))?{
  step.retained_progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()};
 }
 Ok(step)
}
#[doc(hidden)]
pub fn item()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,..Default::default()}}
#[doc(hidden)]
pub fn birth<T:RetireOwned>()->RetirementDemand{
 let capacity_bytes=semio_framework_value::retirement::owned_retirement_birth_bytes::<T>();
 RetirementDemand{copy_bytes:size_of::<Option<T>>()+capacity_bytes,capacity_bytes,depth:1,..Default::default()}
}
#[doc(hidden)]
pub fn settle_ticket(active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let body=effect.grant().maximum_copy_bytes;semio_plugin_ownership::bounded_ownership::plugin_settle_value(semio_framework_value::close_factory_ticket(active,body,effect))}
#[doc(hidden)]
pub fn admit<T:RetireOwned>(source:&mut Option<T>,active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let grant=effect.grant();if grant.maximum_items==0||grant.maximum_capacity_bytes<birth::<T>().capacity_bytes{return Ok(RetainedCloneStep::Progress(Default::default()));}if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original inference handoff requires depth"));}if source.is_none(){return Err(invalid());}match semio_framework_value::retirement::admit_owned_retirement(source,effect).result?{Some((owner,receipt))=>{*active=Some(owner);Ok(RetainedCloneStep::Progress(receipt))},None=>Ok(RetainedCloneStep::Progress(Default::default()))}}
#[doc(hidden)]
pub fn intersect(a:RetainedCloneGrant,b:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:a.maximum_items.min(b.maximum_items),maximum_copy_bytes:a.maximum_copy_bytes.min(b.maximum_copy_bytes),maximum_capacity_bytes:a.maximum_capacity_bytes.min(b.maximum_capacity_bytes),maximum_release_bytes:a.maximum_release_bytes.min(b.maximum_release_bytes),maximum_depth:a.maximum_depth.min(b.maximum_depth)}}

/// 📨️ Advances the original gateway through the current retained extension context.
pub fn wire_artifact_infer(gateway:&mut ArtifactInferenceGateway,request:&[u8],cx:&mut semio_framework_job::StepContext<'_>)->ArtifactInferenceGatewayStep{match crate::extension_runtime_lift::with_original_extension_inference_context(|context|Ok(gateway.step(request,cx,context))){Ok(step)=>step,Err(error)=>ArtifactInferenceGatewayStep{payload:None,partial:None,retained_progress:error.retained_progress(),refusal:Some(error.into())}}}

/// ♻️ Borrows the same registered child without creating or spending a wallet.
pub fn original_inference_gateway_demands(gateway:&ArtifactInferenceGateway,source:&[u8],copy:usize)->Result<RetirementDemand,ValueError>{crate::extension_runtime_lift::with_original_extension_inference_context(|context|gateway.retirement_demands_with_context(context,source,copy))}


/// 🛑️ Cancels one active bounded inference by its caller-provided identity.
pub fn cancel_artifact_inference(cancellation_id: &str) -> Result<(), ArtifactInferenceExecutionError> {
    let retired = crate::extension_runtime_lift::cancel_extension_inference(cancellation_id);
    let active = active_artifact_inferences().lock().map_err(|_| ArtifactInferenceExecutionError::new("artifact-inference.unavailable", "active inference registry is poisoned"))?;
    if !active.contains(cancellation_id) {
        if retired {
            return Ok(());
        }
        return Err(ArtifactInferenceExecutionError::new("artifact-inference.cancellation", format!("no active inference has cancellation id {cancellation_id:?}")));
    }
    cancelled_artifact_inferences().lock().map_err(|_| ArtifactInferenceExecutionError::new("artifact-inference.unavailable", "cancelled inference registry is poisoned"))?.insert(cancellation_id.to_owned());
    Ok(())
}

pub use semio_plugin_plugin_program::inference_gateway::*;
