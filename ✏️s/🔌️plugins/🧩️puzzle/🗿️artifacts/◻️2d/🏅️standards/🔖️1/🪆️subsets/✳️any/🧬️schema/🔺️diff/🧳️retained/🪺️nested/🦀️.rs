/// 🪺️ A row patch that also carries a keyed list delta applies its sparse fields first and the nested list second, and closes the nested list first.
macro_rules! nested_list_patch_apply{
($(#[$doc:meta])* $apply:ident,$row:ty,$patch:ty,$field:ident,$child:ty,$delta:ty)=>{
$(#[$doc])*
pub struct $apply{head:RetainedPatchDiffApply<$row,$patch>,list:RetainedListDiffApply<$child,List<$child>,$delta>,flight:Flight,head_staged:bool,listed:bool,head_done:bool}
impl RetainedDiffFragment<$row> for $patch{type FragmentApply=$apply;}
impl $apply{
 fn child(g:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.saturating_sub(1),maximum_depth:g.maximum_depth.saturating_sub(1),..g}}
 fn nest(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(1).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
 fn listed(d:&$patch)->bool{d.$field.is_some()}
 fn commit_run<'r>(&mut self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:&mut $row,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let quote=self.commit_demand(d,s,&*p,body)?;let units=self.commit_work_demand(d,s,&*p,body)?;
    if units==0||units>max||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(quote,g){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !self.head_done{1}else if loan.is_some(){3}else{2}
   };
   let mut receipt=RetainedCloneProgress{copied_bytes:1,..Default::default()};
   let step=if route==1{
    let turn=self.head.commit(d,s,p,&mut effect.nested(Self::child(g)),capability);work+=turn.work;let step=turn.result?;
    if matches!(step,RetainedCloneStep::Complete(_)){self.head_done=true}step
   }else{
    let sl=s.project(2,|row|&row.$field);let dl=d.project(1,|patch|patch.$field.as_ref().expect("nested list delta"));let first=if route==3{loan.as_deref_mut()}else{None};
    let missing=||invalid();
    let result=retained_routed!(self.flight,effect,recover,route,body,max,first,work,|r| if route==3{self.list.commit_original_reply(dl,sl,&mut p.$field,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)}else{self.list.commit_reply(dl,sl,&mut p.$field,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)},if route==3{self.list.commit_original_reply(dl,sl,&mut p.$field,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)}else{self.list.commit_reply(dl,sl,&mut p.$field,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)});
    result?
   };
   let progress=step.progress();receipt.copied_items=progress.copied_items;receipt.copied_bytes+=progress.copied_bytes;receipt.retained_capacity_bytes=progress.retained_capacity_bytes;receipt.released_bytes=progress.released_bytes;
   let finished=matches!(step,RetainedCloneStep::Complete(_))&&(route!=1||!self.listed);
   Ok(if finished{RetainedCloneStep::Complete(receipt)}else{RetainedCloneStep::Progress(receipt)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}
impl RetainedDiffApply<$row,$patch> for $apply{
 fn new()->Self{Self{head:<RetainedPatchDiffApply<$row,$patch> as RetainedDiffApply<$row,$patch>>::new(),list:<RetainedListDiffApply<$child,List<$child>,$delta> as RetainedDiffApply<List<$child>,$delta>>::new(),flight:Default::default(),head_staged:false,listed:false,head_done:false}}
 fn preflight_demand(&self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:RetainedCloneRef<'_,$row>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  if !self.head_staged{return Self::nest(self.head.preflight_demand(d,s,p,body.saturating_sub(1),max)?)}
  if !self.listed{return Err(invalid())}
  Self::nest(self.list.preflight_demand(d.project(1,|patch|patch.$field.as_ref().expect("nested list delta")),s.project(2,|row|&row.$field),p.project(3,|row|&row.$field),body.saturating_sub(1),max)?)
 }
 fn preflight_work_demand(&self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:RetainedCloneRef<'_,$row>,body:usize,max:u64)->Result<u64,ValueError>{
  if !self.head_staged{return self.head.preflight_work_demand(d,s,p,body.saturating_sub(1),max)}
  if !self.listed{return Err(invalid())}
  self.list.preflight_work_demand(d.project(1,|patch|patch.$field.as_ref().expect("nested list delta")),s.project(2,|row|&row.$field),p.project(3,|row|&row.$field),body.saturating_sub(1),max)
 }
 fn preflight_reply<'r>(&mut self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:RetainedCloneRef<'_,$row>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let units=self.preflight_work_demand(d,s,p,body,max)?;if units==0{return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
    if !retained_mutation_demand_fits(self.preflight_demand(d,s,p,body,max)?,g){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
    if !self.head_staged{1}else{2}
   };
   let step=if route==1{
    retained_routed!(self.flight,effect,recover,1,body,max,None,work,|r| self.head.preflight_reply(d,s,p,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,false),self.head.preflight_reply(d,s,p,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,true))
   }else{
    let dl=d.project(1,|patch|patch.$field.as_ref().expect("nested list delta"));let sl=s.project(2,|row|&row.$field);let pl=p.project(3,|row|&row.$field);
    retained_routed!(self.flight,effect,recover,2,body,max,None,work,|r| self.list.preflight_reply(dl,sl,pl,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,false),self.list.preflight_reply(dl,sl,pl,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,true))
   }?;
   let mut progress=step.progress();progress.copied_bytes+=1;
   Ok(match step{
    RetainedDiffPreflightAdvance::Progress(_)=>RetainedDiffPreflightAdvance::Progress(progress),
    RetainedDiffPreflightAdvance::Ready(_,admitted)=>if route==1{
     self.head_staged=true;self.listed=Self::listed(d.get());
     if admitted&&self.listed{RetainedDiffPreflightAdvance::Progress(progress)}else{RetainedDiffPreflightAdvance::Ready(progress,admitted)}
    }else{RetainedDiffPreflightAdvance::Ready(progress,admitted)},
   })
  })();conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
 }
 fn take_messages(&mut self)->Vec<MutationMessage>{self.list.take_messages()}
 fn commit_demand(&self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:&$row,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.head_done{return Self::nest(self.head.commit_demand(d,s,p,body.saturating_sub(1))?)}
  if !self.listed{return Err(invalid())}
  Self::nest(self.list.commit_demand(d.project(1,|patch|patch.$field.as_ref().expect("nested list delta")),s.project(2,|row|&row.$field),&p.$field,body.saturating_sub(1))?)
 }
 fn commit_work_demand(&self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:&$row,body:usize)->Result<u64,ValueError>{
  if !self.head_done{return self.head.commit_work_demand(d,s,p,body.saturating_sub(1))}
  if !self.listed{return Err(invalid())}
  self.list.commit_work_demand(d.project(1,|patch|patch.$field.as_ref().expect("nested list delta")),s.project(2,|row|&row.$field),&p.$field,body.saturating_sub(1))
 }
 fn commit(&mut self,_:RetainedCloneRef<'_,$patch>,_:RetainedCloneRef<'_,$row>,_:&mut $row,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->OriginalRetirementOutcome{RetainedWorkOutcome{result:Err(invalid().into()),work:0}}
 fn commit_requires_reply(&self)->bool{true}
 fn commit_requires_original_birth(&self)->bool{self.head_done&&self.listed&&self.list.commit_requires_original_birth()}
 fn commit_requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}self.head_done&&self.listed&&self.list.commit_requires_original_control()}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.list.commit_original_birth_step(original,grant)}
 fn commit_reply<'r>(&mut self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:&mut $row,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,None,body,max,effect,capability,reply,recover)}
 fn commit_original_reply<'r>(&mut self,d:RetainedCloneRef<'_,$patch>,s:RetainedCloneRef<'_,$row>,p:&mut $row,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,Some(loan),body,max,effect,capability,reply,recover)}
 fn begin_close(&mut self){self.list.begin_close();self.head.begin_close();}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.list.terminal_is_empty(){return Self::nest(self.list.close_demand(body.saturating_sub(1))?)}Self::nest(self.head.close_demand(body.saturating_sub(1))?)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.list.terminal_is_empty(){return self.list.close_work_demand(body.saturating_sub(1))}self.head.close_work_demand(body.saturating_sub(1))}
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}if !self.list.terminal_is_empty(){return self.list.requires_original_birth()}self.head.requires_original_birth()}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if !self.list.terminal_is_empty(){return self.list.requires_original_control()}self.head.requires_original_control()}
 fn close_original_birth_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.list.terminal_is_empty(){return self.list.close_original_birth_demand(body)}self.head.close_original_birth_demand(body)}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if !self.list.terminal_is_empty(){return self.list.close_original_birth_step(original,grant)}self.head.close_original_birth_step(original,grant)}
 fn close_reply<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let units=self.close_work_demand(body)?;if units==0||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(self.close_demand(body)?,g){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !self.list.terminal_is_empty(){if self.list.requires_original_control(){12}else{2}}else if self.head.requires_original_control(){11}else{1}
   };
   if route>=10&&original.is_none(){return Err(invalid().into())}
   let first=if route>=10{original.as_deref_mut()}else{None};let missing=||invalid();
   let result=retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| match route{1=>self.head.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),11=>self.head.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),2=>self.list.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false),_=>self.list.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)},match route{1=>self.head.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true),11=>self.head.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true),2=>self.list.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true),_=>self.list.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)});
   let step=result?;let mut progress=step.progress();progress.copied_bytes+=1;
   Ok(if matches!(step,RetainedCloneStep::Complete(_))&&self.list.terminal_is_empty()&&self.head.terminal_is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn terminal_is_empty(&self)->bool{self.head.terminal_is_empty()&&self.list.terminal_is_empty()&&self.flight.idle()}
}
}}
