//! ⏱️ Source custody and continuation of the original budgeted channel evaluation.

use semio_os_kernel_neural_engine_model::retirement::{close_reply,cold_effect,CloseReply,CloseComplete};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use semio_os_kernel_neural_engine_model::{accepts_errors, Atom, ColdRetire, Dictionary, EvalChannels, EvalError, INPUT_KIND, Neuron, OUTPUT_KIND, OperatorInfo, OperatorJob, OperatorJobStep, OperatorPendingPlan, OperatorPlanAdmission, OperatorWorkFailure, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, Synapse, Tree, Value, node_hash, InputValidation, declared_operator_info, missing_default, variadic_port_id, DefinitionEquality, DictionaryEquality, WireEquality};
#[cfg(test)]
use semio_os_kernel_neural_engine_model::{Cardinality, ChannelSpec, Operator, PendingOperatorMetadata};
use semio_os_kernel_neural_engine_registry::{OperatorFinishCursor, OperatorPlanCursor, OperatorPlanStep, SharedRegistry};
#[cfg(test)]
use semio_os_kernel_neural_engine_registry::{OperatorImpl, Registry};

#[path = "🪜️levels/🦀️.rs"]
pub mod levels;
pub use levels::{LevelPick,LevelRecord,LevelRecorder};
#[path = "../📥️input/🦀️.rs"]
pub mod input;
pub use input::{BudgetedInputMerge,BudgetedOwnedEntry};
#[path = "../🧭️topology/🦀️.rs"]
pub mod topology;
#[path = "../🌱️cache/🦀️.rs"]
pub mod cache_insert;
pub use cache_insert::NeuralCacheInsert;
#[path="../🌱️cache/👁️read.rs"]
mod cache_read;
pub use cache_read::{NeuralCacheRead,NeuralCacheReadAdvance};
#[path = "../🌳️tree/📋️copy/🦀️.rs"]
pub mod tree_copy;
pub use tree_copy::BudgetedTreeCopy;

use {topology::BudgetedEvalTopology};
use protocol::causal::transition::HistoryFoldIndex;
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned,RetirementCursor,controlled::ControlledRetirement};
use std::mem::ManuallyDrop;
use semio_framework_value_ordered::ordered::SharedOwner;
use semio_framework_job::StepContext;
#[path="🧩️function/🦀️.rs"]
pub mod function;
#[path="🌊️wave/🦀️.rs"]
pub mod wave;
use function::{CALL_KIND,Invocation,Item,Mode,Next,Slot,TreeRef,accepts_literal,caught_failure,channel_name,error_fault,failure_of,fault,FAULT_KEY,function_tree,disables,is_disabled_answer,is_function,is_metadata,mode_of,node_failure};
#[derive(semio_framework_value::RetireOwned)]
enum EvalDisplaced{Dictionary(Dictionary),Port(SharedOwner<Value>),Pending(crate::PendingExtensionEval),Body(BudgetedEvalTopology,Vec<String>),Seeded(Dictionary,Option<Invocation>),Invocation(Invocation),Channels(EvalChannels),Record(LevelRecord)}
fn displace(owner:EvalDisplaced)->Option<ControlledRetirement<EvalDisplaced>>{Some(ControlledRetirement::new(owner).unwrap_or_else(|_|unreachable!("original displaced source declares retirement")))}

/// 🪜️ The walk that waits below a running function body.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct CallerFrame{topology:BudgetedEvalTopology,channels:EvalChannels,invocation:Invocation,remaining:Vec<String>,rank:usize,node:usize}

/// 🧾️ Settles a close ladder and stamps the cursor's own physical receipt onto its poll.
pub(crate) fn settle_close(effect:&mut RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,RetirementPollExit>,progress:&mut RetainedCloneProgress)->OriginalRetirementPoll {
    match RetirementPollExit::settle(effect,result) {
        RetainedWorkPoll::Complete(turn)=>{let result=match turn.result {Ok(step)=>{*progress=step.progress();Ok(step)},Err(failure)=>Err(failure.with_retained_progress(*progress))};RetainedWorkPoll::Complete(RetainedWorkOutcome {result,work:turn.work})},
        pending=>pending,
    }
}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct EvalOwners{
 topology:Option<BudgetedEvalTopology>,seeds:SharedOwner<HistoryFoldIndex<String,Dictionary>>,dirty:HistoryFoldIndex<String,()>,infos:SharedOwner<HistoryFoldIndex<String,OperatorInfo>>,registry:SharedRegistry,previous:Option<SharedOwner<EvalChannels>>,previous_tree:Option<SharedOwner<Tree>>,recorder:Option<LevelRecorder>,observed:Option<EvalChannels>,observed_shared:Option<SharedOwner<EvalChannels>>,cache:Option<SharedOwner<NeuralCache>>,channels:Option<EvalChannels>,input:Option<Dictionary>,seed:Option<Dictionary>,merge:Option<BudgetedInputMerge>,displaced:Option<ControlledRetirement<EvalDisplaced>>,entry:Option<BudgetedOwnedEntry>,port_value:Option<SharedOwner<Value>>,staged_value:Option<Value>,staged_key:Option<String>,staged_dictionary:Option<Dictionary>,buffer:Vec<u8>,plan:OperatorPlanCursor,finish:OperatorFinishCursor,slots:Option<Dictionary>,wave:Option<wave::PendingWaveCursor>,pending_stage:Option<crate::PendingExtensionEval>,pending:Vec<crate::PendingExtensionEval>,remaining:Vec<String>,remaining_key:Option<String>,frames:Vec<CallerFrame>,invocation:Option<Invocation>,refused:Option<Invocation>,literal:Option<(TreeRef,Mode)>,written:Option<Slot>,failed:Option<EvalError>,
}
impl EvalOwners{
 /// ⏮️ The inputs, successful output and definition of `neuron` in the previous run: the previous channels at the top, inside a body the record of its open level.
 fn previous_run(&self,neuron:&Neuron,index:usize)->Option<(&Dictionary,&Dictionary,&Neuron)>{
  let(run,tree)=self.previous_scope(neuron)?;
  let former=tree.neurons.get(index).filter(|former|former.id==neuron.id).or_else(||tree.neurons.iter().find(|former|former.id==neuron.id)).filter(|former|former.kind==neuron.kind)?;
  let output=run.outputs.get(neuron.id.as_str()).filter(|output|failure_of(output).is_none())?;
  Some((run.inputs.get(neuron.id.as_str())?,output,former))
 }
 /// 🪆️ The previous channels and tree that stand beside the level `neuron` runs in.
 fn previous_scope(&self,neuron:&Neuron)->Option<(&EvalChannels,&Tree)>{
  Some(match self.frames.last(){
   None=>{if self.dirty.contains_key(neuron.id.as_str()){return None}(self.previous.as_deref()?,self.previous_tree.as_deref()?)}
   Some(caller)=>{let root=self.previous_tree.as_deref()?;let mut scope=root;for frame in &self.frames{let id=&frame.topology.tree().neurons[frame.node].id;scope=function_tree(root,scope.neurons.iter().find(|call|&call.id==id)?).ok()?;}(self.recorder.as_ref()?.former_channels(|path|level_is(path,&self.frames,None),caller.invocation.instance())?,scope)}
  })
 }
 /// 🔭️ The depth of the open level that the call `node` of `tree` runs, when its callers run the shown instances.
 fn observed_depth(&self,tree:&Tree,node:usize)->Option<usize>{
  let recorder=self.recorder.as_ref()?;let depth=self.frames.len();if depth>=recorder.picks.len()||recorder.picks[depth].id!=tree.neurons[node].id{return None}
  for(level,frame) in self.frames.iter().enumerate(){let rounds=frame.invocation.rounds();if recorder.picks[level].id!=frame.topology.tree().neurons[frame.node].id||frame.invocation.instance()!=recorder.focus(level,rounds){return None}}
  Some(depth)
 }
 /// 📼️ Whether the call `node` must run again because an open level below it has nothing recorded.
 fn owes_level(&self,tree:&Tree,node:usize)->bool{is_function(&tree.neurons[node])&&self.observed_depth(tree,node).is_some()&&self.recorder.as_ref().is_some_and(|recorder|!recorder.covered())}
}
/// 🛤️ Whether `path` names the calls of `frames`, and the call `id` below them when one is given.
fn level_is(path:&str,frames:&[CallerFrame],id:Option<&str>)->bool{
 let mut segments=path.split('/');
 frames.iter().all(|frame|segments.next()==Some(frame.topology.tree().neurons[frame.node].id.as_str()))&&id.is_none_or(|id|segments.next()==Some(id))&&segments.next().is_none()
}
fn level_bytes(frames:&[CallerFrame],id:&str)->usize{frames.iter().map(|frame|frame.topology.tree().neurons[frame.node].id.len()+1).sum::<usize>()+id.len()}
pub enum BudgetedEvalStep{Working,Complete(BudgetedEval)}

