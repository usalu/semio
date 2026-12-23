//! 🧭️ Funded execution projection from the original Flow document source.
use neural_engine as neural;
use neural::{Atom, BudgetedOwnedEntry, BudgetedTreeCopy, Dictionary, EvalChannels, EvalStepBudget, Neuron, OperatorInfo, Synapse, Tree, TreeSnapshot, Value as NeuralValue, CLUSTER_KIND};
use protocol::causal::transition::HistoryFoldIndex;
use semio_framework_artifact_flow_flow::artifact::*;
use semio_framework_artifact_flow_flow::widget_id_for;
use semio_framework_value::retirement::{RetireOwned, RetirementCursor};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkPoll,RetirementPollExit};
use neural::retirement::{close_reply,CloseReply,CloseComplete};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use std::mem::{size_of, ManuallyDrop};
#[path="🌱️seeds/🦀️.rs"]
pub mod seeds;
#[path="🧵️work/🦀️.rs"]
pub mod work;
#[path="../📤️publication/🖼️display/🦀️.rs"]
pub mod display;
#[path="../📤️publication/🎨️paint/🦀️.rs"]
pub mod paint;
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct SourceOwners{tree:Option<Tree>,neuron:Option<Neuron>,synapse:Option<Synapse>,buffer:Vec<u8>,key:Option<String>,value:Option<NeuralValue>,entry:Option<BudgetedOwnedEntry>,nested:Option<BudgetedTreeCopy>,nested_result:Option<Tree>,visited:Vec<u8>}
/// 🧭️ Keeps the original document borrowed while advancing its exact execution projection.
pub struct FlowEvaluationSource{owners:ManuallyDrop<Option<SourceOwners>>,retirement:Option<ControlledRetirement<SourceOwners>>,binding:Option<FlowSourceIdentity>,infos:usize,pub(crate) phase:u8,widget:usize,prefix:usize,offset:usize,info_scan:usize,info:Option<usize>,param:usize,edge:usize,scan:usize,visit:usize,clear:usize,from:usize,to:usize,side:bool,port_rank:usize,port_choice:Option<usize>,from_choice:Option<usize>,to_choice:Option<usize>,field:u8,number:[u8;32],number_len:usize,closing:bool,progress:RetainedCloneProgress}
impl FlowEvaluationSource{
 /// 🌱️ Creates an inline empty source frontier without allocating or dropping source fields.
 pub fn new()->Self{Self{owners:ManuallyDrop::new(Some(SourceOwners{tree:Some(Tree::default()),neuron:None,synapse:None,buffer:Vec::new(),key:None,value:None,entry:None,nested:None,nested_result:None,visited:Vec::new()})),retirement:None,binding:None,infos:0,phase:0,widget:0,prefix:0,offset:0,info_scan:0,info:None,param:0,edge:0,scan:0,visit:0,clear:0,from:0,to:0,side:false,port_rank:0,port_choice:None,from_choice:None,to_choice:None,field:0,number:[0;32],number_len:0,closing:false,progress:Default::default()}}
 pub fn step_progress(&self)->RetainedCloneProgress{self.progress}
 fn check(&self,source:&dyn FlowSnapshotSource,infos:&HistoryFoldIndex<String,OperatorInfo>)->Result<(),ValueError>{if self.closing{return Err(ValueError::literal(ValueRefusalKind::Canceled,"original Flow source projection is closing"))}if self.binding.is_some_and(|binding|binding!=source.source_identity())||(self.infos!=0&&self.infos!=infos as *const _ as usize){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow source owner changed"))}Ok(())}
 fn kind(widget:&Widget)->Option<&str>{match widget{Widget::Neuron{neuron_kind,..}=>Some(neuron_kind),Widget::InputSlider{..}=>Some("primitive.number"),Widget::InputNote{..}=>Some("primitive.text"),Widget::InputImage{..}=>Some("primitive.image"),Widget::Variable{..}=>Some("primitive.variable"),Widget::Cluster{..}=>Some(CLUSTER_KIND),_=>None}}
 fn info<'a>(&self,infos:&'a HistoryFoldIndex<String,OperatorInfo>)->Option<&'a OperatorInfo>{self.info.and_then(|slot|infos.slot_entry(slot).map(|(_,value)|value))}
 fn param<'a>(&self,source:&'a dyn FlowSnapshotSource,infos:&HistoryFoldIndex<String,OperatorInfo>)->Option<(&'static str,Option<&'a str>,Option<f64>)>{match &source.widgets()[self.widget]{Widget::Neuron{output_ports,..} if self.param==0=>{let count=if !output_ports.is_empty(){Some(output_ports.len())}else{self.info(infos).and_then(|info|info.variadic_output.as_ref().map(|spec|spec.min))};count.map(|count|("count",None,Some(count as f64)))},Widget::InputSlider{label,value,..}=>match self.param{0=>Some(("label",Some(label),None)),1=>Some(("value",None,Some(*value))),_=>None},Widget::InputNote{text,..} if self.param==0=>Some(("value",Some(text),None)),Widget::InputImage{src,..} if self.param==0=>Some(("dataUrl",Some(src),None)),Widget::Variable{name,schema,..}=>match self.param{0=>Some(("name",Some(name),None)),1=>Some(("schema",Some(schema),None)),_=>None},Widget::Cluster{name,..} if self.param==0=>Some(("name",Some(name),None)),_=>None}}
 fn endpoint(source:&dyn FlowSnapshotSource,index:usize)->&str{let edge=&source.synapses()[index/2];if index%2==0{&edge.from}else{&edge.to}}
 fn number(&mut self,prefix:&[u8],mut value:usize){let mut digits=[0u8;20];let mut len=0;loop{digits[len]=b'0'+(value%10)as u8;len+=1;value/=10;if value==0{break}}self.number[..prefix.len()].copy_from_slice(prefix);for index in 0..len{self.number[prefix.len()+index]=digits[len-index-1]}self.number_len=prefix.len()+len;}
 fn numeric_port(&self,source:&dyn FlowSnapshotSource,infos:&HistoryFoldIndex<String,OperatorInfo>)->bool{let widget=&source.widgets()[if self.side{self.to}else{self.from}];if let Widget::Neuron{input_ports,output_ports,..}=widget{let explicit=if self.side{input_ports}else{output_ports};let spec=self.info(infos).and_then(|info|if self.side{info.variadic_input.as_ref()}else{info.variadic_output.as_ref()});return spec.is_some()&&explicit.is_empty()}false}
 pub fn port<'a>(&'a self,source:&'a dyn FlowSnapshotSource,infos:&'a HistoryFoldIndex<String,OperatorInfo>,rank:usize)->Option<&'a str>{let widget=&source.widgets()[if self.side{self.to}else{self.from}];match widget{Widget::Neuron{input_ports,output_ports,..}=>{let explicit=if self.side{input_ports}else{output_ports};if let Some(info)=self.info(infos){let spec=if self.side{info.variadic_input.as_ref()}else{info.variadic_output.as_ref()};if let Some(spec)=spec{return if explicit.is_empty(){(rank<spec.min).then(||unsafe{std::str::from_utf8_unchecked(&self.number[..self.number_len])})}else{explicit.get(rank).map(String::as_str)}}let ports=if self.side{&info.inputs}else{&info.outputs};if !self.side||ports.first().is_some_and(|port|port.name!="*"){return ports.get(rank).map(|port|port.name.as_str())}}if self.side{explicit.get(rank).map(String::as_str)}else{None}},Widget::InputSlider{..} if !self.side&&rank==0=>Some("number"),Widget::InputNote{..} if !self.side&&rank==0=>Some("text"),Widget::InputImage{..} if !self.side&&rank==0=>Some("image"),Widget::Variable{name,..} if rank==0=>Some(name),_=>None}}
 fn text<'a>(&'a self,source:&'a dyn FlowSnapshotSource,infos:&'a HistoryFoldIndex<String,OperatorInfo>)->Option<&'a str>{match self.phase{5=>Some(widget_id_for(&source.widgets()[self.widget])),6=>Self::kind(&source.widgets()[self.widget]),8=>self.param(source,infos).map(|row|row.0),9=>self.param(source,infos).and_then(|row|row.1),37=>{let edge=&source.synapses()[self.edge];Some(match self.field{0=>unsafe{std::str::from_utf8_unchecked(&self.number[..self.number_len])},1=>&edge.from,2=>&edge.to,3=>self.from_choice.and_then(|rank|self.port(source,infos,rank)).unwrap_or(&edge.from_port),4=>self.to_choice.and_then(|rank|self.port(source,infos,rank)).unwrap_or(&edge.to_port),_=>unreachable!()})},_=>None}}
 pub fn demand<T:RetireOwned>(owner:&ControlledRetirement<T>,copy:usize)->Result<RetirementDemand,ValueError>{owner.selected_demand(copy)}
 /// 🪙️ Quotes only the next original source comparison, destination birth, or retained child event.
 pub fn next_demands(&self,source:&dyn FlowSnapshotSource,infos:&HistoryFoldIndex<String,OperatorInfo>,copy:usize)->Result<RetirementDemand,ValueError>{self.check(source,infos)?;let owners=self.owners.as_ref().unwrap();let mut demand=RetirementDemand{depth:1,..Default::default()};if let Some(text)=self.text(source,infos){demand.capacity_bytes=if owners.buffer.capacity()<text.len(){text.len()}else{0};demand.copy_bytes=if owners.buffer.capacity()>=text.len(){text.len().saturating_sub(owners.buffer.len()).min(copy)}else{0};}match self.phase{0=>demand.capacity_bytes=source.widgets().len().checked_mul(size_of::<Neuron>()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow neuron extent overflows"))?,3|35=>{if self.info_scan<infos.slot_count(){demand.depth=infos.next_slot_depth_demand(self.info_scan)?.saturating_add(1)}demand.copy_bytes=1},2|26|27|28|29|32|33|36|41=>demand.copy_bytes=1,9 if self.param(source,infos).is_some_and(|row|row.2.is_some())=>demand.copy_bytes=size_of::<f64>(),11=>{let mut child=owners.entry.as_ref().unwrap().next_demands(copy)?;child.depth+=1;return Ok(child)},12=>{let mut child=owners.entry.as_ref().unwrap().next_close_demands(copy)?;child.depth+=1;return Ok(child)},14=>{let mut child=owners.nested.as_ref().unwrap().next_demands(match &source.widgets()[self.widget]{Widget::Cluster{tree,..}=>tree,_=>unreachable!()},copy)?;child.depth+=1;return Ok(child)},15=>demand.capacity_bytes=size_of::<Tree>(),16=>{let mut child=owners.nested.as_ref().unwrap().next_close_demands(copy)?;child.depth+=1;return Ok(child)},20=>demand.capacity_bytes=source.synapses().len().checked_mul(size_of::<Synapse>()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow synapse extent overflows"))?,21=>demand.capacity_bytes=source.synapses().len().checked_mul(2).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow reach frontier extent overflows"))?,22|23|24|30=>demand.copy_bytes=1,_=>{}}Ok(demand)}
 fn compare(&mut self,left:&str,right:&str,grant:RetainedCloneGrant)->Option<bool>{self.progress.copied_items=1;if left.len()!=right.len(){self.offset=0;return Some(false)}let count=(left.len()-self.offset).min(grant.maximum_copy_bytes);if count==0&&self.offset<left.len(){self.progress=Default::default();return None}let equal=left.as_bytes()[self.offset..self.offset+count]==right.as_bytes()[self.offset..self.offset+count];self.progress.copied_bytes=count;self.offset+=count;if !equal||self.offset==left.len(){self.offset=0;Some(equal)}else{None}}
 /// ⏱️ Advances the same document projection without rebuilding a cold DAG or copying source tables.
 pub fn step(&mut self,source:&dyn FlowSnapshotSource,infos:&HistoryFoldIndex<String,OperatorInfo>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Tree>,ValueError>{self.progress=Default::default();let result=self.advance(source,infos,effect);result.map_err(|error|error.with_retained_progress(self.progress))}
 fn advance(&mut self,source:&dyn FlowSnapshotSource,infos:&HistoryFoldIndex<String,OperatorInfo>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Tree>,ValueError>{let grant=effect.grant();self.check(source,infos)?;if grant.maximum_items==0{return Ok(None)}let demand=self.next_demands(source,infos,grant.maximum_copy_bytes)?;if grant.maximum_depth<demand.depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original Flow source step exceeds admitted depth"))}if !matches!(self.phase,11|12|14|16)&&(grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes){return Ok(None)}if !matches!(self.phase,11|12|14|16)&&!effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Flow source event exceeds its work ceiling"))}self.binding=Some(source.source_identity());self.infos=infos as *const _ as usize;
  if matches!(self.phase,5|6|8|37)||(self.phase==9&&self.param(source,infos).is_some_and(|row|row.1.is_some())){let text=self.text(source,infos).unwrap();let len=text.len();let offset=self.owners.as_ref().unwrap().buffer.len();let capacity=self.owners.as_ref().unwrap().buffer.capacity();if capacity<len{self.owners.as_mut().unwrap().buffer.try_reserve_exact(len).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow string reservation refused"))?;self.progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:self.owners.as_ref().unwrap().buffer.capacity(),..Default::default()};}else if offset<len{let count=(len-offset).min(grant.maximum_copy_bytes);let bytes=&text.as_bytes()[offset..offset+count];let raw=bytes.as_ptr();unsafe{self.owners.as_mut().unwrap().buffer.extend_from_slice(std::slice::from_raw_parts(raw,count))}self.progress=RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()};}else{let text=unsafe{String::from_utf8_unchecked(std::mem::take(&mut self.owners.as_mut().unwrap().buffer))};let owners=self.owners.as_mut().unwrap();self.progress.copied_items=1;match self.phase{5=>{owners.neuron.as_mut().unwrap().id=text;self.phase=6},6=>{owners.neuron.as_mut().unwrap().kind=text;self.phase=7},8=>{owners.key=Some(text);self.phase=9},9=>{owners.value=Some(NeuralValue::Atom(Atom::String(text)));self.phase=10},37=>{let edge=owners.synapse.as_mut().unwrap();match self.field{0=>edge.id=text,1=>edge.from=text,2=>edge.to=text,3=>edge.from_port=text,4=>edge.to_port=text,_=>unreachable!()}self.field+=1;if self.field==3{self.side=false;self.info=None;self.info_scan=0;self.phase=35}else if self.field==4{self.side=true;self.info=None;self.info_scan=0;self.phase=35}else if self.field==5{self.phase=38}},_=>unreachable!()}}return Ok(None)}
  self.progress.copied_items=1;let original_phase=self.phase;match self.phase{
   0=>{let owners=self.owners.as_mut().unwrap();if !source.widgets().is_empty(){owners.tree.as_mut().unwrap().neurons.try_reserve_exact(source.widgets().len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow neuron reservation refused"))?;self.progress.retained_capacity_bytes=owners.tree.as_ref().unwrap().neurons.capacity()*size_of::<Neuron>();}self.phase=1},
   1=>{if self.widget==source.widgets().len(){self.phase=20}else{self.prefix=0;self.offset=0;self.phase=2}},
   2=>{if self.prefix==self.widget{if Self::kind(&source.widgets()[self.widget]).is_none(){self.widget+=1;self.phase=1}else{self.info=None;self.info_scan=0;self.phase=3}}else{match self.compare(widget_id_for(&source.widgets()[self.widget]),widget_id_for(&source.widgets()[self.prefix]),grant){Some(true)=>{self.widget+=1;self.phase=1},Some(false)=>self.prefix+=1,None=>{}}}},
   3|35=>{let index=if self.phase==3{self.widget}else if self.side{self.to}else{self.from};if let Widget::Neuron{neuron_kind,..}=&source.widgets()[index]{if self.info_scan<infos.slot_count(){if let Some((key,_))=infos.slot_entry(self.info_scan){match self.compare(neuron_kind,key,grant){Some(true)=>{self.info=Some(self.info_scan);self.phase=if self.phase==3{4}else if self.field>=3{37}else{36}},Some(false)=>self.info_scan+=1,None=>{}}}else{self.info_scan+=1}}else{self.phase=if self.phase==3{4}else if self.field>=3{37}else{36}}}else{self.phase=if self.phase==3{4}else if self.field>=3{37}else{36}}},
   4=>{let params=match &source.widgets()[self.widget]{Widget::Neuron{params,..}|Widget::Cluster{params,..}=>params.clone(),_=>Dictionary::new()};self.owners.as_mut().unwrap().neuron=Some(Neuron{id:String::new(),kind:String::new(),params,tree:None});self.param=0;self.phase=5},
   7=>{if self.param(source,infos).is_some(){self.phase=8}else{self.phase=13}},
   9=>{let value=self.param(source,infos).unwrap().2.unwrap();self.owners.as_mut().unwrap().value=Some(NeuralValue::Atom(Atom::Decimal(value)));self.progress.copied_bytes=size_of::<f64>();self.phase=10},
   10=>{let owners=self.owners.as_mut().unwrap();owners.entry=Some(BudgetedOwnedEntry::new(std::mem::take(&mut owners.neuron.as_mut().unwrap().params),owners.key.take().unwrap(),owners.value.take().unwrap()));self.phase=11},
   11=>{let owners=self.owners.as_mut().unwrap();let child=owners.entry.as_mut().unwrap();let poll=child.step(grant.maximum_copy_bytes,&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant}));self.progress=child.step_progress();let result=match poll{RetainedWorkPoll::Pending{..}=>return Ok(None),RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error())?};if let Some(params)=result{owners.neuron.as_mut().unwrap().params=params;self.phase=12}},
   12=>{let owners=self.owners.as_mut().unwrap();let child=owners.entry.as_mut().unwrap();let poll=child.close_step(grant.maximum_copy_bytes,&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant}));self.progress=child.step_progress();if let RetainedWorkPoll::Complete(turn)=poll{turn.result.map_err(|failure|failure.into_value_error())?;}else{return Ok(None)}if child.terminal_is_empty(){owners.entry=None;self.param+=1;self.phase=7}},
   13=>{if matches!(&source.widgets()[self.widget],Widget::Cluster{..}){self.owners.as_mut().unwrap().nested=Some(BudgetedTreeCopy::new());self.phase=14}else{self.phase=17}},
   14=>{let owners=self.owners.as_mut().unwrap();let child=owners.nested.as_mut().unwrap();let result=child.step(match &source.widgets()[self.widget]{Widget::Cluster{tree,..}=>tree,_=>unreachable!()},&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant}));self.progress=child.step_progress();if let Some(tree)=result?{owners.nested_result=Some(tree);self.phase=15}},
   15=>{let owners=self.owners.as_mut().unwrap();owners.neuron.as_mut().unwrap().tree=Some(Box::new(owners.nested_result.take().unwrap()));self.progress.retained_capacity_bytes=size_of::<Tree>();owners.nested.as_mut().unwrap().begin_close();self.phase=16},
   16=>{let owners=self.owners.as_mut().unwrap();let child=owners.nested.as_mut().unwrap();let poll=child.close_step(grant.maximum_copy_bytes,&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant}));self.progress=child.step_progress();if let RetainedWorkPoll::Complete(turn)=poll{turn.result.map_err(|failure|failure.into_value_error())?;}else{return Ok(None)}if child.terminal_is_empty(){owners.nested=None;self.phase=17}},
   17=>{let owners=self.owners.as_mut().unwrap();owners.tree.as_mut().unwrap().neurons.push(owners.neuron.take().unwrap());self.widget+=1;self.phase=1},
   20=>{let owners=self.owners.as_mut().unwrap();if !source.synapses().is_empty(){owners.tree.as_mut().unwrap().synapses.try_reserve_exact(source.synapses().len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow edge reservation refused"))?;self.progress.retained_capacity_bytes=owners.tree.as_ref().unwrap().synapses.capacity()*size_of::<Synapse>();}self.phase=21},
   21=>{let owners=self.owners.as_mut().unwrap();let len=source.synapses().len()*2;if len>0{owners.visited.try_reserve_exact(len).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"original Flow reach reservation refused"))?;self.progress.retained_capacity_bytes=owners.visited.capacity();}self.phase=22},
   22=>{let owners=self.owners.as_mut().unwrap();if owners.visited.len()<source.synapses().len()*2{owners.visited.push(0);self.progress.copied_bytes=1}else{self.clear=0;self.phase=23}},
   23=>{if self.edge==source.synapses().len(){self.phase=255}else if self.clear<self.owners.as_ref().unwrap().visited.len(){self.owners.as_mut().unwrap().visited[self.clear]=0;self.clear+=1;self.progress.copied_bytes=1}else{self.phase=24}},
   24=>{self.owners.as_mut().unwrap().visited[self.edge*2+1]=2;self.progress.copied_bytes=1;self.visit=0;self.phase=25},
   25=>{if self.visit==self.owners.as_ref().unwrap().visited.len(){self.from=0;self.offset=0;self.phase=32}else if self.owners.as_ref().unwrap().visited[self.visit]==2{self.offset=0;self.phase=26}else{self.visit+=1}},
   26=>{match self.compare(Self::endpoint(source,self.visit),&source.synapses()[self.edge].from,grant){Some(true)=>self.phase=39,Some(false)=>{self.scan=0;self.phase=27},None=>{}}},
   27=>{if self.scan==source.synapses().len(){self.owners.as_mut().unwrap().visited[self.visit]=1;self.visit=0;self.phase=25}else{match self.compare(&source.synapses()[self.scan].from,&source.synapses()[self.edge].from,grant){Some(true)=>self.phase=28,Some(false)=>self.phase=29,None=>{}}}},
   28=>{match self.compare(&source.synapses()[self.scan].to,&source.synapses()[self.edge].to,grant){Some(true)=>self.phase=31,Some(false)=>self.phase=29,None=>{}}},
   29=>{match self.compare(&source.synapses()[self.scan].from,Self::endpoint(source,self.visit),grant){Some(true)=>self.phase=30,Some(false)=>self.phase=31,None=>{}}},
   30=>{let index=self.scan*2+1;if self.owners.as_ref().unwrap().visited[index]==0{self.owners.as_mut().unwrap().visited[index]=2;}self.progress.copied_bytes=1;self.phase=31},
   31=>{self.scan+=1;self.phase=27},
   32=>{if self.from==source.widgets().len(){self.phase=39}else{match self.compare(widget_id_for(&source.widgets()[self.from]),&source.synapses()[self.edge].from,grant){Some(true)=>{if Self::kind(&source.widgets()[self.from]).is_none(){self.phase=39}else{self.to=0;self.phase=33}},Some(false)=>self.from+=1,None=>{}}}},
   33=>{if self.to==source.widgets().len(){self.phase=39}else{match self.compare(widget_id_for(&source.widgets()[self.to]),&source.synapses()[self.edge].to,grant){Some(true)=>{if Self::kind(&source.widgets()[self.to]).is_none(){self.phase=39}else{self.side=false;self.info=None;self.info_scan=0;self.port_rank=0;self.port_choice=None;self.field=0;self.phase=35}},Some(false)=>self.to+=1,None=>{}}}},
   36=>{if self.numeric_port(source,infos){self.number(b"",self.port_rank)}let requested=if self.side{&source.synapses()[self.edge].to_port}else{&source.synapses()[self.edge].from_port};if let Some(port)=self.port(source,infos,self.port_rank){let raw=port.as_ptr();let len=port.len();let result=unsafe{self.compare(std::str::from_utf8_unchecked(std::slice::from_raw_parts(raw,len)),requested,grant)};match result{Some(true)=>{self.port_choice=Some(self.port_rank);self.phase=40},Some(false)=>self.port_rank+=1,None=>{}}}else{self.port_rank=0;self.offset=0;self.phase=41}},
   40=>{if self.side{self.to_choice=self.port_choice;self.owners.as_mut().unwrap().synapse=Some(Synapse{id:String::new(),from:String::new(),to:String::new(),from_port:String::new(),to_port:String::new()});self.number(b"synapse-",self.owners.as_ref().unwrap().tree.as_ref().unwrap().synapses.len());self.field=0;self.phase=37}else{self.from_choice=self.port_choice;self.side=true;self.info=None;self.info_scan=0;self.port_rank=0;self.port_choice=None;self.phase=35}},
   41=>{let requested=if self.side{&source.synapses()[self.edge].to_port}else{&source.synapses()[self.edge].from_port};self.progress.copied_items=1;if semio_framework_artifact_flow_flow::selects_default_port(requested,self.side){if self.numeric_port(source,infos){self.number(b"",0)}self.port_choice=self.port(source,infos,0).map(|_|0)}self.phase=40},
   38=>{let owners=self.owners.as_mut().unwrap();owners.tree.as_mut().unwrap().synapses.push(owners.synapse.take().unwrap());self.phase=39},
   39=>{self.edge+=1;self.clear=0;self.offset=0;self.from_choice=None;self.to_choice=None;self.phase=23},
   255=>return Ok(self.owners.as_mut().unwrap().tree.take()),
   _=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow source phase is invalid")),
  }if original_phase==35&&self.phase==37&&self.numeric_port(source,infos){if let Some(rank)=if self.side{self.to_choice}else{self.from_choice}{self.number(b"",rank)}}Ok(None)
 }
 /// 🛑️ Signals closure while retaining every accepted projection and original child.
 pub fn begin_close(&mut self){self.closing=true}
 pub fn next_close_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{if let Some(owner)=self.retirement.as_ref(){return Self::demand(owner,copy)}Ok(RetirementDemand{depth:usize::from(self.owners.is_some()),..Default::default()})}
 /// ⛽️ Quotes the selected retirement child step or the one field handoff.
 pub fn next_close_work(&self,body:usize)->Result<u64,ValueError>{if let Some(owner)=self.retirement.as_ref(){return owner.next_computational_work(body)}Ok(u64::from(self.owners.is_some()))}
 /// 🧹️ Transfers the exact original projection fields into their declared controlled closure.
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  self.progress=Default::default();let grant=effect.grant();
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow source closure was not requested").into())}if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   if let Some(owner)=self.retirement.as_mut(){let result=RetirementPollExit::resume(owner.step(body,effect));self.progress=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retirement=None}return Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})}
   if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original Flow source handoff requires admitted depth").into())}
   if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Flow source handoff exceeds its work ceiling").into())}
   let owners=self.owners.take().ok_or_else(||ValueError::invariant("original Flow source owners absent"))?;self.retirement=Some(ControlledRetirement::retain(owners));Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))
  })();
  settle_close(effect,result,&mut self.progress)
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.owners.is_none()&&self.retirement.is_none()}
}
impl Default for FlowEvaluationSource{fn default()->Self{Self::new()}}
impl Drop for FlowEvaluationSource{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"original Flow source must complete explicit closure");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.owners)}}}}
/// 🧹️ Owns a closing source projection as its retirement cursor.
pub struct SourceRetirement(FlowEvaluationSource);
impl RetirementCursor for SourceRetirement{
 fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.0.next_close_demands(body)}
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
impl RetireOwned for FlowEvaluationSource{
 type RetirementCursor=SourceRetirement;
 fn retirement_seed(mut self)->SourceRetirement{self.begin_close();SourceRetirement(self)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<SourceRetirement>())}
 fn controlled_retirement_supported()->bool{true}
}
/// 🔁️ Reads a settled close poll as a grant-shaped outcome; a suspended effect keeps its state and retries next turn.
pub fn poll_outcome(poll:OriginalRetirementPoll)->semio_framework_value::RetainedWorkOutcome{
 match poll{
  RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},
  RetainedWorkPoll::Complete(turn)=>semio_framework_value::RetainedWorkOutcome{result:turn.result.map_err(|failure|failure.into_value_error()),work:turn.work},
 }
}
/// 🔂️ Settles a grant-shaped outcome as the complete poll of the effect that funded it.
pub fn outcome_poll(turn:semio_framework_value::RetainedWorkOutcome)->OriginalRetirementPoll{
 RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
}
/// 🧹️ Funds one owner-less close step of a grant-shaped ladder through the close turn's effect.
pub fn close_with_effect(cx:&mut semio_framework_job::StepContext<'_>,demand:RetirementDemand,close:impl FnOnce(RetainedCloneGrant,&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
 semio_framework_job::close_original_effect_step(cx,demand,|effect|{let grant=effect.grant();outcome_poll(close(grant,effect))})
}
/// 🧹️ Funds one owner-less close step of an effect-shaped ladder through the close turn's effect.
pub fn close_with_poll(cx:&mut semio_framework_job::StepContext<'_>,demand:RetirementDemand,close:impl FnOnce(usize,&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
 semio_framework_job::close_original_effect_step(cx,demand,|effect|{let body=effect.grant().maximum_copy_bytes;close(body,effect)})
}
/// 🪙️ Settles a grant-shaped close step as the one funded work of its effect.
pub fn close_by_grant(effect:&mut RetainedAllocationEffect<'_>,close:impl FnOnce(RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome)->OriginalRetirementPoll{
 let mut progress=RetainedCloneProgress::default();
 let result=(||{let turn=close(effect.grant());if turn.work!=0&&!effect.performed(turn.work as u64)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original grant-shaped close exceeds its work ceiling").into())}match turn.result{Ok(step)=>Ok(step),Err(error)=>{progress=error.retained_progress();Err(error.into())}}})();
 settle_close(effect,result,&mut progress)
}
/// 🧾️ Settles a close ladder and stamps the cursor's own physical receipt onto its poll.
pub fn settle_close(effect:&mut RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,RetirementPollExit>,progress:&mut RetainedCloneProgress)->OriginalRetirementPoll{
 match RetirementPollExit::settle(effect,result){
  RetainedWorkPoll::Complete(turn)=>{let result=match turn.result{Ok(step)=>{*progress=step.progress();Ok(step)},Err(failure)=>Err(failure.with_retained_progress(*progress))};semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result,work:turn.work})},
  pending=>pending,
 }
}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[path="../📤️publication/🧵️work/🦀️.rs"]
pub mod publication;

#[path="../📤️publication/📡️invocation/🌳️dependency-work/🦀️.rs"]
pub mod dependency_publication;

#[path="🔣️receive/🦀️.rs"]
pub mod receiving;

#[path="../📤️publication/📡️invocation/🪪️identity/🦀️.rs"]
pub mod invocation_identity;

#[path="../📤️publication/📡️invocation/🧾️request-work/🦀️.rs"]
pub mod invocation_request;

#[path="🔤️ordering/🦀️.rs"]
pub mod ordering;
pub use ordering::{OriginalTextOrdering,FlowTextOrderingWork};

#[path="🔑️window-key/🦀️.rs"]
pub mod window_key;
pub use window_key::{FlowEvalWindowKey,FlowEvalWindowKeyWork,FlowEvalWindowKeyAdvance};

#[path="🔒️window-latch/🦀️.rs"]
pub mod window_latch;

#[path="../📤️publication/📡️invocation/📨️dispatch-work/🦀️.rs"]
pub mod invocation_dispatch;

#[path="🧵️pipeline/🦀️.rs"]
pub mod pipeline;

#[path = "⏱️tick-budget/🦀️.rs"]
pub mod tick_budget;
