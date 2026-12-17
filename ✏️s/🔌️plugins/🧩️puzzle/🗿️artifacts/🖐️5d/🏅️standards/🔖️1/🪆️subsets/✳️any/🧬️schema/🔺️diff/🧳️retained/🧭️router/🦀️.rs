/// 🧭️ The full Puzzle5d diff applies its six keyed fields in the fixed order root scalars, meta, kind compatibility, parts, fasteners, target volumes: every present field is preflighted against the base and admitted before the first write, commits run in the same order, and closes run in reverse. The root scalars are `domain`, `label`, `kind_catalogs` and `kind_catalogs_extra`, exchanged through the shared row patch with the diff itself as the patch. `artifact` and `schema` are never authored by a mutation and are refused as an unsupported owner.
pub struct Puzzle5dDiffApply{root:RootField,meta:MetaField,compat:CompatField,parts:PartsField,fasteners:FastenersField,volumes:VolumesField,flight:Flight,stage:u8}
type RootField=RetainedPatchDiffApply<Puzzle5dSnapshot,Puzzle5dDiff>;
type MetaField=<Puzzle5dMetaPatch as RetainedDiffFragment<Puzzle5dMeta>>::FragmentApply;
type CompatField=<Puzzle5dKindCompatibilityDelta as RetainedDiffFragment<Vec<Puzzle5dKindCompatibility>>>::FragmentApply;
type PartsField=<Puzzle5dPartsDelta as RetainedDiffFragment<Puzzle5dParts>>::FragmentApply;
type FastenersField=<Puzzle5dFastenersDelta as RetainedDiffFragment<Vec<Puzzle5dFastener>>>::FragmentApply;
type VolumesField=<Puzzle5dTargetVolumesDelta as RetainedDiffFragment<Vec<Puzzle5dTargetVolume>>>::FragmentApply;
const FIELDS:usize=6;const PENDING:u8=u8::MAX;
impl RetainedDiff<Puzzle5dSnapshot> for Puzzle5dDiff{type Apply=Puzzle5dDiffApply;}
macro_rules! router_child{(shared,$s:ident,$f:ident)=>{&$s.$f};(mutable,$s:ident,$f:ident)=>{&mut $s.$f}}
macro_rules! router_post{(view,$p:ident,$q:expr,$f:ident)=>{$p.project($q,|x|&x.$f)};(shared,$p:ident,$q:expr,$f:ident)=>{&$p.$f};(mutable,$p:ident,$q:expr,$f:ident)=>{&mut $p.$f}}
macro_rules! router_root{(view,$p:ident)=>{$p};(shared,$p:ident)=>{$p};(mutable,$p:ident)=>{&mut *$p}}
macro_rules! router_children{($s:ident,$at:expr,$bk:tt,$other:expr,|$c:ident| $body:expr)=>{match $at{
 0=>{let $c=router_child!($bk,$s,root);$body}1=>{let $c=router_child!($bk,$s,meta);$body}2=>{let $c=router_child!($bk,$s,compat);$body}
 3=>{let $c=router_child!($bk,$s,parts);$body}4=>{let $c=router_child!($bk,$s,fasteners);$body}5=>{let $c=router_child!($bk,$s,volumes);$body}
 _=>$other,
}}}
macro_rules! router_field{($s:ident,$at:expr,$bk:tt,$d:ident,$b:ident,$p:ident,$pk:tt,|$c:ident,$dc:ident,$sc:ident,$pc:ident| $body:expr)=>{match $at{
 0=>{let $c=router_child!($bk,$s,root);let $dc=$d;let $sc=$b;let $pc=router_root!($pk,$p);$body}
 1=>{let $c=router_child!($bk,$s,meta);let $dc=$d.project(11,|x|x.meta.as_ref().expect("meta patch"));let $sc=$b.project(11,|x|&x.meta);let $pc=router_post!($pk,$p,11,meta);$body}
 2=>{let $c=router_child!($bk,$s,compat);let $dc=$d.project(12,|x|x.kind_compatibility.as_ref().expect("kind compatibility delta"));let $sc=$b.project(12,|x|&x.kind_compatibility);let $pc=router_post!($pk,$p,12,kind_compatibility);$body}
 3=>{let $c=router_child!($bk,$s,parts);let $dc=$d.project(13,|x|x.parts.as_ref().expect("parts delta"));let $sc=$b.project(13,|x|&x.parts);let $pc=router_post!($pk,$p,13,parts);$body}
 4=>{let $c=router_child!($bk,$s,fasteners);let $dc=$d.project(14,|x|x.fasteners.as_ref().expect("fasteners delta"));let $sc=$b.project(14,|x|&x.fasteners);let $pc=router_post!($pk,$p,14,fasteners);$body}
 5=>{let $c=router_child!($bk,$s,volumes);let $dc=$d.project(15,|x|x.target_volumes.as_ref().expect("target volumes delta"));let $sc=$b.project(15,|x|&x.target_volumes);let $pc=router_post!($pk,$p,15,target_volumes);$body}
 _=>return Err(invalid().into()),
}}}
impl Puzzle5dDiffApply{
 fn child(g:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.saturating_sub(1),maximum_depth:g.maximum_depth.saturating_sub(1),..g}}
 fn nest(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(1).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
 fn empty_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
 fn present(d:&Puzzle5dDiff,at:usize)->bool{match at{0=>d.domain.is_some()||d.label.is_some()||d.kind_catalogs.is_some()||d.kind_catalogs_extra.is_some(),1=>d.meta.is_some(),2=>d.kind_compatibility.is_some(),3=>d.parts.is_some(),4=>d.fasteners.is_some(),_=>d.target_volumes.is_some()}}
 fn first(d:&Puzzle5dDiff,from:usize)->usize{(from..FIELDS).find(|&at|Self::present(d,at)).unwrap_or(FIELDS)}
 fn at(&self,d:&Puzzle5dDiff)->usize{if self.stage==PENDING{Self::first(d,0)}else{self.stage as usize}}
 fn current(&self)->usize{if self.stage==PENDING{FIELDS}else{self.stage as usize}}
 fn supported(d:&Puzzle5dDiff)->Result<(),ValueError>{if d.artifact.is_some()||d.schema.is_some(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Puzzle5d retained diff apply never writes the artifact or schema"))}Ok(())}
 fn open(&self)->Option<usize>{if !self.volumes.terminal_is_empty(){Some(5)}else if !self.fasteners.terminal_is_empty(){Some(4)}else if !self.parts.terminal_is_empty(){Some(3)}else if !self.compat.terminal_is_empty(){Some(2)}else if !self.meta.terminal_is_empty(){Some(1)}else if !self.root.terminal_is_empty(){Some(0)}else{None}}
 fn controlled(&self,at:usize,commit:bool)->bool{router_children!(self,at,shared,false,|c| if commit{c.commit_requires_original_control()}else{c.requires_original_control()})}
 fn birth(&self,at:usize,commit:bool)->bool{router_children!(self,at,shared,false,|c| if commit{c.commit_requires_original_birth()}else{c.requires_original_birth()})}
 fn commit_run<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:&mut Puzzle5dSnapshot,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let current=self.current();
   let controlled=self.commit_requires_original_control();
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let quote=self.commit_demand(d,s,&*p,body)?;let units=self.commit_work_demand(d,s,&*p,body)?;
    if units==0||units>max||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(quote,g){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if controlled&&loan.is_none(){return Err(invalid().into())}
    if current>=FIELDS{0}else{current as u8+1+if controlled{10}else{0}}
   };
   if route==0{
    if recover||!effect.performed(1)?{return Err(invalid().into())}
    work=1;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:1,..Default::default()}))
   }
   let at=usize::from((route-1)%10);
   let first=if route>=11{loan.as_deref_mut()}else{None};let missing=||invalid();
   let step=router_field!(self,at,mutable,d,s,p,mutable,|c,dc,sc,pc| retained_routed!(self.flight,effect,recover,route,body,max,first,work,|r| if route>=11{c.commit_original_reply(dc,sc,pc,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)}else{c.commit_reply(dc,sc,pc,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,false)},if route>=11{c.commit_original_reply(dc,sc,pc,loan.as_deref_mut().ok_or_else(missing)?,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)}else{c.commit_reply(dc,sc,pc,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),capability,r,true)})?);
   let mut progress=step.progress();progress.copied_bytes+=1;
   if matches!(step,RetainedCloneStep::Complete(_)){
    let next=Self::first(d.get(),at+1);self.stage=next as u8;
    return Ok(if next>=FIELDS{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
   }
   Ok(RetainedCloneStep::Progress(progress))
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}
impl RetainedDiffApply<Puzzle5dSnapshot,Puzzle5dDiff> for Puzzle5dDiffApply{
 fn new()->Self{Self{root:<RootField as RetainedDiffApply<Puzzle5dSnapshot,Puzzle5dDiff>>::new(),meta:<MetaField as RetainedDiffApply<Puzzle5dMeta,Puzzle5dMetaPatch>>::new(),compat:<CompatField as RetainedDiffApply<Vec<Puzzle5dKindCompatibility>,Puzzle5dKindCompatibilityDelta>>::new(),parts:<PartsField as RetainedDiffApply<Puzzle5dParts,Puzzle5dPartsDelta>>::new(),fasteners:<FastenersField as RetainedDiffApply<Vec<Puzzle5dFastener>,Puzzle5dFastenersDelta>>::new(),volumes:<VolumesField as RetainedDiffApply<Vec<Puzzle5dTargetVolume>,Puzzle5dTargetVolumesDelta>>::new(),flight:Default::default(),stage:PENDING}}
 fn preflight_demand(&self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:RetainedCloneRef<'_,Puzzle5dSnapshot>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  Self::supported(d.get())?;
  let at=self.at(d.get());
  if at>=FIELDS{return Ok(Self::empty_demand())}
  router_field!(self,at,shared,d,s,p,view,|c,dc,sc,pc| Self::nest(c.preflight_demand(dc,sc,pc,body.saturating_sub(1),max)?))
 }
 fn preflight_work_demand(&self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:RetainedCloneRef<'_,Puzzle5dSnapshot>,body:usize,max:u64)->Result<u64,ValueError>{
  Self::supported(d.get())?;
  let at=self.at(d.get());
  if at>=FIELDS{return Ok(1)}
  router_field!(self,at,shared,d,s,p,view,|c,dc,sc,pc| c.preflight_work_demand(dc,sc,pc,body.saturating_sub(1),max))
 }
 fn preflight_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:RetainedCloneRef<'_,Puzzle5dSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let units=self.preflight_work_demand(d,s,p,body,max)?;if units==0||units>max||effect.remaining_work_units()?<units{return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
    if !retained_mutation_demand_fits(self.preflight_demand(d,s,p,body,max)?,g){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
    let at=self.at(d.get());if at>=FIELDS{0}else{at as u8+1}
   };
   if route==0{
    if recover||!effect.performed(1)?{return Err(invalid().into())}
    work=1;self.stage=FIELDS as u8;
    return Ok(RetainedDiffPreflightAdvance::Ready(RetainedCloneProgress{copied_bytes:1,..Default::default()},true))
   }
   let at=usize::from(route-1);
   let step=router_field!(self,at,mutable,d,s,p,view,|c,dc,sc,pc| retained_routed!(self.flight,effect,recover,route,body,max,None,work,|r| c.preflight_reply(dc,sc,pc,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,false),c.preflight_reply(dc,sc,pc,body.saturating_sub(1),max,&mut effect.nested(Self::child(g)),&mut *receiving,r,true))?);
   let mut progress=step.progress();progress.copied_bytes+=1;
   self.stage=at as u8;
   Ok(match step{
    RetainedDiffPreflightAdvance::Progress(_)=>RetainedDiffPreflightAdvance::Progress(progress),
    RetainedDiffPreflightAdvance::Ready(_,false)=>RetainedDiffPreflightAdvance::Ready(progress,false),
    RetainedDiffPreflightAdvance::Ready(_,true)=>{
     let next=Self::first(d.get(),at+1);
     if next>=FIELDS{self.stage=Self::first(d.get(),0) as u8;RetainedDiffPreflightAdvance::Ready(progress,true)}else{self.stage=next as u8;RetainedDiffPreflightAdvance::Progress(progress)}
    }
   })
  })();conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
 }
 fn take_messages(&mut self)->Vec<MutationMessage>{let mut rows=Vec::new();for next in [self.root.take_messages(),self.meta.take_messages(),self.compat.take_messages(),self.parts.take_messages(),self.fasteners.take_messages(),self.volumes.take_messages()]{if rows.is_empty(){rows=next}else{rows.extend(next)}}rows}
 fn commit_demand(&self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:&Puzzle5dSnapshot,body:usize)->Result<RetirementDemand,ValueError>{
  let at=self.current();
  if at>=FIELDS{return Ok(Self::empty_demand())}
  router_field!(self,at,shared,d,s,p,shared,|c,dc,sc,pc| Self::nest(c.commit_demand(dc,sc,pc,body.saturating_sub(1))?))
 }
 fn commit_work_demand(&self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:&Puzzle5dSnapshot,body:usize)->Result<u64,ValueError>{
  let at=self.current();
  if at>=FIELDS{return Ok(1)}
  router_field!(self,at,shared,d,s,p,shared,|c,dc,sc,pc| c.commit_work_demand(dc,sc,pc,body.saturating_sub(1)))
 }
 fn commit(&mut self,_:RetainedCloneRef<'_,Puzzle5dDiff>,_:RetainedCloneRef<'_,Puzzle5dSnapshot>,_:&mut Puzzle5dSnapshot,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->OriginalRetirementOutcome{RetainedWorkOutcome{result:Err(invalid().into()),work:0}}
 fn commit_requires_reply(&self)->bool{true}
 fn commit_requires_original_birth(&self)->bool{self.birth(self.current(),true)}
 fn commit_requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}self.controlled(self.current(),true)}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{let at=self.current();router_children!(self,at,mutable,nest_poll(),|c| c.commit_original_birth_step(original,grant))}
 fn commit_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:&mut Puzzle5dSnapshot,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,None,body,max,effect,capability,reply,recover)}
 fn commit_original_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle5dDiff>,s:RetainedCloneRef<'_,Puzzle5dSnapshot>,p:&mut Puzzle5dSnapshot,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,Some(loan),body,max,effect,capability,reply,recover)}
 fn begin_close(&mut self){self.volumes.begin_close();self.fasteners.begin_close();self.parts.begin_close();self.compat.begin_close();self.meta.begin_close();self.root.begin_close();}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{let at=self.open().unwrap_or(0);router_children!(self,at,shared,Err(invalid()),|c| Self::nest(c.close_demand(body.saturating_sub(1))?))}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{let at=self.open().unwrap_or(0);router_children!(self,at,shared,Err(invalid()),|c| c.close_work_demand(body.saturating_sub(1)))}
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}self.open().is_some_and(|at|self.birth(at,false))}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}self.open().is_some_and(|at|self.controlled(at,false))}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{let at=self.open().unwrap_or(0);router_children!(self,at,mutable,nest_poll(),|c| c.close_original_birth_step(original,grant))}
 fn close_reply<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    let units=self.close_work_demand(body)?;if units==0||effect.remaining_work_units()?<units||!retained_mutation_demand_fits(self.close_demand(body)?,g){return Ok(RetainedCloneStep::Progress(Default::default()))}
    let at=self.open().ok_or_else(invalid)?;at as u8+1+if self.controlled(at,false){10}else{0}
   };
   if route>=11&&original.is_none(){return Err(invalid().into())}
   let at=usize::from((route-1)%10);
   let first=if route>=11{original.as_deref_mut()}else{None};let missing=||invalid();
   let step=router_children!(self,at,mutable,return Err(invalid().into()),|c| retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| if route>=11{c.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)}else{c.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)},if route>=11{c.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)}else{c.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)})?);
   let mut progress=step.progress();progress.copied_bytes+=1;
   Ok(if matches!(step,RetainedCloneStep::Complete(_))&&self.open().is_none(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn terminal_is_empty(&self)->bool{self.open().is_none()&&self.flight.idle()}
}
