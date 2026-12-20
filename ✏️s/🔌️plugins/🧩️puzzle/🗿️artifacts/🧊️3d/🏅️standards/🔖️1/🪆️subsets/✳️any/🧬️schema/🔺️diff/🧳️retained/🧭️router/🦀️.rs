/// 🧭️ Each present Puzzle3d diff field is preflighted against the base before the first write.
/// Commits follow field order and closes run in reverse. Artifact and schema replacement have no retained owner here.
pub struct Puzzle3dDiffApply{domain:DomainField,meta:MetaField,kind_compatibility:KindCompatibilityField,objects:ObjectsField,attractions:AttractionsField,target_volumes:TargetVolumesField,references:ReferencesField,flight:Flight,stage:u8}
type DomainField=RetainedPatchDiffApply<Puzzle3dSnapshot,Puzzle3dDiff>;
type MetaField=<Puzzle3dMetaPatch as RetainedDiffFragment<Puzzle3dMeta>>::FragmentApply;
type KindCompatibilityField=<Puzzle3dKindCompatibilityDelta as RetainedDiffFragment<Vec<Puzzle3dKindCompatibility>>>::FragmentApply;
type ObjectsField=<Puzzle3dObjectsDelta as RetainedDiffFragment<Vec<Puzzle3dObject>>>::FragmentApply;
type AttractionsField=<Puzzle3dAttractionsDelta as RetainedDiffFragment<Vec<Puzzle3dAttraction>>>::FragmentApply;
type TargetVolumesField=<Puzzle3dTargetVolumesDelta as RetainedDiffFragment<Vec<Puzzle3dTargetVolume>>>::FragmentApply;
type ReferencesField=<Puzzle3dReferencesDelta as RetainedDiffFragment<Vec<Puzzle3dReference>>>::FragmentApply;
const FIELDS:usize=7;const PENDING:u8=u8::MAX;
impl RetainedDiff<Puzzle3dSnapshot> for Puzzle3dDiff{type Apply=Puzzle3dDiffApply;}
macro_rules! router_child{(shared,$s:ident,$f:ident)=>{&$s.$f};(mutable,$s:ident,$f:ident)=>{&mut $s.$f}}
macro_rules! router_post{(view,$p:ident,$q:expr,$f:ident)=>{$p.project($q,|x|&x.$f)};(shared,$p:ident,$q:expr,$f:ident)=>{&$p.$f};(mutable,$p:ident,$q:expr,$f:ident)=>{&mut $p.$f}}
macro_rules! router_kind_compatibility{
 (view,$p:ident)=>{$p.project(2,|x|&x.meta).project(1,|meta|&meta.kind_compatibility)};
 (shared,$p:ident)=>{&$p.meta.kind_compatibility};
 (mutable,$p:ident)=>{&mut $p.meta.kind_compatibility};
}
macro_rules! router_whole{(view,$p:ident)=>{$p};(shared,$p:ident)=>{$p};(mutable,$p:ident)=>{&mut *$p}}
macro_rules! router_field{($s:ident,$at:expr,$bk:tt,$d:ident,$b:ident,$p:ident,$pk:tt,|$c:ident,$dc:ident,$sc:ident,$pc:ident| $body:expr)=>{match $at{
 0=>{let $c=router_child!($bk,$s,domain);let $dc=$d;let $sc=$b;let $pc=router_whole!($pk,$p);$body}
 1=>{let $c=router_child!($bk,$s,meta);let $dc=$d.project(3,|x|x.meta.as_ref().expect("meta delta"));let $sc=$b.project(2,|x|&x.meta);let $pc=router_post!($pk,$p,2,meta);$body}
 2=>{
  let $c=router_child!($bk,$s,kind_compatibility);
  let $dc=$d.project(3,|x|x.meta.as_ref().expect("meta delta")).project(1,|meta|meta.kind_compatibility.as_ref().expect("kind compatibility delta"));
  let $sc=router_kind_compatibility!(view,$b);
  let $pc=router_kind_compatibility!($pk,$p);
  $body
 }
 3=>{let $c=router_child!($bk,$s,objects);let $dc=$d.project(4,|x|x.objects.as_ref().expect("objects delta"));let $sc=$b.project(3,|x|&x.objects);let $pc=router_post!($pk,$p,3,objects);$body}
 4=>{let $c=router_child!($bk,$s,attractions);let $dc=$d.project(5,|x|x.attractions.as_ref().expect("attractions delta"));let $sc=$b.project(4,|x|&x.attractions);let $pc=router_post!($pk,$p,4,attractions);$body}
 5=>{let $c=router_child!($bk,$s,target_volumes);let $dc=$d.project(6,|x|x.target_volumes.as_ref().expect("target_volumes delta"));let $sc=$b.project(5,|x|&x.target_volumes);let $pc=router_post!($pk,$p,5,target_volumes);$body}
 6=>{let $c=router_child!($bk,$s,references);let $dc=$d.project(7,|x|x.references.as_ref().expect("references delta"));let $sc=$b.project(6,|x|&x.references);let $pc=router_post!($pk,$p,6,references);$body}
 _=>return Err(invalid().into()),
}}}
macro_rules! router_closing{($s:ident,$at:expr,$bk:tt,|$c:ident| $body:expr)=>{match $at{
 0=>{let $c=router_child!($bk,$s,domain);$body}
 1=>{let $c=router_child!($bk,$s,meta);$body}
 2=>{let $c=router_child!($bk,$s,kind_compatibility);$body}
 3=>{let $c=router_child!($bk,$s,objects);$body}
 4=>{let $c=router_child!($bk,$s,attractions);$body}
 5=>{let $c=router_child!($bk,$s,target_volumes);$body}
 6=>{let $c=router_child!($bk,$s,references);$body}
 _=>return Err(invalid().into()),
}}}
impl Puzzle3dDiffApply{
 fn child(g:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.saturating_sub(1),maximum_depth:g.maximum_depth.saturating_sub(1),..g}}
 fn nest(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(1).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
 fn empty_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
 fn present(d:&Puzzle3dDiff,at:usize)->bool{match at{
  0=>d.domain.is_some(),
  1=>d.meta.as_ref().is_some_and(|meta|meta.kind_catalogs.is_some()),
  2=>d.meta.as_ref().is_some_and(|meta|meta.kind_compatibility.is_some()),
  3=>d.objects.is_some(),
  4=>d.attractions.is_some(),
  5=>d.target_volumes.is_some(),
  6=>d.references.is_some(),
  _=>false,
 }}
 fn first(d:&Puzzle3dDiff,from:usize)->usize{(from..FIELDS).find(|&at|Self::present(d,at)).unwrap_or(FIELDS)}
 fn at(&self,d:&Puzzle3dDiff)->usize{if self.stage==PENDING{Self::first(d,0)}else{self.stage as usize}}
 fn current(&self)->usize{if self.stage==PENDING{FIELDS}else{self.stage as usize}}
 fn supported(d:&Puzzle3dDiff)->Result<(),ValueError>{if d.artifact.is_some()||d.schema.is_some(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Puzzle3d retained diff apply never writes the artifact or the schema"))}Ok(())}
 fn open(&self)->Option<usize>{if !self.references.terminal_is_empty(){Some(6)}else if !self.target_volumes.terminal_is_empty(){Some(5)}else if !self.attractions.terminal_is_empty(){Some(4)}else if !self.objects.terminal_is_empty(){Some(3)}else if !self.kind_compatibility.terminal_is_empty(){Some(2)}else if !self.meta.terminal_is_empty(){Some(1)}else if !self.domain.terminal_is_empty(){Some(0)}else {None}}
 fn controlled(&self,at:usize,commit:bool)->bool{match(at,commit){
  (0,true)=>self.domain.commit_requires_original_control(),
  (1,true)=>self.meta.commit_requires_original_control(),
  (2,true)=>self.kind_compatibility.commit_requires_original_control(),
  (3,true)=>self.objects.commit_requires_original_control(),
  (4,true)=>self.attractions.commit_requires_original_control(),
  (5,true)=>self.target_volumes.commit_requires_original_control(),
  (6,true)=>self.references.commit_requires_original_control(),
  (0,false)=>self.domain.requires_original_control(),
  (1,false)=>self.meta.requires_original_control(),
  (2,false)=>self.kind_compatibility.requires_original_control(),
  (3,false)=>self.objects.requires_original_control(),
  (4,false)=>self.attractions.requires_original_control(),
  (5,false)=>self.target_volumes.requires_original_control(),
  (6,false)=>self.references.requires_original_control(),
  _=>false,
 }}
 fn birth(&self,at:usize,commit:bool)->bool{match(at,commit){
  (0,true)=>self.domain.commit_requires_original_birth(),
  (1,true)=>self.meta.commit_requires_original_birth(),
  (2,true)=>self.kind_compatibility.commit_requires_original_birth(),
  (3,true)=>self.objects.commit_requires_original_birth(),
  (4,true)=>self.attractions.commit_requires_original_birth(),
  (5,true)=>self.target_volumes.commit_requires_original_birth(),
  (6,true)=>self.references.commit_requires_original_birth(),
  (0,false)=>self.domain.requires_original_birth(),
  (1,false)=>self.meta.requires_original_birth(),
  (2,false)=>self.kind_compatibility.requires_original_birth(),
  (3,false)=>self.objects.requires_original_birth(),
  (4,false)=>self.attractions.requires_original_birth(),
  (5,false)=>self.target_volumes.requires_original_birth(),
  (6,false)=>self.references.requires_original_birth(),
  _=>false,
 }}
 fn commit_run<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:&mut Puzzle3dSnapshot,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
impl RetainedDiffApply<Puzzle3dSnapshot,Puzzle3dDiff> for Puzzle3dDiffApply{
 fn new()->Self{Self{
  domain:<DomainField as RetainedDiffApply<Puzzle3dSnapshot,Puzzle3dDiff>>::new(),
  meta:<MetaField as RetainedDiffApply<Puzzle3dMeta,Puzzle3dMetaPatch>>::new(),
  kind_compatibility:<KindCompatibilityField as RetainedDiffApply<Vec<Puzzle3dKindCompatibility>,Puzzle3dKindCompatibilityDelta>>::new(),
  objects:<ObjectsField as RetainedDiffApply<Vec<Puzzle3dObject>,Puzzle3dObjectsDelta>>::new(),
  attractions:<AttractionsField as RetainedDiffApply<Vec<Puzzle3dAttraction>,Puzzle3dAttractionsDelta>>::new(),
  target_volumes:<TargetVolumesField as RetainedDiffApply<Vec<Puzzle3dTargetVolume>,Puzzle3dTargetVolumesDelta>>::new(),
  references:<ReferencesField as RetainedDiffApply<Vec<Puzzle3dReference>,Puzzle3dReferencesDelta>>::new(),
  flight:Default::default(),
  stage:PENDING,
 }}
 fn preflight_demand(&self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:RetainedCloneRef<'_,Puzzle3dSnapshot>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  Self::supported(d.get())?;
  let at=self.at(d.get());
  if at>=FIELDS{return Ok(Self::empty_demand())}
  router_field!(self,at,shared,d,s,p,view,|c,dc,sc,pc| Self::nest(c.preflight_demand(dc,sc,pc,body.saturating_sub(1),max)?))
 }
 fn preflight_work_demand(&self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:RetainedCloneRef<'_,Puzzle3dSnapshot>,body:usize,max:u64)->Result<u64,ValueError>{
  Self::supported(d.get())?;
  let at=self.at(d.get());
  if at>=FIELDS{return Ok(1)}
  router_field!(self,at,shared,d,s,p,view,|c,dc,sc,pc| c.preflight_work_demand(dc,sc,pc,body.saturating_sub(1),max))
 }
 fn preflight_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:RetainedCloneRef<'_,Puzzle3dSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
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
 fn take_messages(&mut self)->Vec<MutationMessage>{let mut rows=Vec::new();for next in [self.domain.take_messages(),self.meta.take_messages(),self.kind_compatibility.take_messages(),self.objects.take_messages(),self.attractions.take_messages(),self.target_volumes.take_messages(),self.references.take_messages()]{if rows.is_empty(){rows=next}else{rows.extend(next)}}rows}
 fn commit_demand(&self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:&Puzzle3dSnapshot,body:usize)->Result<RetirementDemand,ValueError>{
  let at=self.current();
  if at>=FIELDS{return Ok(Self::empty_demand())}
  router_field!(self,at,shared,d,s,p,shared,|c,dc,sc,pc| Self::nest(c.commit_demand(dc,sc,pc,body.saturating_sub(1))?))
 }
 fn commit_work_demand(&self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:&Puzzle3dSnapshot,body:usize)->Result<u64,ValueError>{
  let at=self.current();
  if at>=FIELDS{return Ok(1)}
  router_field!(self,at,shared,d,s,p,shared,|c,dc,sc,pc| c.commit_work_demand(dc,sc,pc,body.saturating_sub(1)))
 }
 fn commit(&mut self,_:RetainedCloneRef<'_,Puzzle3dDiff>,_:RetainedCloneRef<'_,Puzzle3dSnapshot>,_:&mut Puzzle3dSnapshot,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->OriginalRetirementOutcome{RetainedWorkOutcome{result:Err(invalid().into()),work:0}}
 fn commit_requires_reply(&self)->bool{true}
 fn commit_requires_original_birth(&self)->bool{self.birth(self.current(),true)}
 fn commit_requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}self.controlled(self.current(),true)}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.current(){
  0=>self.domain.commit_original_birth_step(original,grant),
  1=>self.meta.commit_original_birth_step(original,grant),
  2=>self.kind_compatibility.commit_original_birth_step(original,grant),
  3=>self.objects.commit_original_birth_step(original,grant),
  4=>self.attractions.commit_original_birth_step(original,grant),
  5=>self.target_volumes.commit_original_birth_step(original,grant),
  _=>self.references.commit_original_birth_step(original,grant),
 }}
 fn commit_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:&mut Puzzle3dSnapshot,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,None,body,max,effect,capability,reply,recover)}
 fn commit_original_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle3dDiff>,s:RetainedCloneRef<'_,Puzzle3dSnapshot>,p:&mut Puzzle3dSnapshot,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(d,s,p,Some(loan),body,max,effect,capability,reply,recover)}
 fn begin_close(&mut self){self.references.begin_close();self.target_volumes.begin_close();self.attractions.begin_close();self.objects.begin_close();self.kind_compatibility.begin_close();self.meta.begin_close();self.domain.begin_close();}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{let at=self.open().unwrap_or(0);router_closing!(self,at,shared,|c| Self::nest(c.close_demand(body.saturating_sub(1))?))}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{let at=self.open().unwrap_or(0);router_closing!(self,at,shared,|c| c.close_work_demand(body.saturating_sub(1)))}
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}self.open().is_some_and(|at|self.birth(at,false))}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}self.open().is_some_and(|at|self.controlled(at,false))}
 fn close_original_birth_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let at=self.open().ok_or_else(invalid)?;
  router_closing!(self,at,shared,|c|c.close_original_birth_demand(body))
 }
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.open().unwrap_or(0){
  0=>self.domain.close_original_birth_step(original,grant),
  1=>self.meta.close_original_birth_step(original,grant),
  2=>self.kind_compatibility.close_original_birth_step(original,grant),
  3=>self.objects.close_original_birth_step(original,grant),
  4=>self.attractions.close_original_birth_step(original,grant),
  5=>self.target_volumes.close_original_birth_step(original,grant),
  _=>self.references.close_original_birth_step(original,grant),
 }}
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
   let step=router_closing!(self,at,mutable,|c| retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| if route>=11{c.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)}else{c.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,false)},if route>=11{c.close_reply(Some(original.as_deref_mut().ok_or_else(missing)?),body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)}else{c.close_reply(None,body.saturating_sub(1),&mut effect.nested(Self::child(g)),r,true)})?);
   let mut progress=step.progress();progress.copied_bytes+=1;
   Ok(if matches!(step,RetainedCloneStep::Complete(_))&&self.open().is_none(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn terminal_is_empty(&self)->bool{self.open().is_none()&&self.flight.idle()}
}

