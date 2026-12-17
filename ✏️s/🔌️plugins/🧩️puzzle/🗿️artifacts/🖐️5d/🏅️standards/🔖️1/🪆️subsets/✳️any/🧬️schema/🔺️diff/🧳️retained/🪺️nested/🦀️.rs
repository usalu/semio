/// 🪆️ Names the nested single-row patch field of a sparse patch: its row and patch, a projection key distinct among the nests of one host, and how to reach them from the host patch and the host row.
pub trait RetainedNestedRow<R,P>:Send+'static{
 type Row:Send+Sync+'static;
 type Patch:RetainedRowPatch<Self::Row>+RetainedDiffFragment<Self::Row>;
 const KEY:usize;
 fn patch(patch:&P)->Option<&Self::Patch>;
 fn row(row:&R)->&Self::Row;
 fn row_mut(row:&mut R)->&mut Self::Row;
}
fn nest_quote()->RetirementDemand{RetirementDemand{copy_bytes:6*size_of::<usize>(),depth:1,..Default::default()}}
fn nest_poll()->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}

/// 🪆️ The funded child a row patch hosts for its nested single-row patch: nothing to scan, then the patch owner on the lent row (preflighted once, then committed), closed before the host's patch.
pub struct RowNest<R,P,A:RetainedNestedRow<R,P>>{child:Option<RetainedPatchDiffApply<A::Row,A::Patch>>,prepared:bool,closing:bool,marker:PhantomData<fn()->(R,P)>}
impl<R,P,A:RetainedNestedRow<R,P>> Default for RowNest<R,P,A>{fn default()->Self{Self{child:None,prepared:false,closing:false,marker:PhantomData}}}
impl<R,P,A:RetainedNestedRow<R,P>> RowNest<R,P,A>{
 fn settle(&mut self){if self.child.as_ref().is_some_and(|child|child.terminal_is_empty()){self.child=None;self.closing=false;self.prepared=false}}
}
impl<R:Send+Sync+'static,P:Send+Sync+'static,A:RetainedNestedRow<R,P>> RetainedPatchNest<R,P> for RowNest<R,P,A>{
 const NESTED:bool=true;
 fn present(patch:&P)->bool{A::patch(patch).is_some()}
 fn scan(&mut self,_:&P,_:&R)->RetainedNestScan{RetainedNestScan::Ready}
 fn reset_scan(&mut self){}
 fn refuse_demand(&self,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,R>,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError>{Err(invalid())}
 fn refuse_turn(&mut self,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,R>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{RetainedWorkOutcome{result:Err(invalid().into()),work:0}}
 fn take_messages(&mut self)->Vec<MutationMessage>{Vec::new()}
 fn commit_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&R,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
  let Some(child)=self.child.as_ref()else{return Ok((nest_quote(),1))};
  let d=patch.project(A::KEY,|p:&P|A::patch(p).expect("a present nested patch"));let s=row.project(A::KEY,|r:&R|A::row(r));
  if !self.prepared{return Ok((child.preflight_demand(d,s,s,body,max)?,child.preflight_work_demand(d,s,s,body,max)?))}
  Ok((child.commit_demand(d,s,A::row(post),body)?,child.commit_work_demand(d,s,A::row(post),body)?))
 }
 fn commit_reply<'r>(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&mut R,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let d=patch.project(A::KEY,|p:&P|A::patch(p).expect("a present nested patch"));let s=row.project(A::KEY,|r:&R|A::row(r));
  if self.child.is_none(){
   if recover||!effect.performed(1)?{return Err(invalid())}
   self.child=Some(<RetainedPatchDiffApply<A::Row,A::Patch> as RetainedDiffApply<A::Row,A::Patch>>::new());self.prepared=false;
   return Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:nest_quote().copy_bytes,..Default::default()}))))
  }
  let child=self.child.as_mut().ok_or_else(invalid)?;
  if !self.prepared{
   if recover{return Err(invalid())}
   let mut accept=|_:NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<20,&mut accept);let mut work:u128=0;
   let turn=native_child(effect,&mut work,|e,r|child.preflight_reply(d,s,s,body,max,e,&mut receiving,r,false))?;
   let step=match turn{Ok(RetainedDiffPreflightAdvance::Progress(progress))=>Ok(RetainedCloneStep::Progress(progress)),Ok(RetainedDiffPreflightAdvance::Ready(progress,true))=>{self.prepared=true;Ok(RetainedCloneStep::Progress(progress))}Ok(RetainedDiffPreflightAdvance::Ready(..))=>Err(invalid().into()),Err(error)=>Err(error)};
   return Ok(reply.complete(step))
  }
  let post=A::row_mut(post);
  match loan{Some(loan)=>child.commit_original_reply(d,s,post,loan,body,max,effect,capability,reply,recover),None=>child.commit_reply(d,s,post,body,max,effect,capability,reply,recover)}
 }
 fn commit_requires_original_birth(&self)->bool{self.prepared&&self.child.as_ref().is_some_and(|child|child.commit_requires_original_birth())}
 fn commit_requires_original_control(&self)->bool{self.prepared&&self.child.as_ref().is_some_and(|child|child.commit_requires_original_control())}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.child.as_mut(){Some(child)=>child.commit_original_birth_step(original,grant),None=>nest_poll()}}
 fn begin_close(&mut self){self.closing=true;if let Some(child)=self.child.as_mut(){child.begin_close()}self.settle()}
 fn close_started(&self)->bool{self.closing}
 fn release_if_closed(&mut self){self.settle()}
 fn close_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{let child=self.child.as_ref().ok_or_else(invalid)?;Ok((child.close_demand(body)?,child.close_work_demand(body)?))}
 fn close_reply<'r>(&mut self,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let child=self.child.as_mut().ok_or_else(invalid)?;
  let done=child.close_reply(loan,body,effect,reply,recover);
  self.settle();done
 }
 fn requires_original_birth(&self)->bool{self.child.as_ref().is_some_and(|child|child.requires_original_birth())}
 fn requires_original_control(&self)->bool{self.child.as_ref().is_some_and(|child|child.requires_original_control())}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.child.as_mut(){Some(child)=>child.close_original_birth_step(original,grant),None=>nest_poll()}}
 fn terminal_is_empty(&self)->bool{self.child.is_none()}
}

