/// 🏘️ The nodes list delta applies its structure and scalar patches through the keyed list owner, then each modified node's nested handles delta runs as its own preflighted child, one node at a time.
pub struct Puzzle2dNodesApply{nodes:RetainedListDiffApply<Puzzle2dNode,List<Puzzle2dNode>,Puzzle2dNodesDelta>,handles:RetainedListDiffApply<Puzzle2dHandle,List<Puzzle2dHandle>,Puzzle2dHandlesDelta>,flight:Flight,stage:u8,cursor:usize,handles_refused:bool}
impl RetainedDiffFragment<List<Puzzle2dNode>> for Puzzle2dNodesDelta{type FragmentApply=Puzzle2dNodesApply;}
const NODES_PREFLIGHT:u8=0;const HANDLES_PREFLIGHT:u8=1;const HANDLES_CLOSE:u8=2;const NODES_COMMIT:u8=3;const HANDLES_STAGE:u8=4;const HANDLES_COMMIT:u8=5;const HANDLES_RETIRE:u8=6;const FINISHED:u8=7;const REFUSED:u8=8;
type NodesChild=RetainedListDiffApply<Puzzle2dNode,List<Puzzle2dNode>,Puzzle2dNodesDelta>;
type HandlesChild=RetainedListDiffApply<Puzzle2dHandle,List<Puzzle2dHandle>,Puzzle2dHandlesDelta>;
fn handled(delta:&Puzzle2dNodesDelta,from:usize)->Option<usize>{(from..delta.modified.len()).find(|&at|delta.modified[at].patch.handles.is_some())}
fn locate(list:&List<Puzzle2dNode>,key:&Text)->Result<usize,ValueError>{(0..list.len()).find(|&at|list.get(at).is_some_and(|node|node.id==*key)).ok_or_else(invalid)}
impl Puzzle2dNodesApply{
 fn child(g:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.saturating_sub(1),maximum_depth:g.maximum_depth.saturating_sub(1),..g}}
 fn nest(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(1).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
 fn next_stage(&mut self,delta:&Puzzle2dNodesDelta,from:usize,staged:u8,finished:u8)->bool{match handled(delta,from){Some(at)=>{self.cursor=at;self.stage=staged;false}None=>{self.stage=finished;true}}}
 fn retire(&mut self,delta:&Puzzle2dNodesDelta,retiring:u8,staged:u8,finished:u8)->bool{
  self.handles.begin_close();
  if !self.handles.terminal_is_empty(){self.stage=retiring;return false}
  self.handles=<HandlesChild as RetainedDiffApply<List<Puzzle2dHandle>,Puzzle2dHandlesDelta>>::new();let from=self.cursor+1;self.next_stage(delta,from,staged,finished)
 }
 fn base<'a>(&self,d:RetainedCloneRef<'a,Puzzle2dNodesDelta>,s:RetainedCloneRef<'a,List<Puzzle2dNode>>)->Result<(RetainedCloneRef<'a,Puzzle2dHandlesDelta>,RetainedCloneRef<'a,List<Puzzle2dHandle>>),ValueError>{
  let at=self.cursor;let index=locate(s.get(),&d.get().modified[at].id)?;
  Ok((d.project(at,move|delta|delta.modified[at].patch.handles.as_ref().expect("nested handles delta")),s.project(index,move|nodes|&nodes.get(index).expect("base node").handles)))
 }
 fn commit_run<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:&mut List<Puzzle2dNode>,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let controlled=self.commit_requires_original_control();
   let stage=self.stage;
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let quote=self.commit_demand(d,s,&*p,body)?;let units=self.commit_work_demand(d,s,&*p,body)?;
    if units==0||units>max||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(quote,g){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if controlled&&loan.is_none(){return Err(invalid().into())}
    match stage{NODES_COMMIT=>if controlled{2}else{1},HANDLES_STAGE=>3,HANDLES_COMMIT=>if controlled{5}else{4},_=>if controlled{7}else{6}}
   };
   let first=if matches!(route,2|5|7){loan.as_deref_mut()}else{None};let missing=||invalid();
   let step=match route{
    1|2=>retained_routed!(self.flight,effect,recover,route,body,max,first,work,|r| if route==2{self.nodes.commit_original_reply(d,s,p,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)}else{self.nodes.commit_reply(d,s,p,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)},if route==2{self.nodes.commit_original_reply(d,s,p,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)}else{self.nodes.commit_reply(d,s,p,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)})?,
    3=>{
     let(dh,sh)=self.base(d,s)?;let mut accept=|_:NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<28,&mut accept);
     let advance=retained_routed!(self.flight,effect,recover,3,body,max,None,work,|r| self.handles.preflight_reply(dh,sh,sh,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut receiving,r,false),self.handles.preflight_reply(dh,sh,sh,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut receiving,r,true))?;
     match advance{RetainedDiffPreflightAdvance::Ready(progress,true)=>{self.stage=HANDLES_COMMIT;RetainedCloneStep::Progress(progress)}RetainedDiffPreflightAdvance::Ready(_,false)=>return Err(invalid().into()),RetainedDiffPreflightAdvance::Progress(progress)=>RetainedCloneStep::Progress(progress)}
    }
    4|5=>{
     let(dh,sh)=self.base(d,s)?;let index=locate(&*p,&d.get().modified[self.cursor].id)?;let lookup=RetainedListStore::row_work_demand(&*p,index)?;let(row,spent)=RetainedListStore::row_mut_step(&mut *p,index,lookup)?;work+=spent;let row=row.ok_or_else(invalid)?;
     let step=retained_routed!(self.flight,effect,recover,route,body,max,first,work,|r| if route==5{self.handles.commit_original_reply(dh,sh,&mut row.handles,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)}else{self.handles.commit_reply(dh,sh,&mut row.handles,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)},if route==5{self.handles.commit_original_reply(dh,sh,&mut row.handles,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)}else{self.handles.commit_reply(dh,sh,&mut row.handles,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)})?;
     if matches!(step,RetainedCloneStep::Complete(_)){if self.retire(d.get(),HANDLES_RETIRE,HANDLES_STAGE,FINISHED){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())}}else{step}
    }
    _=>{
     let step=retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| if route==7{self.handles.close_reply(Some(loan.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)}else{self.handles.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)},if route==7{self.handles.close_reply(Some(loan.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)}else{self.handles.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)})?;
     if self.handles.terminal_is_empty(){self.handles=<HandlesChild as RetainedDiffApply<List<Puzzle2dHandle>,Puzzle2dHandlesDelta>>::new();let cursor=self.cursor+1;if self.next_stage(d.get(),cursor,HANDLES_STAGE,FINISHED){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())}}else{RetainedCloneStep::Progress(step.progress())}
    }
   };
   let mut progress=step.progress();progress.copied_bytes+=1;
   if route<=2&&matches!(step,RetainedCloneStep::Complete(_)){self.cursor=0;return Ok(if self.next_stage(d.get(),0,HANDLES_STAGE,FINISHED){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})}
   Ok(match step{RetainedCloneStep::Complete(_)if self.stage==FINISHED=>RetainedCloneStep::Complete(progress),_=>RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}
impl RetainedDiffApply<List<Puzzle2dNode>,Puzzle2dNodesDelta> for Puzzle2dNodesApply{
 fn new()->Self{Self{nodes:<NodesChild as RetainedDiffApply<List<Puzzle2dNode>,Puzzle2dNodesDelta>>::new(),handles:<HandlesChild as RetainedDiffApply<List<Puzzle2dHandle>,Puzzle2dHandlesDelta>>::new(),flight:Default::default(),stage:NODES_PREFLIGHT,cursor:0,handles_refused:false}}
 fn preflight_demand(&self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:RetainedCloneRef<'_,List<Puzzle2dNode>>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  match self.stage{
   NODES_PREFLIGHT=>Self::nest(self.nodes.preflight_demand(d,s,p,body.saturating_sub(1),max)?),
   HANDLES_PREFLIGHT=>{let(dh,sh)=self.base(d,s)?;Self::nest(self.handles.preflight_demand(dh,sh,sh,body.saturating_sub(1),max)?)}
   HANDLES_CLOSE=>Self::nest(self.handles.close_demand(body.saturating_sub(1))?),
   _=>Err(invalid()),
  }
 }
 fn preflight_work_demand(&self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:RetainedCloneRef<'_,List<Puzzle2dNode>>,body:usize,max:u64)->Result<u64,ValueError>{
  match self.stage{
   NODES_PREFLIGHT=>self.nodes.preflight_work_demand(d,s,p,body.saturating_sub(1),max),
   HANDLES_PREFLIGHT=>{let(dh,sh)=self.base(d,s)?;self.handles.preflight_work_demand(dh,sh,sh,body.saturating_sub(1),max)}
   HANDLES_CLOSE=>self.handles.close_work_demand(body.saturating_sub(1)),
   _=>Err(invalid()),
  }
 }
 fn preflight_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:RetainedCloneRef<'_,List<Puzzle2dNode>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let units=self.preflight_work_demand(d,s,p,body,max)?;if units==0{return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
    if !retained_mutation_demand_fits(self.preflight_demand(d,s,p,body,max)?,g){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
    self.stage+1
   };
   let mut progress;
   let outcome=match route{
    1=>{let step=retained_routed!(self.flight,effect,recover,1,body,max,None,work,|r| self.nodes.preflight_reply(d,s,p,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,false),self.nodes.preflight_reply(d,s,p,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,true))?;progress=step.progress();
     match step{RetainedDiffPreflightAdvance::Ready(_,false)=>{self.stage=REFUSED;Some(false)}RetainedDiffPreflightAdvance::Ready(_,true)=>if self.next_stage(d.get(),0,HANDLES_PREFLIGHT,NODES_COMMIT){Some(true)}else{None},_=>None}}
    2=>{let(dh,sh)=self.base(d,s)?;let step=retained_routed!(self.flight,effect,recover,2,body,max,None,work,|r| self.handles.preflight_reply(dh,sh,sh,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,false),self.handles.preflight_reply(dh,sh,sh,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,true))?;progress=step.progress();
     match step{RetainedDiffPreflightAdvance::Ready(_,false)=>{self.stage=REFUSED;self.handles_refused=true;Some(false)}RetainedDiffPreflightAdvance::Ready(_,true)=>if self.retire(d.get(),HANDLES_CLOSE,HANDLES_PREFLIGHT,NODES_COMMIT){Some(true)}else{None}_=>None}}
    _=>{
     if self.handles.requires_original_control(){return Err(invalid().into())}
     let step=retained_routed!(self.flight,effect,recover,3,body,0,None,work,|r| self.handles.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),self.handles.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true))?;progress=step.progress();
     if self.handles.terminal_is_empty(){self.handles=<HandlesChild as RetainedDiffApply<List<Puzzle2dHandle>,Puzzle2dHandlesDelta>>::new();let cursor=self.cursor+1;if self.next_stage(d.get(),cursor,HANDLES_PREFLIGHT,NODES_COMMIT){Some(true)}else{None}}else{None}
    }
   };
   progress.copied_bytes+=1;
   Ok(match outcome{Some(admitted)=>RetainedDiffPreflightAdvance::Ready(progress,admitted),None=>RetainedDiffPreflightAdvance::Progress(progress)})
  })();conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
 }
 fn take_messages(&mut self)->Vec<MutationMessage>{if self.handles_refused{self.handles.take_messages()}else{self.nodes.take_messages()}}
 fn commit_demand(&self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:&List<Puzzle2dNode>,body:usize)->Result<RetirementDemand,ValueError>{
  match self.stage{
   NODES_COMMIT=>Self::nest(self.nodes.commit_demand(d,s,p,body.saturating_sub(1))?),
   HANDLES_STAGE=>{let(dh,sh)=self.base(d,s)?;Self::nest(self.handles.preflight_demand(dh,sh,sh,body.saturating_sub(1),u64::MAX)?)}
   HANDLES_COMMIT=>{let(dh,sh)=self.base(d,s)?;let index=locate(p,&d.get().modified[self.cursor].id)?;let node=p.get(index).ok_or_else(invalid)?;Self::nest(self.handles.commit_demand(dh,sh,&node.handles,body.saturating_sub(1))?)}
   HANDLES_RETIRE=>Self::nest(self.handles.close_demand(body.saturating_sub(1))?),
   _=>Err(invalid()),
  }
 }
 fn commit_work_demand(&self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:&List<Puzzle2dNode>,body:usize)->Result<u64,ValueError>{
  match self.stage{
   NODES_COMMIT=>self.nodes.commit_work_demand(d,s,p,body.saturating_sub(1)),
   HANDLES_STAGE=>{let(dh,sh)=self.base(d,s)?;self.handles.preflight_work_demand(dh,sh,sh,body.saturating_sub(1),u64::MAX)}
   HANDLES_COMMIT=>{let(dh,sh)=self.base(d,s)?;let index=locate(p,&d.get().modified[self.cursor].id)?;let node=p.get(index).ok_or_else(invalid)?;self.handles.commit_work_demand(dh,sh,&node.handles,body.saturating_sub(1))?.checked_add(RetainedListStore::row_work_demand(p,index)?).ok_or_else(invalid)}
   HANDLES_RETIRE=>self.handles.close_work_demand(body.saturating_sub(1)),
   _=>Err(invalid()),
  }
 }
 fn commit(&mut self,_:RetainedCloneRef<'_,Puzzle2dNodesDelta>,_:RetainedCloneRef<'_,List<Puzzle2dNode>>,_:&mut List<Puzzle2dNode>,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->OriginalRetirementOutcome{RetainedWorkOutcome{result:Err(invalid().into()),work:0}}
 fn commit_requires_reply(&self)->bool{true}
 fn commit_requires_original_birth(&self)->bool{match self.stage{NODES_COMMIT=>self.nodes.commit_requires_original_birth(),HANDLES_COMMIT=>self.handles.commit_requires_original_birth(),_=>false}}
 fn commit_requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}match self.stage{NODES_COMMIT=>self.nodes.commit_requires_original_control(),HANDLES_COMMIT=>self.handles.commit_requires_original_control(),HANDLES_RETIRE=>self.handles.requires_original_control(),_=>false}}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if self.stage==HANDLES_COMMIT{self.handles.commit_original_birth_step(original,grant)}else{self.nodes.commit_original_birth_step(original,grant)}}
 fn commit_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:&mut List<Puzzle2dNode>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,None,body,max,effect,capability,reply,recover)}
 fn commit_original_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle2dNodesDelta>,s:RetainedCloneRef<'_,List<Puzzle2dNode>>,p:&mut List<Puzzle2dNode>,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,Some(loan),body,max,effect,capability,reply,recover)}
 fn begin_close(&mut self){self.handles.begin_close();self.nodes.begin_close();}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.handles.terminal_is_empty(){return Self::nest(self.handles.close_demand(body.saturating_sub(1))?)}Self::nest(self.nodes.close_demand(body.saturating_sub(1))?)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.handles.terminal_is_empty(){return self.handles.close_work_demand(body.saturating_sub(1))}self.nodes.close_work_demand(body.saturating_sub(1))}
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}if !self.handles.terminal_is_empty(){return self.handles.requires_original_birth()}self.nodes.requires_original_birth()}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if !self.handles.terminal_is_empty(){return self.handles.requires_original_control()}self.nodes.requires_original_control()}
 fn close_original_birth_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.handles.terminal_is_empty(){return self.handles.close_original_birth_demand(body)}self.nodes.close_original_birth_demand(body)}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if !self.handles.terminal_is_empty(){return self.handles.close_original_birth_step(original,grant)}self.nodes.close_original_birth_step(original,grant)}
 fn close_reply<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let units=self.close_work_demand(body)?;if units==0||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(self.close_demand(body)?,g){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !self.handles.terminal_is_empty(){if self.handles.requires_original_control(){12}else{2}}else if self.nodes.requires_original_control(){11}else{1}
   };
   if route>=10&&original.is_none(){return Err(invalid().into())}
   let first=if route>=10{original.as_deref_mut()}else{None};let missing=||invalid();
   let result=retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| match route{1=>self.nodes.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),11=>self.nodes.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),2=>self.handles.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),_=>self.handles.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)},match route{1=>self.nodes.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true),11=>self.nodes.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true),2=>self.handles.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true),_=>self.handles.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)});
   let step=result?;let mut progress=step.progress();progress.copied_bytes+=1;
   Ok(if matches!(step,RetainedCloneStep::Complete(_))&&self.handles.terminal_is_empty()&&self.nodes.terminal_is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn terminal_is_empty(&self)->bool{self.nodes.terminal_is_empty()&&self.handles.terminal_is_empty()&&self.flight.idle()}
}