/// 🧵️ Retains every original source and accepted child until normal handoff or full closure.
pub struct BudgetedEvalState{cache_read:NeuralCacheRead,owners:ManuallyDrop<Option<EvalOwners>>,retirement:Option<ControlledRetirement<EvalOwners>>,job:Option<Box<dyn OperatorJob>>,origin:Option<(u64,u64)>,phase:u8,rank:usize,node:usize,synapse:usize,slot:usize,offset:usize,column:u8,return_phase:u8,kind_input:bool,kind_output:bool,port_out:bool,port_rank:usize,param_rank:usize,scan_edge:usize,entry_return:u8,variadic:bool,into_slots:bool,validation:InputValidation,evaluated:usize,unchanged:bool,equality:DictionaryEquality,wires:WireEquality,definition:DefinitionEquality,bodies:Option<(TreeRef,TreeRef)>,closing:bool,park_rank:usize,progress:RetainedCloneProgress}
macro_rules! settle{($poll:expr)=>{match $poll{RetainedWorkPoll::Pending{..}=>return Ok(BudgetedEvalStep::Working),RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error())?}}}
macro_rules! refuse{($state:ident,$body:ident,$refused:expr)=>{{$body.refused=Some($refused);if let Some(input)=$body.input.replace(Dictionary::new()){$body.displaced=displace(EvalDisplaced::Dictionary(input));}$state.phase=7;}}}
macro_rules! exit{($result:expr)=>{match $result{Ok(step)=>step,Err(RetirementPollExit::Pending(_))=>return Ok(BudgetedEvalStep::Working),Err(RetirementPollExit::Failed(failure))=>return Err(failure.into_value_error().into())}}}
impl BudgetedEvalState{
 /// 🌱️ Moves the whole preborn original source roster without allocation, decomposition, or release.
 pub fn new(tree:SharedOwner<Tree>,seeds:SharedOwner<HistoryFoldIndex<String,Dictionary>>,dirty:HistoryFoldIndex<String,()>,infos:SharedOwner<HistoryFoldIndex<String,OperatorInfo>>,registry:SharedRegistry,previous:Option<SharedOwner<EvalChannels>>)->Self{Self{cache_read:NeuralCacheRead::new(),owners:ManuallyDrop::new(Some(EvalOwners{topology:Some(BudgetedEvalTopology::new(tree)),seeds,dirty,infos,registry,previous,previous_tree:None,recorder:None,observed:None,observed_shared:None,cache:None,channels:Some(EvalChannels::default()),input:None,seed:None,merge:None,displaced:None,entry:None,port_value:None,staged_value:None,staged_key:None,staged_dictionary:None,buffer:Vec::new(),plan:OperatorPlanCursor::new(),finish:OperatorFinishCursor::new(),slots:None,wave:None,pending_stage:None,pending:Vec::new(),remaining:Vec::new(),remaining_key:None,frames:Vec::new(),invocation:None,refused:None,literal:None,written:None,failed:None})),retirement:None,job:None,origin:None,phase:0,rank:0,node:0,synapse:0,slot:0,offset:0,column:0,return_phase:0,kind_input:false,kind_output:false,port_out:false,port_rank:0,param_rank:0,scan_edge:0,entry_return:0,variadic:false,into_slots:false,validation:InputValidation::default(),evaluated:0,unchanged:false,equality:Default::default(),wires:Default::default(),definition:Default::default(),bodies:None,closing:false,park_rank:0,progress:Default::default(),}}
 /// 🔗️ Captures the actual session cache lease before normal evaluation starts.
 pub fn with_cache(mut self,cache:SharedOwner<NeuralCache>)->Self{self.owners.as_mut().unwrap().cache=Some(cache);self}
 /// ⏮️ Admits the tree the previous channels were computed from; a node whose assembled inputs and definition equal
 /// that run shares its output instead of being evaluated, unless `dirty` names it.
 pub fn with_previous_tree(mut self,tree:SharedOwner<Tree>)->Self{self.owners.as_mut().unwrap().previous_tree=Some(tree);self}
 /// 📼️ Keeps the values inside the open levels `recorder` asks for, sharing each body's channels instead of retiring them.
 pub fn observing(mut self,recorder:LevelRecorder)->Self{self.owners.as_mut().unwrap().recorder=Some(recorder);self}
 /// 📤️ Moves the recorder out once the evaluation completed; its `records` are the whole store of the open levels.
 pub fn take_recorder(&mut self)->Option<LevelRecorder>{self.owners.as_mut()?.recorder.take()}
 /// 🔢️ How many operator nodes this evaluation dispatched instead of sharing.
 pub fn evaluated_neurons(&self)->usize{self.evaluated}
 pub fn source(&self)->Option<&SharedOwner<Tree>>{self.owners.as_ref()?.topology.as_ref()?.source()}
 pub fn normal_step_progress(&self)->RetainedCloneProgress{self.progress}
 fn demands<T:RetireOwned>(owner:&ControlledRetirement<T>,copy:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?})}
 /// 🪙️ Quotes each next actual topology, merge, row placement, or concrete job event.
 pub fn next_step_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  if self.closing{return Err(ValueError::literal(ValueRefusalKind::Canceled,"original evaluation state is closing"))}let body=self.owners.as_ref().unwrap();if let Some(owner)=body.displaced.as_ref(){return Self::demands(owner,copy)}let topology=body.topology.as_ref().unwrap();if self.phase==0{return topology.next_demands(copy)}let tree=topology.tree();
  if matches!(self.phase,5|11){return body.merge.as_ref().unwrap().next_demands(copy)}if matches!(self.phase,6|12){return body.merge.as_ref().unwrap().next_close_demands(copy)}
  if self.phase==8{let id=&tree.neurons[self.node].id;return Ok(RetirementDemand{copy_bytes:if body.buffer.capacity()>=id.len(){id.len().saturating_sub(body.buffer.len()).min(copy)}else{0},capacity_bytes:if body.buffer.capacity()<id.len(){id.len()}else{0},depth:1,..Default::default()})}
  if self.phase==9{let index=if self.column==0{&body.channels.as_ref().unwrap().inputs}else{&body.channels.as_ref().unwrap().outputs};let key=body.staged_key.as_ref().unwrap();return Ok(RetirementDemand{copy_bytes:index.next_insert_copy_byte_demand(key)?,capacity_bytes:index.next_insert_capacity_byte_demand(key,copy)?,release_bytes:index.next_insert_release_byte_demand(key)?,depth:index.next_insert_depth_demand(key)?})}
  if self.phase==80{let id=&tree.neurons[self.node].id;let length=level_bytes(&body.frames,id);return Ok(RetirementDemand{copy_bytes:if body.buffer.capacity()<length{0}else{length},capacity_bytes:if body.buffer.capacity()<length{length}else{0},depth:1,..Default::default()})}
  if self.phase==81{return SharedOwner::<EvalChannels>::source_admission_demand()}
  if matches!(self.phase,82|83){let records=body.recorder.as_ref().map(|recorder|&recorder.records);let room=records.map_or(0,Self::record_room);return Ok(RetirementDemand{copy_bytes:if room==0{size_of::<LevelRecord>()}else{0},capacity_bytes:room*size_of::<LevelRecord>(),release_bytes:if room==0{0}else{records.map_or(0,Vec::capacity)*size_of::<LevelRecord>()},depth:1,..Default::default()})}
  if matches!(self.phase,40|41|43|44){return Ok(RetirementDemand{copy_bytes:1,depth:1,..Default::default()})}
  if self.phase==42{return Ok(RetirementDemand{copy_bytes:Self::SHARE_BYTES,depth:1,..Default::default()})}
  if self.phase==35{if body.slots.is_none(){return Ok(RetirementDemand{depth:1,..Default::default()})}let info=declared_operator_info(&tree.neurons[self.node],&body.infos,body.registry.operator_info(&tree.neurons[self.node].kind));return Ok(Self::text_demands(&body.buffer,info.and_then(|info|info.variadic_input.as_ref()).map_or("",|spec|spec.slot_key.as_str()),copy))}
  if self.phase==38{let neuron=&tree.neurons[self.node];let spec=declared_operator_info(neuron,&body.infos,body.registry.operator_info(&neuron.kind)).and_then(|info|info.inputs.get(self.param_rank));let mut demand=Self::text_demands(&body.buffer,spec.map_or("",|spec|spec.name.as_str()),copy);if demand.copy_bytes==0&&demand.capacity_bytes==0{demand.capacity_bytes=Self::default_bytes(spec.and_then(|spec|spec.default.as_ref()));}return Ok(demand)}
  if self.phase==48{let room=Self::pending_room(&body.pending,tree.neurons.len());return Ok(RetirementDemand{capacity_bytes:room*size_of::<crate::PendingExtensionEval>(),release_bytes:if room==0{0}else{body.pending.capacity()*size_of::<crate::PendingExtensionEval>()},depth:1,..Default::default()})}
  if self.phase==61{return body.entry.as_ref().unwrap().next_demands(copy)}if self.phase==62{return body.entry.as_ref().unwrap().next_close_demands(copy)}
  if self.phase==65{let room=Self::frame_room(&body.frames);return Ok(RetirementDemand{capacity_bytes:room*size_of::<CallerFrame>(),release_bytes:if room==0{0}else{body.frames.capacity()*size_of::<CallerFrame>()},depth:1,..Default::default()})}
  if self.phase==60{return Ok(RetirementDemand{capacity_bytes:body.invocation.as_ref().map_or(0,Invocation::next_write_bytes),depth:1,..Default::default()})}
  if self.phase==70{return Ok(RetirementDemand{depth:1,..Default::default()})}
  if self.phase==49{return Ok(RetirementDemand{capacity_bytes:if body.remaining.capacity()<tree.neurons.len(){tree.neurons.len()*size_of::<String>()}else{0},depth:1,..Default::default()})}
  if self.phase==51{return Ok(RetirementDemand{copy_bytes:body.remaining.get(self.park_rank).map_or(0,|id|id.len().min(tree.synapses[self.synapse].from.len()).saturating_sub(self.offset).min(copy)),depth:1,..Default::default()})}
  if self.phase==52{let id=&tree.neurons[self.node].id;return Ok(RetirementDemand{copy_bytes:if body.buffer.capacity()>=id.len(){id.len().saturating_sub(body.buffer.len()).min(copy)}else{0},capacity_bytes:if body.buffer.capacity()<id.len(){id.len()}else{0},depth:1,..Default::default()})}
  if self.phase==56{return body.wave.as_ref().unwrap().next_demands(Self::owner_id(&body.frames,tree,self.node),copy)}
  if self.phase==57{return self.cache_read.next_demands(body.cache.as_ref().unwrap(),body.pending_stage.as_ref().unwrap().node_hash,copy)}
  if self.phase==58{return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<crate::PendingExtensionEval>>()+size_of::<ControlledRetirement<EvalDisplaced>>(),depth:1,..Default::default()})}
  if self.phase==54{return body.wave.as_ref().unwrap().next_close_demands(copy)}
  if self.phase==15{return body.registry.next_dispatch_job_demands(&tree.neurons[self.node].kind,&body.input,&body.plan,copy)}
  if self.phase==22{return body.registry.next_finish_job_demands(&tree.neurons[self.node].kind,&body.staged_dictionary,&body.finish,copy)}
  if matches!(self.phase,29|33){return body.entry.as_ref().unwrap().next_demands(copy)}
  if matches!(self.phase,34){return body.entry.as_ref().unwrap().next_close_demands(copy)}
  if self.phase==26{return SharedOwner::<Value>::source_admission_demand()}
  if self.phase==27{return Ok(Self::text_demands(&body.buffer,Self::port_key(self.variadic,&tree.synapses[self.synapse].to_port),copy))}
  if self.phase==24{return Ok(RetirementDemand{copy_bytes:tree.synapses[self.synapse].from_port.len().saturating_sub(self.offset).min(copy),depth:1,..Default::default()})}
  if self.phase==25{let output=body.channels.as_ref().unwrap().outputs.slot_entry(self.slot).unwrap().1;return Ok(RetirementDemand{copy_bytes:output.entry_at_rank(self.port_rank).map_or(0,|(key,_)|key.len().min(tree.synapses[self.synapse].from_port.len()).saturating_sub(self.offset).min(copy)),depth:1,..Default::default()})}
  if self.phase==31{return Ok(RetirementDemand{copy_bytes:tree.synapses.get(self.scan_edge).map_or(0,|edge|edge.to.len().min(tree.neurons[self.node].id.len()).saturating_sub(self.offset).min(copy)),depth:1,..Default::default()})}
  if self.phase==32{return Ok(RetirementDemand{copy_bytes:tree.synapses[self.scan_edge].to_port.len().min(tree.neurons[self.node].params.entry_at_rank(self.param_rank).unwrap().0.len()).saturating_sub(self.offset).min(copy),depth:1,..Default::default()})}
  if self.phase==16{let job=self.job.as_ref().unwrap();return Ok(RetirementDemand{copy_bytes:job.next_step_copy_byte_demand()?,capacity_bytes:job.next_step_capacity_byte_demand(copy)?,release_bytes:job.next_step_release_byte_demand()?,depth:job.next_step_depth_demand()?})}
  if self.phase==17{let job=self.job.as_ref().unwrap();return if job.terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of_val(job.as_ref()),depth:1,..Default::default()})}else{Ok(RetirementDemand{copy_bytes:job.next_close_copy_byte_demand()?,capacity_bytes:job.next_close_capacity_byte_demand(copy)?,release_bytes:job.next_close_release_byte_demand()?,depth:job.next_close_depth_demand()?})}}
  let bytes=match self.phase{2=>body.seeds.slot_entry(self.slot).map_or(0,|(key,_)|usize::from(self.offset<key.len().min(tree.neurons[self.node].id.len()))),3=>tree.synapses.get(self.synapse).map_or(0,|edge|usize::from(self.offset<edge.to.len().min(tree.neurons[self.node].id.len()))),4=>body.channels.as_ref().unwrap().outputs.slot_entry(self.slot).map_or(0,|(key,_)|usize::from(self.offset<key.len().min(tree.synapses[self.synapse].from.len()))),13=>usize::from(self.offset<tree.neurons[self.node].kind.len()),_=>0};Ok(RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()})
 }
 const SHARE_BYTES:usize=2*size_of::<Option<Dictionary>>()+size_of::<ControlledRetirement<EvalDisplaced>>();
 fn text_demands(buffer:&Vec<u8>,text:&str,copy:usize)->RetirementDemand{let length=text.len();RetirementDemand{copy_bytes:if buffer.capacity()>=length{length.saturating_sub(buffer.len()).min(copy)}else{0},capacity_bytes:if buffer.capacity()<length{length}else{0},depth:1,..Default::default()}}
 fn default_bytes(value:Option<&Value>)->usize{match value{Some(Value::Atom(Atom::String(text)))=>text.len(),_=>0}}
 fn port_key(variadic:bool,to_port:&str)->&str{if variadic{variadic_port_id(to_port)}else{to_port}}
 fn pending_room(pending:&Vec<crate::PendingExtensionEval>,nodes:usize)->usize{if pending.len()<pending.capacity(){0}else{(pending.capacity()*2).max(nodes).max(1)}}
 fn record_room(records:&Vec<LevelRecord>)->usize{if records.len()<records.capacity(){0}else{(records.capacity()*2).max(4)}}
 fn frame_room(frames:&Vec<CallerFrame>)->usize{if frames.len()<frames.capacity(){0}else{(frames.capacity()*2).max(4)}}
 fn owner_id<'a>(frames:&'a [CallerFrame],tree:&'a Tree,node:usize)->&'a str{match frames.first(){Some(root)=>&root.topology.tree().neurons[root.node].id,None=>&tree.neurons[node].id}}
 fn compare(offset:&mut usize,left:&str,right:&str,grant:RetainedCloneGrant,progress:&mut RetainedCloneProgress)->Option<bool>{let length=left.len().min(right.len());let count=(length-*offset).min(grant.maximum_copy_bytes);if count==0&&*offset<length{return None}let same=left.as_bytes()[*offset..*offset+count]==right.as_bytes()[*offset..*offset+count];*offset+=count;*progress=RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()};if !same{*offset=0;Some(false)}else if *offset==length{*offset=0;Some(left.len()==right.len())}else{None}}
 pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<BudgetedEvalStep,OperatorWorkFailure>{
  self.progress=Default::default();if cx.is_cancelled()||cx.should_yield(){return Ok(BudgetedEvalStep::Working)}let grant=cx.retained_grant();let d=self.next_step_demands(grant.maximum_copy_bytes)?;if grant.maximum_items==0||grant.maximum_copy_bytes<d.copy_bytes||grant.maximum_capacity_bytes<d.capacity_bytes||grant.maximum_release_bytes<d.release_bytes||grant.maximum_depth<d.depth{return Ok(BudgetedEvalStep::Working)}
  let origin=(cx.operation().0,cx.generation().0);if self.origin.is_some_and(|original|original!=origin){cx.consume_fuel(1);return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original evaluation initiating operation changed").into())}self.origin=Some(origin);
  if self.phase==16&&self.owners.as_ref().unwrap().displaced.is_none(){let job=self.job.as_mut().unwrap();let result=job.step(cx);self.progress=result.as_ref().map_or_else(OperatorWorkFailure::retained_progress,|(_,progress)|*progress);let result=match result{Err(OperatorWorkFailure::Evaluation{primary,..}) if node_failure(&primary)=>{job.cancel();self.owners.as_mut().unwrap().failed=Some(primary);self.phase=17;cx.consume_retained(self.progress).map_err(semio_framework_job::OriginalTurnFailure::from)?;return Ok(BudgetedEvalStep::Working)},other=>other?};match result{(OperatorJobStep::Working(_),_)=>{},(OperatorJobStep::Done(output),_)=>{self.owners.as_mut().unwrap().staged_dictionary=Some(output);self.phase=17;},(OperatorJobStep::Cancelled(_),_)=>return Err(EvalError::Retained(ValueError::literal(ValueRefusalKind::Canceled,"original operator job was canceled")).into())}return Ok(BudgetedEvalStep::Working)}
  let outcome=cx.with_original_effect(RetainedCloneGrant{maximum_items:1,..grant},|_,effect|self.advance(EvalStepBudget::dispatches(1),effect)).map_err(OperatorWorkFailure::from)?;
  let Some((result,performed))=outcome else{return Ok(BudgetedEvalStep::Working)};
  let moved=self.progress!=Default::default()||result.is_err();
  if performed!=0{cx.consume_work(performed)}else if moved{cx.consume_fuel(1)}
  match result{Ok(step)=>{cx.consume_retained(self.progress).map_err(semio_framework_job::OriginalTurnFailure::from)?;Ok(step)},Err(error)=>Err(OperatorWorkFailure::debit_evaluation(error,self.progress,cx))}
 }
 fn advance(&mut self,budget:EvalStepBudget,effect:&mut RetainedAllocationEffect<'_>)->Result<BudgetedEvalStep,EvalError>{
  let grant=effect.grant();if self.closing{return Err(ValueError::literal(ValueRefusalKind::Canceled,"original evaluation state is closing").into())}if grant.maximum_items==0||budget.dispatches==0{return Ok(BudgetedEvalStep::Working)}let child=self.owners.as_ref().unwrap().displaced.is_some()||matches!(self.phase,0|5|6|11|12|15|16|17|22|29|33|34|54|56|61|62);if !child{let demand=self.next_step_demands(grant.maximum_copy_bytes)?;if grant.maximum_depth<demand.depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original evaluation event requires admitted depth").into())}if grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes{return Ok(BudgetedEvalStep::Working)}}
  let body=self.owners.as_mut().unwrap();self.progress=RetainedCloneProgress{copied_items:1,..Default::default()};
  if let Some(owner)=body.displaced.as_mut(){let poll=owner.step(grant.maximum_copy_bytes,effect);self.progress=owner.step_progress();settle!(poll);if owner.terminal_is_empty(){body.displaced=None}return Ok(BudgetedEvalStep::Working)}
  if self.phase==0{let owner=body.topology.as_mut().unwrap();let result=owner.step(effect);self.progress=owner.step_progress();result?;if owner.is_complete(){self.phase=1}return Ok(BudgetedEvalStep::Working)}
  let topology=body.topology.as_ref().unwrap();let tree=topology.tree();
  match self.phase{
   1=>{if let Some(index)=topology.order_at(self.rank){self.node=index;self.synapse=0;self.slot=0;self.offset=0;self.phase=2;self.unchanged=false;body.input=Some(Dictionary::new());body.plan=OperatorPlanCursor::new();body.finish=OperatorFinishCursor::new();self.cache_read=NeuralCacheRead::new();body.literal=None;let neuron=&tree.neurons[index];self.variadic=declared_operator_info(neuron,&body.infos,body.registry.operator_info(&neuron.kind)).is_some_and(|info|info.variadic_input.is_some());}else if !body.frames.is_empty(){self.phase=70;}else if body.recorder.as_ref().is_some_and(|recorder|!recorder.former.is_empty()){self.phase=83;}else{self.phase=255;return Ok(BudgetedEvalStep::Complete(BudgetedEval{channels:body.channels.take().unwrap(),remaining:std::mem::take(&mut body.remaining),pending_extensions:std::mem::take(&mut body.pending)}))}},
   2=>{if !body.frames.is_empty()||self.slot==body.seeds.slot_count(){self.phase=3;self.slot=0;self.offset=0;}else if let Some((key,value))=body.seeds.slot_entry(self.slot){match Self::compare(&mut self.offset,key,&tree.neurons[self.node].id,grant,&mut self.progress){Some(true)=>{body.seed=Some(value.clone());self.phase=3;self.slot=0;},Some(false)=>self.slot+=1,None=>{}}}else{self.slot+=1;}},
   3=>{if let Some(edge)=tree.synapses.get(self.synapse){match Self::compare(&mut self.offset,&edge.to,&tree.neurons[self.node].id,grant,&mut self.progress){Some(true)=>{self.slot=0;self.park_rank=0;self.phase=51;},Some(false)=>self.synapse+=1,None=>{}}}else{self.phase=35;}},
   4=>{let index=&body.channels.as_ref().unwrap().outputs;if self.slot==index.slot_count(){self.synapse+=1;self.slot=0;self.phase=3;}else if let Some((key,value))=index.slot_entry(self.slot){match Self::compare(&mut self.offset,key,&tree.synapses[self.synapse].from,grant,&mut self.progress){Some(true)=>{let edge=&tree.synapses[self.synapse];let neuron=&tree.neurons[self.node];if failure_of(value).is_some()&&!is_disabled_answer(value)&&accepts_errors(neuron,&body.infos,body.registry.operator_info(&neuron.kind),&edge.to_port){body.staged_value=caught_failure(&edge.from,value);self.phase=26;}else if let Some(message)=failure_of(value){let refused=if value.get("source").is_some(){Invocation::answer(value.clone())}else{Invocation::refused(&edge.from,message,value.get(FAULT_KEY))};refuse!(self,body,refused);}else if edge.from_port.is_empty()&&edge.to_port.is_empty()&&!self.variadic{body.merge=Some(BudgetedInputMerge::new(body.input.take().unwrap(),value.clone()));self.phase=5;}else{self.offset=0;self.port_out=edge.from_port.len()==3;self.phase=24;}},Some(false)=>self.slot+=1,None=>{}}}else{self.slot+=1;}},
   5|11=>{let owner=body.merge.as_mut().unwrap();let result=owner.step(effect);self.progress=owner.step_progress();exit!(result);if owner.is_complete(){self.phase=if self.phase==5{19}else{20};}},
   19|20=>{let owner=body.merge.as_mut().unwrap();let(output,progress)=owner.take_output(grant)?;self.progress=progress;if let Some(output)=output{body.input=Some(output);owner.begin_close();self.phase=if self.phase==19{6}else{12};}},
   6|12=>{let owner=body.merge.as_mut().unwrap();let poll=owner.close_step(grant.maximum_copy_bytes,effect);self.progress=owner.step_progress();settle!(poll);if owner.terminal_is_empty(){body.merge=None;if self.phase==6{self.synapse+=1;self.phase=3;}else{self.phase=13;self.offset=0;self.kind_input=tree.neurons[self.node].kind.len()==crate::INPUT_KIND.len();self.kind_output=tree.neurons[self.node].kind.len()==crate::OUTPUT_KIND.len();}}},
   7=>{if let Some(slots)=body.slots.take(){body.displaced=displace(EvalDisplaced::Dictionary(slots));return Ok(BudgetedEvalStep::Working)}body.staged_dictionary=Some(body.input.as_ref().unwrap().clone());self.column=0;self.return_phase=10;self.phase=8;},
   8=>{let source=&tree.neurons[self.node].id;if body.buffer.capacity()<source.len(){body.buffer.try_reserve_exact(source.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original channel key allocation refused"))?;self.progress.retained_capacity_bytes=source.len();}else if body.buffer.len()<source.len(){let start=body.buffer.len();let count=(source.len()-start).min(grant.maximum_copy_bytes);body.buffer.extend_from_slice(&source.as_bytes()[start..start+count]);self.progress.copied_bytes=count;}else{body.staged_key=Some(unsafe{String::from_utf8_unchecked(std::mem::take(&mut body.buffer))});self.phase=9;}},
   9=>{let index=if self.column==0{&mut body.channels.as_mut().unwrap().inputs}else{&mut body.channels.as_mut().unwrap().outputs};let key=body.staged_key.as_ref().unwrap();if index.next_insert_capacity_byte_demand(key,grant.maximum_copy_bytes)?!=0{match index.reserve_insert_step(key,grant){Ok(progress)=>self.progress=progress,Err((error,progress))=>{self.progress=progress;return Err(error.into())}}}else{match index.insert_reserved(body.staged_key.take().unwrap(),body.staged_dictionary.take().unwrap(),grant){Ok((previous,progress))=>{self.progress=progress;if let Some(previous)=previous{body.displaced=Some(ControlledRetirement::new(EvalDisplaced::Dictionary(previous)).unwrap_or_else(|_|unreachable!("original channel dictionary declares retirement")));}self.phase=self.return_phase;},Err((error,key,value))=>{body.staged_key=Some(key);body.staged_dictionary=Some(value);return Err(error.into())}}}},
   10=>{self.param_rank=0;self.phase=30;if body.refused.is_some(){self.param_rank=tree.neurons[self.node].params.len();}else if is_function(&tree.neurons[self.node]){let root=topology.source().unwrap();body.literal=function_tree(root,&tree.neurons[self.node]).ok().zip(mode_of(&tree.neurons[self.node]).ok()).map(|(tree,mode)|(TreeRef::new(tree),mode));}if body.refused.is_none()&&!body.owes_level(tree,self.node)&&body.previous_run(&tree.neurons[self.node],self.node).is_some(){self.equality=Default::default();self.phase=40;}},
   13=>{let kind=tree.neurons[self.node].kind.as_bytes();let count=(kind.len()-self.offset).min(grant.maximum_copy_bytes);for offset in self.offset..self.offset+count{self.kind_input&=crate::INPUT_KIND.as_bytes().get(offset)==Some(&kind[offset]);self.kind_output&=crate::OUTPUT_KIND.as_bytes().get(offset)==Some(&kind[offset]);}self.offset+=count;self.progress.copied_bytes=count;if self.offset==kind.len(){self.phase=14;}},
   14=>{let neuron=&tree.neurons[self.node];if let Some(seed)=body.seed.take(){body.staged_dictionary=Some(seed);body.displaced=displace(EvalDisplaced::Seeded(body.input.take().unwrap(),body.refused.take()));self.phase=18;}else if disables(&neuron.params){body.invocation=Some(Invocation::disabled(&neuron.id));body.displaced=displace(EvalDisplaced::Seeded(body.input.take().unwrap(),body.refused.take()));self.phase=60;}else if !body.frames.is_empty()&&neuron.kind==INPUT_KIND{let name=channel_name(neuron);body.invocation=Some(match body.frames.last().unwrap().invocation.body().get(name){Some(value)=>Invocation::seed(value),None=>Invocation::failure(format!("missing input `{name}`"),Some(fault("missingInput",&[("port",name)])),None)});self.phase=60;}else if let Some(refused)=body.refused.take(){body.invocation=Some(refused);self.phase=60;}else if self.kind_input||self.kind_output{body.staged_dictionary=body.input.take();self.phase=18;}else if self.unchanged{self.phase=42;}else if is_function(neuron){if body.observed_depth(tree,self.node).is_some(){let frames=&body.frames;if let Some(recorder)=body.recorder.as_mut(){recorder.enter(|path|level_is(path,frames,Some(&neuron.id)));}}let root=topology.source().unwrap();let input=body.input.take().unwrap();body.invocation=Some(Invocation::function(root,neuron,input,body.frames.len()));self.phase=60;}else{self.evaluated+=1;self.phase=15;}},
   40=>{let mut copied=0;let same=match body.previous_run(&tree.neurons[self.node],self.node){Some((input,_,_))=>self.equality.step(body.input.as_ref().unwrap(),input,grant.maximum_copy_bytes,&mut copied),None=>Some(false)};self.progress.copied_bytes=copied;match same{Some(true)=>{self.equality=Default::default();self.phase=43;},Some(false)=>self.phase=30,None=>{}}},
   43=>{let neuron=&tree.neurons[self.node];let mut copied=0;let same=match body.previous_run(neuron,self.node){Some((_,_,former))=>self.equality.step(&neuron.params,&former.params,grant.maximum_copy_bytes,&mut copied),None=>Some(false)};self.progress.copied_bytes=copied;match same{Some(true)=>{self.wires=Default::default();self.phase=44;},Some(false)=>self.phase=30,None=>{}}},
   44=>{let neuron=&tree.neurons[self.node];let mut copied=0;let same=match body.previous_scope(neuron){Some((_,scope))=>self.wires.step(&tree.synapses,&scope.synapses,&neuron.id,grant.maximum_copy_bytes,&mut copied),None=>Some(false)};self.progress.copied_bytes=copied;match same{Some(true) if is_function(neuron)=>{let root=topology.source().unwrap();self.bodies=match(body.previous_run(neuron,self.node),body.previous_tree.as_deref()){(Some((_,_,former)),Some(previous))=>function_tree(root,neuron).ok().zip(function_tree(previous,former).ok()).map(|(current,previous)|(TreeRef::new(current),TreeRef::new(previous))),_=>None};self.definition=Default::default();self.phase=if self.bodies.is_some(){41}else{30};},Some(true)=>{self.unchanged=true;self.phase=30;},Some(false)=>self.phase=30,None=>{}}},
   41=>{let(current,previous)=self.bodies.ok_or_else(||ValueError::invariant("original function definitions absent"))?;let mut copied=0;let same=self.definition.step(current.get(),previous.get(),CALL_KIND,grant.maximum_copy_bytes,&mut copied);self.progress.copied_bytes=copied;match same{Some(same)=>{self.unchanged=same;self.phase=30;},None=>{}}},
   42=>{let output=body.previous_run(&tree.neurons[self.node],self.node).map(|(_,output,_)|output.clone()).ok_or_else(||ValueError::invariant("original previous output absent"))?;body.staged_dictionary=Some(output);body.displaced=displace(EvalDisplaced::Dictionary(body.input.take().unwrap()));self.progress.copied_bytes=Self::SHARE_BYTES;self.phase=18;},
   24=>{let port=tree.synapses[self.synapse].from_port.as_bytes();let count=(port.len()-self.offset).min(grant.maximum_copy_bytes);for index in self.offset..self.offset+count{self.port_out&=b"out".get(index)==Some(&port[index]);}self.offset+=count;self.progress.copied_bytes=count;if self.offset==port.len(){self.offset=0;self.port_rank=0;self.phase=if port.is_empty(){26}else{25};}},
   25=>{let output=body.channels.as_ref().unwrap().outputs.slot_entry(self.slot).unwrap().1;if let Some((key,_))=output.entry_at_rank(self.port_rank){match Self::compare(&mut self.offset,key,&tree.synapses[self.synapse].from_port,grant,&mut self.progress){Some(true)=>{body.port_value=Some(output.pairs().value_shared_at_rank(self.port_rank).unwrap());self.phase=23;},Some(false)=>self.port_rank+=1,None=>{}}}else if self.port_out{if output.len()==1&&output.schema().is_none(){body.port_value=Some(output.pairs().value_shared_at_rank(0).unwrap());self.phase=23;}else{self.phase=26;}}else{let edge=&tree.synapses[self.synapse];let refused=Invocation::failure(format!("node `{}` has no channel `{}`",edge.from,edge.from_port),Some(fault("noChannel",&[("node",&edge.from),("channel",&edge.from_port)])),Some(&edge.from));refuse!(self,body,refused);}},
   26=>{if body.staged_value.is_none(){body.staged_value=Some(Value::Dictionary(match body.staged_dictionary.take(){Some(dictionary)=>dictionary,None=>body.channels.as_ref().unwrap().outputs.slot_entry(self.slot).unwrap().1.clone()}))}let admitted=SharedOwner::<Value>::admit_from(&mut body.staged_value,&mut body.port_value,effect);match admitted.result{Ok(step)=>{self.progress=step.progress();if body.port_value.is_some(){self.phase=23}},Err(error)=>{self.progress=error.retained_progress();return Err(error.into())}}},
   23=>{if tree.synapses[self.synapse].to_port.is_empty()&&!self.variadic{if let Value::Dictionary(dictionary)=&**body.port_value.as_ref().unwrap(){body.merge=Some(BudgetedInputMerge::new(body.input.take().unwrap(),dictionary.clone()));self.phase=5;}else{self.synapse+=1;self.phase=3;}body.displaced=Some(ControlledRetirement::new(EvalDisplaced::Port(body.port_value.take().unwrap())).unwrap_or_else(|_|unreachable!("original channel value lease declares closure")));}else{self.phase=27;}},
   27=>{let port=Self::port_key(self.variadic,&tree.synapses[self.synapse].to_port);if body.buffer.capacity()<port.len(){body.buffer.try_reserve_exact(port.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original port text allocation refused"))?;self.progress.retained_capacity_bytes=body.buffer.capacity();}else if body.buffer.len()<port.len(){let start=body.buffer.len();let count=(port.len()-start).min(grant.maximum_copy_bytes);body.buffer.extend_from_slice(&port.as_bytes()[start..start+count]);self.progress.copied_bytes=count;}else{body.staged_key=Some(unsafe{String::from_utf8_unchecked(std::mem::take(&mut body.buffer))});self.phase=28;}},
   28=>{let base=if self.variadic{self.into_slots=true;body.slots.take().unwrap_or_else(Dictionary::new)}else{body.input.take().unwrap()};body.entry=Some(BudgetedOwnedEntry::from_shared_value(base,body.staged_key.take().unwrap(),body.port_value.take().unwrap()));self.entry_return=3;self.phase=29;},
   29|33=>{let owner=body.entry.as_mut().unwrap();let poll=owner.step(grant.maximum_copy_bytes,effect);self.progress=owner.step_progress();if let Some(output)=settle!(poll){if self.into_slots{body.slots=Some(output);}else{body.input=Some(output);}self.phase=34;}},
   30=>{if self.param_rank==tree.neurons[self.node].params.len(){self.phase=13;self.offset=0;self.kind_input=tree.neurons[self.node].kind.len()==crate::INPUT_KIND.len();self.kind_output=tree.neurons[self.node].kind.len()==crate::OUTPUT_KIND.len();}else{self.scan_edge=0;self.offset=0;self.phase=31;}},
   31=>{if let Some(edge)=tree.synapses.get(self.scan_edge){match Self::compare(&mut self.offset,&edge.to,&tree.neurons[self.node].id,grant,&mut self.progress){Some(true) if !edge.to_port.is_empty()=>self.phase=32,Some(_)=>self.scan_edge+=1,None=>{}}}else if is_metadata(tree.neurons[self.node].params.entry_at_rank(self.param_rank).unwrap().0){self.param_rank+=1;self.phase=30;}else if is_function(&tree.neurons[self.node])&&!body.literal.is_some_and(|(function,mode)|accepts_literal(function.get(),mode,tree.neurons[self.node].params.entry_at_rank(self.param_rank).unwrap().0)){self.param_rank+=1;self.phase=30;}else{let(key,value)=tree.neurons[self.node].params.pairs().entry_shared_at_rank(self.param_rank).unwrap();body.entry=Some(BudgetedOwnedEntry::from_shared(body.input.take().unwrap(),key,value));self.entry_return=30;self.phase=33;}},
   32=>{let key=tree.neurons[self.node].params.entry_at_rank(self.param_rank).unwrap().0;match Self::compare(&mut self.offset,&tree.synapses[self.scan_edge].to_port,key,grant,&mut self.progress){Some(true)=>{self.param_rank+=1;self.phase=30;},Some(false)=>{self.scan_edge+=1;self.phase=31;},None=>{}}},
   34=>{let owner=body.entry.as_mut().unwrap();let poll=owner.close_step(grant.maximum_copy_bytes,effect);self.progress=owner.step_progress();settle!(poll);if owner.terminal_is_empty(){body.entry=None;self.into_slots=false;match self.entry_return{3=>self.synapse+=1,36=>{},_=>self.param_rank+=1}self.phase=self.entry_return;}},
   35=>{if body.slots.is_none(){self.phase=36;}else{let neuron=&tree.neurons[self.node];let key=declared_operator_info(neuron,&body.infos,body.registry.operator_info(&neuron.kind)).and_then(|info|info.variadic_input.as_ref()).map_or("",|spec|spec.slot_key.as_str());if body.buffer.capacity()<key.len(){body.buffer.try_reserve_exact(key.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original variadic slot key reservation refused"))?;self.progress.retained_capacity_bytes=body.buffer.capacity();}else if body.buffer.len()<key.len(){let start=body.buffer.len();let count=(key.len()-start).min(grant.maximum_copy_bytes);body.buffer.extend_from_slice(&key.as_bytes()[start..start+count]);self.progress.copied_bytes=count;}else{let key=unsafe{String::from_utf8_unchecked(std::mem::take(&mut body.buffer))};let slots=Value::Dictionary(body.slots.take().unwrap());body.entry=Some(BudgetedOwnedEntry::new(body.input.take().unwrap(),key,slots));self.entry_return=36;self.phase=29;}}},
   36=>{self.param_rank=0;self.validation=InputValidation::default();self.phase=37;},
   37=>{let neuron=&tree.neurons[self.node];match declared_operator_info(neuron,&body.infos,body.registry.operator_info(&neuron.kind)){Some(info) if self.param_rank<info.inputs.len()=>{if missing_default(info,self.param_rank,body.input.as_ref().unwrap()).is_some(){self.phase=38;}else{self.param_rank+=1;}},_=>self.phase=39}},
   38=>{let neuron=&tree.neurons[self.node];let Some((name,default))=declared_operator_info(neuron,&body.infos,body.registry.operator_info(&neuron.kind)).and_then(|info|missing_default(info,self.param_rank,body.input.as_ref().unwrap()))else{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original declared default is absent").into())};if body.buffer.capacity()<name.len(){body.buffer.try_reserve_exact(name.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original default channel key reservation refused"))?;self.progress.retained_capacity_bytes=body.buffer.capacity();}else if body.buffer.len()<name.len(){let start=body.buffer.len();let count=(name.len()-start).min(grant.maximum_copy_bytes);body.buffer.extend_from_slice(&name.as_bytes()[start..start+count]);self.progress.copied_bytes=count;}else{let value=default.clone();self.progress.retained_capacity_bytes=Self::default_bytes(Some(&value));let key=unsafe{String::from_utf8_unchecked(std::mem::take(&mut body.buffer))};body.entry=Some(BudgetedOwnedEntry::new(body.input.take().unwrap(),key,value));self.entry_return=37;self.phase=33;}},
   39=>{let neuron=&tree.neurons[self.node];let info=declared_operator_info(neuron,&body.infos,body.registry.operator_info(&neuron.kind));match self.validation.step(body.input.as_ref().unwrap(),info,32){Some(Ok(()))=>self.phase=7,Some(Err(error))=>refuse!(self,body,Invocation::error(&error)),None=>{}}},
   48=>{let room=Self::pending_room(&body.pending,tree.neurons.len());if room!=0{let before=body.pending.capacity();body.pending.try_reserve_exact(room-body.pending.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original wave roster reservation refused"))?;self.progress.retained_capacity_bytes=body.pending.capacity()*size_of::<crate::PendingExtensionEval>();self.progress.released_bytes=before*size_of::<crate::PendingExtensionEval>();}self.phase=49;},
   49=>{let bytes=tree.neurons.len()*size_of::<String>();if bytes>0&&body.remaining.capacity()<tree.neurons.len(){body.remaining.try_reserve_exact(tree.neurons.len()-body.remaining.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original remaining roster reservation refused"))?;self.progress.retained_capacity_bytes=body.remaining.capacity()*size_of::<String>();}self.phase=if self.column==2{52}else{56};},
   51=>{if let Some(id)=body.remaining.get(self.park_rank){match Self::compare(&mut self.offset,id,&tree.synapses[self.synapse].from,grant,&mut self.progress){Some(true)=>self.phase=52,Some(false)=>self.park_rank+=1,None=>{}}}else{self.phase=4;self.slot=0;}},
   52=>{let id=&tree.neurons[self.node].id;if body.buffer.capacity()<id.len(){body.buffer.try_reserve_exact(id.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original remaining node text reservation refused"))?;self.progress.retained_capacity_bytes=body.buffer.capacity();}else if body.buffer.len()<id.len(){let start=body.buffer.len();let count=(id.len()-start).min(grant.maximum_copy_bytes);body.buffer.extend_from_slice(&id.as_bytes()[start..start+count]);self.progress.copied_bytes=count;}else{body.remaining_key=Some(unsafe{String::from_utf8_unchecked(std::mem::take(&mut body.buffer))});self.phase=53;}},
   53=>{body.remaining.push(body.remaining_key.take().unwrap());self.phase=21;},
   54=>{let child=body.wave.as_mut().unwrap();let poll=child.close_step(grant.maximum_copy_bytes,effect);self.progress=child.progress();settle!(poll);if child.terminal_is_empty(){body.wave=None;self.phase=if body.cache.is_some(){57}else{55};}},
   57=>{let turn=self.cache_read.advance(body.cache.as_ref().unwrap(),body.pending_stage.as_ref().unwrap().node_hash,grant);let advance=turn.result?;self.progress=advance.progress;if let Some(value)=advance.value{if let Some(output)=value{body.staged_dictionary=Some(output);self.phase=58;}else{self.phase=55;}}},
   58=>{self.progress.copied_bytes=2*size_of::<Option<crate::PendingExtensionEval>>()+size_of::<ControlledRetirement<EvalDisplaced>>();body.displaced=Some(ControlledRetirement::new(EvalDisplaced::Pending(body.pending_stage.take().unwrap())).unwrap_or_else(|_|unreachable!("original pending source declares retirement")));self.phase=18;},
   55=>{let stage=body.pending_stage.take().unwrap();if body.pending.iter().any(|pending|pending.node_hash==stage.node_hash){body.displaced=displace(EvalDisplaced::Pending(stage));}else{body.pending.push(stage);}self.phase=52;},
   56=>{let id=Self::owner_id(&body.frames,tree,self.node);let child=body.wave.as_mut().unwrap();let result=child.step(id,grant);self.progress=child.progress();if let Some(pending)=result?{body.pending_stage=Some(pending);child.begin_close();self.phase=54;}},
   15=>{let result=body.registry.dispatch_job(&tree.neurons[self.node].kind,&mut body.input,&mut body.plan,grant);self.progress=body.plan.step_progress();match result{Err(error) if node_failure(&error)=>{body.invocation=Some(Invocation::error(&error));if let Some(input)=body.input.take(){body.displaced=displace(EvalDisplaced::Dictionary(input));}self.phase=60;},result=>match result?{OperatorPlanStep::Working=>{},OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job))=>{self.job=Some(job);self.phase=16;},OperatorPlanStep::Admitted(OperatorPlanAdmission::Pending(plan))=>{body.wave=Some(wave::PendingWaveCursor::new(plan));self.phase=48;},OperatorPlanStep::Admitted(OperatorPlanAdmission::Immediate(input))=>{let result=body.registry.dispatch(&tree.neurons[self.node].kind,&input);body.displaced=displace(EvalDisplaced::Dictionary(input));match result{Ok(output)=>{body.staged_dictionary=Some(output);self.phase=18;},Err(error) if node_failure(&error)=>{body.invocation=Some(Invocation::error(&error));self.phase=60;},Err(error)=>return Err(error)}}}}},
   16=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original operator step requires its initiating context").into()),
   17=>{let job=self.job.as_mut().unwrap();if job.terminal_is_empty(){let bytes=size_of_val(job.as_ref());if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original completed job shell requires admitted depth").into())}if grant.maximum_release_bytes<bytes{self.progress=Default::default();return Ok(BudgetedEvalStep::Working)}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original completed job shell release exceeds its work ceiling").into())}drop(self.job.take());self.progress.released_bytes=bytes;if let Some(error)=body.failed.take(){body.invocation=Some(Invocation::error(&error));self.phase=60;}else{self.phase=22;}}else{let poll=job.close_step(effect);let RetainedWorkPoll::Complete(turn)=poll else{return Ok(BudgetedEvalStep::Working)};self.progress=turn.result.as_ref().map_or_else(|failure|failure.retained_progress(),|step|step.progress());turn.result.map_err(|failure|failure.into_value_error())?;}},
   22=>{let result=body.registry.finish_job(&tree.neurons[self.node].kind,&mut body.staged_dictionary,&mut body.finish,grant);self.progress=body.finish.step_progress();match result{Err(error) if node_failure(&error)=>{body.invocation=Some(Invocation::error(&error));if let Some(output)=body.staged_dictionary.take(){body.displaced=displace(EvalDisplaced::Dictionary(output));}self.phase=60;},result=>if let Some(output)=result?{body.staged_dictionary=Some(output);self.phase=18;}}},
   60=>{let Some(invocation)=body.invocation.as_mut()else{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original invocation is absent").into())};
    if let Some((slot,base,key,item))=invocation.next_write(){self.progress.retained_capacity_bytes=key.capacity();body.entry=Some(match item{Item::Owned(value)=>BudgetedOwnedEntry::new(base,key,value),Item::Shared(value)=>BudgetedOwnedEntry::from_shared_value(base,key,value),Item::Built(_)=>unreachable!("queued dictionaries are resolved by the invocation")});body.written=Some(slot);self.phase=61;}
    else if let Some(dictionary)=invocation.next_trash(){body.displaced=displace(EvalDisplaced::Dictionary(dictionary));}
    else if let Some(channels)=invocation.take_child(){let rounds=invocation.rounds();let instance=invocation.instance();if body.observed_depth(tree,self.node).is_some_and(|depth|body.recorder.as_ref().is_some_and(|recorder|recorder.wants(depth,instance,rounds))){body.observed=Some(channels);self.phase=80;}else{body.displaced=displace(EvalDisplaced::Channels(channels));}}
    else{match invocation.advance(){Next::Continue=>{},Next::Run=>self.phase=65,Next::Done=>{let total=invocation.instance()+1;let result=invocation.take_result();if body.observed_depth(tree,self.node).is_some(){let frames=&body.frames;if let Some(recorder)=body.recorder.as_mut(){recorder.finish(|path|level_is(path,frames,Some(&tree.neurons[self.node].id)),total);}}body.staged_dictionary=Some(result);body.displaced=displace(EvalDisplaced::Invocation(body.invocation.take().unwrap()));self.phase=18;},Next::Parked=>{body.displaced=displace(EvalDisplaced::Invocation(body.invocation.take().unwrap()));self.phase=66;}}}},
   80=>{let id=&tree.neurons[self.node].id;let length=level_bytes(&body.frames,id);if body.buffer.capacity()<length{body.buffer.try_reserve_exact(length).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original level path reservation refused"))?;self.progress.retained_capacity_bytes=body.buffer.capacity();}else{for frame in &body.frames{body.buffer.extend_from_slice(frame.topology.tree().neurons[frame.node].id.as_bytes());body.buffer.push(b'/');}body.buffer.extend_from_slice(id.as_bytes());body.staged_key=Some(unsafe{String::from_utf8_unchecked(std::mem::take(&mut body.buffer))});self.progress.copied_bytes=length;self.phase=81;}},
   81=>{let admitted=SharedOwner::<EvalChannels>::admit_from(&mut body.observed,&mut body.observed_shared,effect);match admitted.result{Ok(step)=>{self.progress=step.progress();if body.observed_shared.is_some(){self.phase=82}},Err(error)=>{self.progress=error.retained_progress();return Err(error.into())}}},
   82=>{let depth=body.frames.len();let invocation=body.invocation.as_ref().ok_or_else(||ValueError::invariant("original invocation absent"))?;let(rounds,instance)=(invocation.rounds(),invocation.instance());let recorder=body.recorder.as_mut().ok_or_else(||ValueError::invariant("original level recorder absent"))?;if let Some(at)=recorder.replaced(body.staged_key.as_ref().unwrap(),depth,instance,rounds){body.displaced=displace(EvalDisplaced::Record(recorder.records.swap_remove(at)));}else{let room=Self::record_room(&recorder.records);if room!=0{let before=recorder.records.capacity();recorder.records.try_reserve_exact(room-recorder.records.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original level record reservation refused"))?;self.progress.retained_capacity_bytes=recorder.records.capacity()*size_of::<LevelRecord>();self.progress.released_bytes=before*size_of::<LevelRecord>();}else{recorder.records.push(LevelRecord{path:body.staged_key.take().unwrap(),instance,total:instance+1,rounds,stale:false,channels:body.observed_shared.take().unwrap()});self.progress.copied_bytes=size_of::<LevelRecord>();self.phase=60;}}},
   83=>{let recorder=body.recorder.as_mut().ok_or_else(||ValueError::invariant("original level recorder absent"))?;let room=Self::record_room(&recorder.records);if recorder.former.is_empty(){self.phase=1;}else if room!=0{let before=recorder.records.capacity();recorder.records.try_reserve_exact(room-recorder.records.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original level record reservation refused"))?;self.progress.retained_capacity_bytes=recorder.records.capacity()*size_of::<LevelRecord>();self.progress.released_bytes=before*size_of::<LevelRecord>();}else{let record=recorder.former.pop().unwrap();if !record.stale&&recorder.open(&record.path)&&!recorder.records.iter().any(|kept|kept.path==record.path&&kept.instance==record.instance){recorder.records.push(record);}else{body.displaced=displace(EvalDisplaced::Record(record));}self.progress.copied_bytes=size_of::<LevelRecord>();}},
   61=>{let owner=body.entry.as_mut().unwrap();let poll=owner.step(grant.maximum_copy_bytes,effect);self.progress=owner.step_progress();if let Some(dictionary)=settle!(poll){body.invocation.as_mut().unwrap().written(body.written.take().unwrap(),dictionary);self.phase=62;}},
   62=>{let owner=body.entry.as_mut().unwrap();let poll=owner.close_step(grant.maximum_copy_bytes,effect);self.progress=owner.step_progress();settle!(poll);if owner.terminal_is_empty(){body.entry=None;self.phase=60;}},
   65=>{let room=Self::frame_room(&body.frames);if room!=0{let before=body.frames.capacity();body.frames.try_reserve_exact(room-body.frames.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original invocation stack reservation refused"))?;self.progress.retained_capacity_bytes=body.frames.capacity()*size_of::<CallerFrame>();self.progress.released_bytes=before*size_of::<CallerFrame>();}else{let invocation=body.invocation.take().unwrap();let source=body.topology.as_ref().unwrap().source().unwrap().clone();let child=BudgetedEvalTopology::nested(source,invocation.tree());body.frames.push(CallerFrame{topology:body.topology.replace(child).unwrap(),channels:body.channels.replace(EvalChannels::default()).unwrap(),invocation,remaining:std::mem::take(&mut body.remaining),rank:self.rank,node:self.node});self.rank=0;self.phase=0;}},
   66=>{self.phase=49;self.column=2;},
   70=>{let mut caller=body.frames.pop().unwrap();let parked=!body.remaining.is_empty();let channels=body.channels.replace(caller.channels).unwrap();caller.invocation.collect(channels,parked);body.invocation=Some(caller.invocation);let finished=std::mem::replace(&mut body.remaining,caller.remaining);let child=body.topology.replace(caller.topology).unwrap();body.displaced=displace(EvalDisplaced::Body(child,finished));self.rank=caller.rank;self.node=caller.node;self.phase=60;},
   18=>{self.column=1;self.return_phase=21;self.phase=8;},
   21=>{self.rank+=1;self.phase=1;},
   _=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original evaluation output was already handed off").into()),
  }
  Ok(BudgetedEvalStep::Working)
 }
 /// 🛑️ Signals the same original job and holds all accepted source owners for funded closure.
 pub fn begin_close(&mut self){self.closing=true;if let Some(job)=self.job.as_mut(){job.cancel()}}
 pub fn next_close_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{if let Some(job)=self.job.as_ref(){return if job.terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of_val(job.as_ref()),depth:1,..Default::default()})}else{Ok(RetirementDemand{copy_bytes:job.next_close_copy_byte_demand()?,capacity_bytes:job.next_close_capacity_byte_demand(copy)?,release_bytes:job.next_close_release_byte_demand()?,depth:job.next_close_depth_demand()?})}}if let Some(owner)=self.retirement.as_ref(){return Self::demands(owner,copy)}Ok(RetirementDemand{depth:usize::from(self.owners.is_some()),..Default::default()})}
 /// 🧹️ Closes the real job before transferring every original typed source field.
 /// ⛽️ Quotes the selected retirement child step, job close or one field handoff.
 pub fn next_close_work(&self,body:usize)->Result<u64,ValueError>{if let Some(job)=self.job.as_ref(){return Ok(if job.terminal_is_empty(){1}else{job.next_close_work_demand(body).unwrap_or(1)})}if let Some(owner)=self.retirement.as_ref(){return owner.next_computational_work(body)}Ok(u64::from(!self.terminal_is_empty()))}
 /// 🧹️ Closes the real job before transferring every original typed source field.
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  self.progress=Default::default();let grant=effect.grant();let empty=RetainedCloneProgress::default();
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original evaluation close was not requested").into())}if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(empty))}if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(empty))}
   if let Some(job)=self.job.as_mut(){if !job.terminal_is_empty(){let poll=job.close_step(effect);if let RetainedWorkPoll::Complete(turn)=&poll{self.progress=turn.result.as_ref().map_or_else(|failure|failure.retained_progress(),|step|step.progress())}return RetirementPollExit::resume(poll)}let demand=self.next_close_demands(grant.maximum_copy_bytes)?;if grant.maximum_depth<demand.depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original job shell requires admitted depth").into())}if grant.maximum_release_bytes<demand.release_bytes{return Ok(RetainedCloneStep::Progress(empty))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original job shell release exceeds its work ceiling").into())}drop(self.job.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..empty}))}
   if let Some(owner)=self.retirement.as_mut(){let result=RetirementPollExit::resume(owner.step(body,effect));self.progress=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retirement=None}return Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})}
   if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original evaluation field handoff requires admitted depth").into())}
   if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original evaluation field handoff exceeds its work ceiling").into())}
   let owners=self.owners.take().ok_or_else(||ValueError::invariant("original evaluation owners absent"))?;self.retirement=Some(ControlledRetirement::retain(owners));Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..empty}))
  })();
  crate::settle_close(effect,result,&mut self.progress)
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.owners.is_none()&&self.retirement.is_none()&&self.job.is_none()}
}
impl Drop for BudgetedEvalState{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"original evaluation state must reach physical terminal emptiness");unsafe{ManuallyDrop::drop(&mut self.owners)}}}
/// 🧹️ Owns a closing evaluation state as its retirement cursor.
pub struct EvalRetirement(BudgetedEvalState);
impl RetirementCursor for EvalRetirement{
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.0.next_close_demands(body) }
 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.0.next_close_work(body)}
 fn close_into<'reply>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:CloseReply<'reply>)->Result<CloseComplete<'reply>,ValueError>{close_reply(self.0.close_step(body,effect),effect,reply)}
 fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(self.0.next_close_demands(0)?.copy_bytes)}
 fn allows_admitted_narrow_work(&self)->bool{true}
    fn next_birth_bytes(&self,copy:usize)->Option<usize>{self.0.next_close_demands(copy).ok().map(|demand|demand.capacity_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{self.0.next_close_demands(0).ok().map(|demand|demand.release_bytes)}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.0.next_close_demands(0)?.depth)}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl RetireOwned for BudgetedEvalState{
 type RetirementCursor=EvalRetirement;
 fn retirement_seed(mut self)->EvalRetirement{self.begin_close();EvalRetirement(self)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<EvalRetirement>())}
 fn controlled_retirement_supported()->bool{true}
}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

// #region 🔖️Cache

/// 🧠️ Epoch-bounded in-process cache retaining actual original outputs and displaced roots.
pub struct NeuralCache {
    state:ManuallyDrop<semio_framework_value::retirement::controlled::RetainedOwnerGate<NeuralCacheState>>,
    epoch:AtomicU64,
}
/// 🧠️ Holds the cache entries and displaced roots that the cache retires as one source.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct NeuralCacheState {entries:HistoryFoldIndex<u64,(u64,Dictionary)>,displaced:Vec<Dictionary>}
impl NeuralCacheState {fn terminal_is_empty(&self)->bool {self.entries.terminal_is_empty()&&self.displaced.capacity()==0}}
impl Default for NeuralCache {
    fn default()->Self {Self {state:ManuallyDrop::new(semio_framework_value::retirement::controlled::RetainedOwnerGate::new(NeuralCacheState::default())),epoch:AtomicU64::new(0)}}
}
/// 🧹️ Keeps the original shared alias and every final cache allocation until admitted physical closure.
pub struct NeuralCacheRetirement {owner:ControlledRetirement<SharedOwner<NeuralCache>>}
impl NeuralCacheRetirement {
    pub fn new(cache:SharedOwner<NeuralCache>)->Self {Self {owner:ControlledRetirement::retain(cache)}}
    pub fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError> {self.owner.next_demand(body)}
    pub fn next_computational_work(&self,body:usize)->Result<u64,ValueError> {self.owner.next_computational_work(body)}
    pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
        let grant=effect.grant();
        let result:Result<RetainedCloneStep,RetirementPollExit>=(||{let step=RetirementPollExit::resume(self.owner.step(body,effect))?;Ok(semio_framework_value::retained_clone::admit_retained_clone_close(grant,step,self.owner.terminal_is_empty(),"Neural original cache root")?)})();
        RetirementPollExit::settle(effect,result)
    }
    pub fn terminal_is_empty(&self)->bool {self.owner.terminal_is_empty()}
}
impl semio_framework_value::retirement::RetireOwned for NeuralCache {
    type RetirementCursor=<NeuralCacheState as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(mut self)->Self::RetirementCursor {
        let state=std::mem::replace(&mut *self.state,semio_framework_value::retirement::controlled::RetainedOwnerGate::new(NeuralCacheState::default())).into_inner();
        state.retirement_seed()
    }
    fn retirement_birth_bytes(&self)->Option<usize> {let state=self.state.try_lock().ok()?;state.retirement_birth_bytes()}
    fn controlled_retirement_supported()->bool {true}
}
impl Drop for NeuralCache {
    fn drop(&mut self) {
        let empty=self.state.get_mut().terminal_is_empty();
        assert!(std::thread::panicking()||empty,"final NeuralCache must be explicitly retired");
        if empty {unsafe {ManuallyDrop::drop(&mut self.state);}}
    }
}
impl NeuralCache {
    pub fn new()->Self {Self::default()}
    pub fn begin_epoch(&self) {self.epoch.fetch_add(1,Ordering::Relaxed);}
    pub fn current_epoch(&self)->u64 {self.epoch.load(Ordering::Relaxed)}
    pub fn len(&self)->usize {self.state.try_lock().map_or(0,|state|state.entries.len())}
    pub fn is_empty(&self)->bool {self.state.try_lock().is_ok_and(|state|state.entries.is_empty())}
    pub fn contains(&self,key:u64)->bool {
        let epoch=self.epoch.load(Ordering::Relaxed);
        let Ok(mut state)=self.state.try_lock() else {return false;};
        let Some(entry)=state.entries.get_mut(&key) else {return false;};
        entry.0=epoch;
        true
    }
    /// 🌱️ Cold cache construction retains displaced original outputs; contention returns the exact input.
    pub fn seed(&self,key:u64,value:Dictionary)->Result<(),Dictionary> {
        let Ok(mut state)=self.state.try_lock() else {return Err(value);};
        let epoch=self.epoch.load(Ordering::Relaxed);
        if let Some((_,value))=state.entries.insert(key,(epoch,value)) {state.displaced.push(value);}
        Ok(())
    }
    /// 🔎️ Reads the original cached Dictionary without manufacturing an alias or payload copy.
    pub fn inspect_original<R>(&self,key:u64,read:impl FnOnce(&Dictionary)->R)->Option<R>{let state=self.state.try_lock().ok()?;state.entries.get(&key).map(|(_,value)|read(value))}
    pub fn get(&self,key:u64)->Option<Dictionary> {
        let epoch=self.epoch.load(Ordering::Relaxed);
        let Ok(mut state)=self.state.try_lock() else {return None;};
        let entry=state.entries.get_mut(&key)?;
        entry.0=epoch;
        Some(entry.1.clone())
    }
    pub fn get_or_insert_with<F>(&self,key:u64,compute:F)->Result<Dictionary,EvalError> where F:FnOnce()->Result<Dictionary,EvalError> {
        let epoch=self.epoch.load(Ordering::Relaxed);
        if let Ok(mut state)=self.state.try_lock() {if let Some(entry)=state.entries.get_mut(&key) {entry.0=epoch;return Ok(entry.1.clone());}}
        let value=compute()?;
        if let Err(original)=self.seed(key,value.clone()) {original.retire_cold();}
        Ok(value)
    }
    /// 🧊️ Epoch sweep is a cold source mutation and retains every removed original until retirement.
    pub fn sweep(&self) {
        let epoch=self.epoch.load(Ordering::Relaxed);
        let Ok(mut state)=self.state.try_lock() else {return;};
        let expired:Vec<_>=state.entries.iter().filter(|(_,entry)|entry.0!=epoch).map(|(key,_)|*key).collect();
        for key in expired {if let Some((_,value))=state.entries.remove(&key) {state.displaced.push(value);}}
    }
    /// 👀️ Visits every cached output; `false` when the cache is busy and nothing was visited.
    pub fn for_each_output(&self,visit:&mut dyn FnMut(&Dictionary))->bool {
        let Ok(state)=self.state.try_lock() else {return false;};
        for (_,(_,value)) in state.entries.iter() {visit(value);}
        true
    }
    /// 🧽️ Keeps only the named entries and retains every removed original until retirement.
    pub fn retain_keys(&self,keep:&std::collections::BTreeSet<u64>) {
        let Ok(mut state)=self.state.try_lock() else {return;};
        let dropped:Vec<_>=state.entries.iter().map(|(key,_)|*key).filter(|key|!keep.contains(key)).collect();
        for key in dropped {if let Some((_,value))=state.entries.remove(&key) {state.displaced.push(value);}}
    }
}

pub fn eval_error_dictionary(err: &EvalError) -> Dictionary {
    let failed = Dictionary::new().insert("error", Value::Atom(Atom::String(err.to_string())));
    match error_fault(err) {
        Some(fault) => failed.insert(FAULT_KEY, Value::Dictionary(fault)),
        None => failed,
    }
}

pub fn evaluate_cached_output<F>(cache: &NeuralCache, kind: &str, merged: &Dictionary, dispatch: F) -> Dictionary
where
    F: FnOnce() -> Result<Dictionary, EvalError>,
{
    let key = node_hash(kind, merged);
    match cache.get_or_insert_with(key, dispatch) {
        Ok(dict) => dict,
        Err(err) => eval_error_dictionary(&err),
    }
}
// #endregion 🔖️Cache
// #region 🔖️Evaluator
/// ⏳️ Topo-ordered neuron ids still needing work when a budgeted walk stops at `from_index` having
/// `parked` the extension requests of one wave.
///
/// ⛓️ A parked neuron sits BEFORE `from_index` — the walk went past it to gather the rest of its
/// wave — so it is named explicitly and unconditionally: a neuron whose answer has not landed is
/// still owed whatever the dirty set says about it, and dropping it here would make the chain call
/// itself converged while an answer is still crossing.
pub fn budgeted_remaining(order: &[String], from_index: usize, parked: &HashSet<String>, dirty: &HashSet<String>) -> Vec<String> {
    order
        .iter()
        .enumerate()
        .filter(|(index, id)| parked.contains(id.as_str()) || (*index >= from_index && (dirty.is_empty() || dirty.contains(id.as_str()))))
        .map(|(_, id)| id.clone())
        .collect()
}

/// ⛓️ Whether `neuron_id` draws an input from a neuron THIS walk could not produce — one whose
/// extension request is parked, or one already blocked behind such a request.
///
/// 🚨️ [`collect_neuron_input`] SILENTLY SKIPS a source with no output (`else { continue }`), so a
/// neuron downstream of a parked request would otherwise be dispatched against a half-built input
/// and cache a wrong answer under a hash that claims to describe the real one. Waiting is not an
/// optimisation here; it is the only correct answer.
pub fn waits_on_parked(tree: &Tree, parked: &HashSet<String>, neuron_id: &str) -> bool {
    !parked.is_empty() && tree.synapses.iter().any(|synapse| synapse.to == neuron_id && parked.contains(&synapse.from))
}

/// ⏳️ Result of a budget-limited evaluation pass — `remaining` (in topo order) is empty once the
/// whole dirty set has been walked; a non-empty `remaining` means resume with another budgeted call.
///
/// 🌊️ `pending_extensions` is ONE TOPOLOGICAL WAVE: every neuron whose inputs were ready in this
/// walk and whose operator lives in a plugin, not in this process. They are gathered together
/// because they are independent by construction — no member of a wave consumes another member's
/// output — so they can all be in flight at once and the chain costs ONE round trip per
/// dependency LEVEL instead of one per node (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BudgetedEval {
    pub channels: EvalChannels,
    pub remaining: Vec<String>,
    pub pending_extensions: Vec<PendingExtensionEval>,
}

/// ⏱️ A wall-clock guard a budgeted walk consults BETWEEN neurons. Carried as a plain `fn` pointer
/// rather than a clock trait or an `Instant`: this crate is a leaf evaluator with no dependency on
/// the tracing module that owns the process clock, and `std::time::Instant` is not usable on every
/// wasm target the guest builds for.
#[derive(Clone, Copy, Debug)]
pub struct EvalStepDeadline {
    pub now_us: fn() -> Option<u64>,
    pub deadline_us: u64,
}

impl PartialEq for EvalStepDeadline {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.now_us, other.now_us) && self.deadline_us == other.deadline_us
    }
}