/// 🔗️ Two nests of one host patch run one after the other: both scan before any write, the first commits before the second, and the second closes before the first.
pub struct NestPair<R,P,A,B>{first:A,second:B,flight:Flight,scanned:bool,present:(bool,bool),refused:Option<bool>,done:bool,closing:bool,marker:PhantomData<fn()->(R,P)>}
impl<R,P,A:Default,B:Default> Default for NestPair<R,P,A,B>{fn default()->Self{Self{first:A::default(),second:B::default(),flight:Default::default(),scanned:false,present:(false,false),refused:None,done:false,closing:false,marker:PhantomData}}}
impl<R:Send+Sync+'static,P:Send+Sync+'static,A:RetainedPatchNest<R,P>,B:RetainedPatchNest<R,P>> NestPair<R,P,A,B>{
 fn on_first(&self)->bool{self.present.0&&!self.done}
 fn closing_second(&self)->bool{!self.second.terminal_is_empty()}
 fn rearm(&mut self){self.scanned=false;self.present=(false,false);self.refused=None;self.done=false;self.closing=false}
}
impl<R:Send+Sync+'static,P:Send+Sync+'static,A:RetainedPatchNest<R,P>,B:RetainedPatchNest<R,P>> RetainedPatchNest<R,P> for NestPair<R,P,A,B>{
 const NESTED:bool=true;
 fn present(patch:&P)->bool{<A as RetainedPatchNest<R,P>>::present(patch)||<B as RetainedPatchNest<R,P>>::present(patch)}
 fn scan(&mut self,patch:&P,row:&R)->RetainedNestScan{
  if !self.scanned{
   self.present=(<A as RetainedPatchNest<R,P>>::present(patch),<B as RetainedPatchNest<R,P>>::present(patch));
   return match self.first.scan(patch,row){RetainedNestScan::Ready=>{self.first.reset_scan();self.scanned=true;RetainedNestScan::Go}RetainedNestScan::Refuse(code,message)=>{self.refused=Some(false);RetainedNestScan::Refuse(code,message)}other=>other}
  }
  match self.second.scan(patch,row){RetainedNestScan::Refuse(code,message)=>{self.refused=Some(true);RetainedNestScan::Refuse(code,message)}other=>other}
 }
 fn reset_scan(&mut self){self.first.reset_scan();self.second.reset_scan();self.scanned=false}
 fn refuse_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{match self.refused{Some(false)=>self.first.refuse_demand(patch,row,body,max),Some(true)=>self.second.refuse_demand(patch,row,body,max),None=>Err(invalid())}}
 fn refuse_turn(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{match self.refused{Some(false)=>self.first.refuse_turn(patch,row,body,max,effect),Some(true)=>self.second.refuse_turn(patch,row,body,max,effect),None=>RetainedWorkOutcome{result:Err(invalid().into()),work:0}}}
 fn take_messages(&mut self)->Vec<MutationMessage>{match self.refused{Some(false)=>self.first.take_messages(),Some(true)=>self.second.take_messages(),None=>Vec::new()}}
 fn commit_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&R,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{if self.on_first(){self.first.commit_demand(patch,row,post,body,max)}else{self.second.commit_demand(patch,row,post,body,max)}}
 fn commit_reply<'r>(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&mut R,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    (if self.on_first(){1}else{3})+u8::from(loan.is_some())
   };
   let first=if matches!(route,2|4){loan.as_deref_mut()}else{None};let missing=||invalid();
   let step=retained_routed!(self.flight,effect,recover,route,body,max,first,work,|r| match route{
     1=>self.first.commit_reply(patch,row,post,None,body,max,effect,capability,r,false),
     2=>self.first.commit_reply(patch,row,post,Some(loan.as_deref_mut().ok_or_else(missing)?),body,max,effect,capability,r,false),
     3=>self.second.commit_reply(patch,row,post,None,body,max,effect,capability,r,false),
     _=>self.second.commit_reply(patch,row,post,Some(loan.as_deref_mut().ok_or_else(missing)?),body,max,effect,capability,r,false)},
    match route{
     1=>self.first.commit_reply(patch,row,post,None,body,max,effect,capability,r,true),
     2=>self.first.commit_reply(patch,row,post,Some(loan.as_deref_mut().ok_or_else(missing)?),body,max,effect,capability,r,true),
     3=>self.second.commit_reply(patch,row,post,None,body,max,effect,capability,r,true),
     _=>self.second.commit_reply(patch,row,post,Some(loan.as_deref_mut().ok_or_else(missing)?),body,max,effect,capability,r,true)})?;
   if route<=2&&matches!(step,RetainedCloneStep::Complete(_)){self.done=true;return Ok(if self.present.1{RetainedCloneStep::Progress(step.progress())}else{step})}
   Ok(step)
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn commit_requires_original_birth(&self)->bool{if self.on_first(){self.first.commit_requires_original_birth()}else{self.second.commit_requires_original_birth()}}
 fn commit_requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if self.on_first(){self.first.commit_requires_original_control()}else{self.second.commit_requires_original_control()}}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if self.on_first(){self.first.commit_original_birth_step(original,grant)}else{self.second.commit_original_birth_step(original,grant)}}
 fn begin_close(&mut self){self.closing=true;self.first.begin_close();self.second.begin_close()}
 fn close_started(&self)->bool{self.closing}
 fn release_if_closed(&mut self){self.first.release_if_closed();self.second.release_if_closed()}
 fn close_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{if self.closing_second(){self.second.close_demand(body)}else{self.first.close_demand(body)}}
 fn close_reply<'r>(&mut self,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route:u8=if recover{self.flight.route().ok_or_else(invalid)?}else{
    if !self.flight.idle(){return Err(invalid().into())}
    (if self.closing_second(){3}else{1})+u8::from(loan.is_some())
   };
   let first=if matches!(route,2|4){loan.as_deref_mut()}else{None};let missing=||invalid();
   let step=retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| match route{
     1=>self.first.close_reply(None,body,effect,r,false),
     2=>self.first.close_reply(Some(loan.as_deref_mut().ok_or_else(missing)?),body,effect,r,false),
     3=>self.second.close_reply(None,body,effect,r,false),
     _=>self.second.close_reply(Some(loan.as_deref_mut().ok_or_else(missing)?),body,effect,r,false)},
    match route{
     1=>self.first.close_reply(None,body,effect,r,true),
     2=>self.first.close_reply(Some(loan.as_deref_mut().ok_or_else(missing)?),body,effect,r,true),
     3=>self.second.close_reply(None,body,effect,r,true),
     _=>self.second.close_reply(Some(loan.as_deref_mut().ok_or_else(missing)?),body,effect,r,true)})?;
   let emptied=self.first.terminal_is_empty()&&self.second.terminal_is_empty();
   if emptied{self.rearm()}
   Ok(if emptied&&matches!(step,RetainedCloneStep::Complete(_)){step}else{RetainedCloneStep::Progress(step.progress())})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}if self.closing_second(){self.second.requires_original_birth()}else{self.first.requires_original_birth()}}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if self.closing_second(){self.second.requires_original_control()}else{self.first.requires_original_control()}}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if self.closing_second(){self.second.close_original_birth_step(original,grant)}else{self.first.close_original_birth_step(original,grant)}}
 fn terminal_is_empty(&self)->bool{self.first.terminal_is_empty()&&self.second.terminal_is_empty()&&self.flight.idle()}
}