impl EvalStepDeadline {
    /// ⌛️ Whether the walk has run past its wall-clock allowance. A clock that answers nothing (bare
    /// wasm with no host clock installed) never expires the walk — the node count stays the only cap.
    fn expired(&self) -> bool {
        (self.now_us)().is_some_and(|now_us| now_us >= self.deadline_us)
    }
}

/// ⏳️ What ONE budgeted walk may spend. `dispatches` is the historical cache-missed-neuron count;
/// `deadline` is the preemption point a NODE count alone cannot provide — one expensive operator
/// (a `brep.bool.fuse` on a complex solid) runs to completion inside a single non-preemptible
/// reactor step regardless of how few nodes it is, which is what parked the browser's main thread
/// for 3.5-18.4 s per hop (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️audit-guest-tick-cost-2026-09-12.md` §1.3). The deadline is consulted only AFTER at least one
/// dispatch, so a walk that starts already over budget still makes progress instead of re-arming
/// forever.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvalStepBudget {
    pub dispatches: usize,
    pub deadline: Option<EvalStepDeadline>,
}

impl EvalStepBudget {
    /// 🔍️ A pure probe: dispatches nothing, reports every neuron that would still need work.
    pub const PROBE: EvalStepBudget = EvalStepBudget { dispatches: 0, deadline: None };
    /// ♾️ Walks the whole dirty set in one call, however long it takes.
    pub const UNBOUNDED: EvalStepBudget = EvalStepBudget { dispatches: usize::MAX, deadline: None };

    /// 🔢️ A node-count-only budget — no wall-clock preemption.
    pub const fn dispatches(dispatches: usize) -> EvalStepBudget {
        EvalStepBudget { dispatches, deadline: None }
    }

    /// ⏱️ The same node count, preempted at `deadline_us` on `now_us`'s clock.
    pub const fn until(dispatches: usize, now_us: fn() -> Option<u64>, deadline_us: u64) -> EvalStepBudget {
        EvalStepBudget { dispatches, deadline: Some(EvalStepDeadline { now_us, deadline_us }) }
    }

    /// ⏱️ The wall instant this budget preempts at, if any.
    ///
    /// 🔁️ Readable because a guest TURN may now run more than one dag walk — a fold that continues
    /// its chain inline runs the next wave inside the answer's own turn — and the rule that keeps
    /// the 8 ms interactive hold is that every walk of one turn shares ONE deadline instead of
    /// opening a fresh allowance apiece. A law can only state that if the deadline is observable
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub const fn deadline_us(&self) -> Option<u64> {
        match self.deadline {
            Some(deadline) => Some(deadline.deadline_us),
            None => None,
        }
    }

    /// 🛑️ Whether the walk must yield before dispatching another cache-missed neuron.
    pub fn exhausted(&self, spent: usize) -> bool {
        spent >= self.dispatches || (spent != 0 && self.deadline.is_some_and(|deadline| deadline.expired()))
    }
}