macro_rules! nested_row{($(#[$doc:meta])* $name:ident,$host:ty,$host_patch:ty,$field:ident,$key:literal,$row:ty,$patch:ty)=>{
$(#[$doc])*
pub struct $name;
impl RetainedNestedRow<$host,$host_patch> for $name{
 type Row=$row;type Patch=$patch;const KEY:usize=$key;
 fn patch(patch:&$host_patch)->Option<&$patch>{patch.$field.as_ref()}
 fn row(row:&$host)->&$row{&row.$field}
 fn row_mut(row:&mut $host)->&mut $row{&mut row.$field}
}
}}
nested_row!(#[doc="🔵️ The part patch's nested 2d presentation patch."] PartPart2d,Puzzle5dPart,Puzzle5dPartPatch,part_2d,2,Puzzle5dPart2d,Puzzle5dPart2dPatch);
nested_row!(#[doc="🧊️ The part patch's nested 3d placement patch."] PartPart3d,Puzzle5dPart,Puzzle5dPartPatch,part_3d,3,Puzzle5dPart3d,Puzzle5dPart3dPatch);
nested_row!(#[doc="🔵️ The grip patch's nested 2d patch."] GripGrip2d,Puzzle5dGrip,Puzzle5dGripPatch,grip_2d,2,Puzzle5dGrip2d,Puzzle5dGrip2dPatch);
nested_row!(#[doc="🧊️ The grip patch's nested 3d patch."] GripGrip3d,Puzzle5dGrip,Puzzle5dGripPatch,grip_3d,3,Puzzle5dGrip3d,Puzzle5dGrip3dPatch);
/// 🪢️ The part patch's nested grips list delta.
pub struct PartGrips;
impl RetainedNestedList<Puzzle5dPart,Puzzle5dPartPatch> for PartGrips{
 type Row=Puzzle5dGrip;type Store=Vec<Puzzle5dGrip>;type Delta=Puzzle5dGripsDelta;
 fn delta(patch:&Puzzle5dPartPatch)->Option<&Puzzle5dGripsDelta>{patch.grips.as_ref()}
 fn rows(row:&Puzzle5dPart)->&Vec<Puzzle5dGrip>{&row.grips}
 fn rows_mut(row:&mut Puzzle5dPart)->&mut Vec<Puzzle5dGrip>{&mut row.grips}
}
/// 🧱️ A part patch hosts its 2d patch, then its 3d patch, then its grips delta.
pub type PartNest=NestPair<Puzzle5dPart,Puzzle5dPartPatch,RowNest<Puzzle5dPart,Puzzle5dPartPatch,PartPart2d>,NestPair<Puzzle5dPart,Puzzle5dPartPatch,RowNest<Puzzle5dPart,Puzzle5dPartPatch,PartPart3d>,ListNest<Puzzle5dPart,Puzzle5dPartPatch,PartGrips>>>;
/// 🔌️ A grip patch hosts its 2d patch, then its 3d patch.
pub type GripNest=NestPair<Puzzle5dGrip,Puzzle5dGripPatch,RowNest<Puzzle5dGrip,Puzzle5dGripPatch,GripGrip2d>,RowNest<Puzzle5dGrip,Puzzle5dGripPatch,GripGrip3d>>;