/// ⏳️ One contributed operator that must be evaluated in its owning plugin before the graph can resume.
///
/// 🪪️ `neuron_id` names the node the request BELONGS to, so a census can say which nodes of a wave
/// are actually outstanding at their plugin instead of guessing from the head of a remaining list.
#[derive(Clone, Debug, PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct PendingExtensionEval {
    pub neuron_id: String,
    pub extension_id: String,
    pub operator_id: String,
    pub node_hash: u64,
    pub input_json: String,
}
// #endregion 🔖️Evaluator

//#region 🧬️DomainOwners
impl ColdRetire for BudgetedEval { fn retire_cold(self) { self.channels.retire_cold(); } }
/// 🧊️ Names the bounded work one synchronous cold cache step may spend.
const COLD_CACHE_STEP_WORK:u64=1<<10;
fn cold_cache_step(retirement:&mut NeuralCacheRetirement)->Result<(),ValueError> {
    let mut copy=4096;let mut demand=retirement.next_demand(copy)?;if demand.copy_bytes>copy{copy=demand.copy_bytes;demand=retirement.next_demand(copy)?;}
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    match cold_effect(grant,|effect|retirement.close_step(copy,effect))? {
        RetainedWorkPoll::Pending{..}=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"synchronous Neural cache retirement cannot suspend")),
        RetainedWorkPoll::Complete(turn)=>{let step=turn.result.map_err(|failure|failure.into_value_error())?;if step.progress()==RetainedCloneProgress::default()&&turn.work==0&&!matches!(step,RetainedCloneStep::Complete(_)) {return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"cold Neural cache retirement step made no progress"))}Ok(())},
    }
}
impl ColdRetire for NeuralCache {
    fn retire_cold(self) {
        let mut retirement = NeuralCacheRetirement::new(SharedOwner::from_cold(self));
        while !retirement.terminal_is_empty() {
            if let Err(error)=cold_cache_step(&mut retirement) {panic!("cold Neural cache retirement refused: {error}");}
        }
    }
}
//#endregion 🧬️DomainOwners
