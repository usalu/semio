//! 🧪️ The laws every shared typed root obeys when it projects: exact heap receipts at every step, a deep unique result with empty caches, the source untouched, cancellation to empty at every cut and no progress on a grant one short. Mounted by each instantiating test with `retained_clone`, `projection`, `allocator` and `fixture` in scope.
use super::{allocator,fixture::{self,FixtureSourceBirth},projection::{SnapshotProjection,SnapshotProjectionCursor},retained_clone::*};
use std::fmt::Debug;
use std::mem::ManuallyDrop;
use std::sync::Arc;

/// 🧪️ What a root contributes to the laws: a populated source, the shared handle and its cache state.
pub trait RootLaw:SharedTypedRoot+SnapshotProjection<Output=Self> where Self::Typed:PartialEq+Debug{
 /// 🌱️ A fresh source with a typed record and every cache filled.
 fn populated()->Self;
 fn shared(&self)->&Arc<Self::Typed>;
 fn caches_empty(&self)->bool;
 fn caches_filled(&self)->bool;
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Op{Advance,Take,Start,Close,Output}
struct Context<'a,W:RootLaw> where W::Typed:PartialEq+Debug{source:RetainedCloneRef<'a,W>,turn:OriginalSourceTurnIdentity,op:Op}
struct Producer<W:RootLaw> where W::Typed:PartialEq+Debug{cursor:ManuallyDrop<W::Projection>,source:(u64,usize,usize,usize),turn:OriginalSourceTurnIdentity,route:Option<(OriginalEffectInvocationIdentity,Op)>,output:ManuallyDrop<Option<W>>,output_close:ManuallyDrop<RetainedCloneClose>}
impl<W:RootLaw> Producer<W> where W::Typed:PartialEq+Debug{
 fn terminal(&self)->bool{self.route.is_none()&&self.cursor.terminal_is_empty()&&self.output.is_none()&&self.output_close.is_empty()}
 fn dispatch<'r>(&mut self,c:&mut Context<'_,W>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let inv=effect.invocation().ok_or_else(||ValueError::invariant("shared root law invocation absent"))?;
  let mode=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive};
  if inv.mode()!=mode{return Err(ValueError::invariant("shared root law mode changed"))}
  let key=(inv.identity(),c.op);
  if recover{if self.route!=Some(key){return Err(ValueError::invariant("shared root law route changed"))}}else if self.route.is_some(){return Err(ValueError::invariant("shared root law route occupied"))}
  let mut scope=reply.scope(&mut self.route,key)?;
  let done=match(c.op,recover){
   (Op::Advance,false)=>self.cursor.advance_into(c.source,4096,4096,effect,scope.borrow()?)?,
   (Op::Advance,true)=>self.cursor.recover_advance_into(c.source,4096,4096,effect,scope.borrow()?)?,
   (Op::Take,false)=>{let mut inner=None;drop(self.cursor.take_into(&mut self.output,effect,OriginalEffectReply::borrow(&mut inner)?)?);scope.borrow()?.complete(inner.ok_or_else(||ValueError::invariant("shared root output reply absent"))?.map_err(Into::into))},
   (Op::Take,true)=>return Err(ValueError::invariant("native output cannot recover without recorded reply")),
   (Op::Output,false)=>{if self.output_close.is_empty(){let turn=self.output_close.begin_granted(&mut self.output,effect);scope.borrow()?.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into))}else{self.output_close.step_into(4096,effect,scope.borrow()?)?}},
   (Op::Output,true)=>self.output_close.recover_step_into(4096,effect,scope.borrow()?)?,
   (Op::Start,false)=>self.cursor.begin_close_into(effect,scope.borrow()?)?,
   (Op::Start,true)=>self.cursor.recover_begin_close_into(effect,scope.borrow()?)?,
   (Op::Close,false)=>self.cursor.close_into(4096,effect,scope.borrow()?)?,
   (Op::Close,true)=>self.cursor.recover_close_into(4096,effect,scope.borrow()?)?
  };
  drop(done);Ok(scope.forwarded())
 }
}
impl<W:RootLaw> Drop for Producer<W> where W::Typed:PartialEq+Debug{fn drop(&mut self){if std::thread::panicking(){return}assert!(self.terminal());unsafe{ManuallyDrop::drop(&mut self.cursor);ManuallyDrop::drop(&mut self.output);ManuallyDrop::drop(&mut self.output_close)}}}
impl<W:RootLaw> OriginalEffectProducer for Producer<W> where W::Typed:PartialEq+Debug{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=Context<'a,W> where 'b:'a;
 fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{if c.source.reference_identity()!=self.source||c.turn!=self.turn{return Err(ValueError::invariant("shared root law Source changed"))}Ok(())}
 fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.turn)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.dispatch(c,e,r,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.dispatch(c,e,r,true)}
}
fn grant_of(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn short_grants(d:RetirementDemand)->Vec<RetainedCloneGrant>{
 let full=grant_of(d);let mut grants=Vec::new();
 for dimension in 0..4{let mut grant=full;let field=match dimension{0=>&mut grant.maximum_copy_bytes,1=>&mut grant.maximum_capacity_bytes,2=>&mut grant.maximum_release_bytes,_=>&mut grant.maximum_depth};if *field>0{*field-=1;grants.push(grant)}}
 grants
}

macro_rules! attempt{($source:expr,$authority:expr,$action:expr,$answer:expr,$op:expr,$grant:expr,$work:expr)=>{{
 let(grant,work,op)=($grant,$work,$op);
 $source.with_bank(|original,bank|{
  let observed=allocator::observe_retirement_allocations(||bank.run_with_source(grant,work,|effect,witness|{
   let before=effect.performed_work();
   let mut context=Context{source:original,turn:witness.identity(),op};
   let done=$authority.as_mut().unwrap().drive(&mut context,effect,&mut $action).unwrap();
   let work=effect.performed_work()-before;
   if done{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}
  }));
  let mut step=None;
  if let(RetainedWorkPoll::Complete(_),_)=&observed.0{
   assert!($action.as_mut().unwrap().transfer_reply(&mut $answer).unwrap());
   $authority.as_mut().unwrap().finish(&mut $action).unwrap();
   let done=$answer.take().unwrap().unwrap();
   assert_eq!(observed.1,(done.progress().retained_capacity_bytes,done.progress().released_bytes),"{op:?} {:?} {grant:?}",done.progress());
   assert_ne!(bank.take_admitted(),Some(false));
   bank.post(done.progress(),grant,observed.1);
   step=Some(done);
  }
  (observed.0,step)
 }).unwrap()
}}}

/// 🧪️ Drives one root through `cut` advances (or to completion), cancels or publishes, and checks every law on the way.
pub fn run<W:RootLaw>(cut:Option<usize>,publish:bool) where W::Typed:PartialEq+Debug{
 let expected=W::populated();
 let mut source=RetainedCloneSource::<W>::from_owner(W::populated());
 let id=source.borrow().reference_identity();
 let holder=Arc::clone(source.borrow().get().shared());
 let typed_pointer=Arc::as_ptr(&holder);
 let mut authority=None;
 source.with_bank(|_,bank|{let(poll,_)=bank.run_with_source(RetainedCloneGrant::default(),0,|_,witness|{authority=Some(OriginalEffectAuthority::new(Producer::<W>{cursor:ManuallyDrop::new(<W as SnapshotProjection>::projection_seed()),source:id,turn:witness.identity(),route:None,output:ManuallyDrop::new(None),output_close:ManuallyDrop::new(Default::default())}));RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:0})});assert!(matches!(poll,RetainedWorkPoll::Complete(_)))}).unwrap();
 let(mut action,mut answer)=(None,None);
 if cut==Some(1){
  let((poll,actual),step)=attempt!(source,authority,action,answer,Op::Advance,RetainedCloneGrant::default(),1);
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));assert_eq!(actual,None);assert_eq!(step.unwrap().progress(),RetainedCloneProgress::default());
 }
 let(mut op,mut ready,mut advances,mut shorts)=(Op::Advance,false,0,0);
 for _ in 0..200000{
  let p=authority.as_ref().unwrap();
  if op==Op::Advance&&p.inspect(|p|p.cursor.ready()){ready=true;op=if publish{Op::Take}else{Op::Start}}
  if op==Op::Close&&p.inspect(|p|p.cursor.terminal_is_empty()){if publish{op=Op::Output}else{break}}
  if op==Op::Output&&p.inspect(Producer::<W>::terminal){break}
  let(d,work)=source.with_bank(|original,_|p.inspect(|p|match op{
   Op::Advance=>(p.cursor.demands(original,4096,4096).unwrap(),p.cursor.advance_work_demand(original,4096,4096).unwrap()),
   Op::Take=>(p.cursor.take_demand().unwrap(),p.cursor.take_work_demand().unwrap()),
   Op::Output=>{assert!(!p.output_close.requires_original_birth());assert!(!p.output_close.requires_original_control());(p.output_close.next_owner_demands::<W>(p.output.is_some(),&None,4096).unwrap(),p.output_close.next_owner_work::<W>(p.output.is_some(),&None,4096).unwrap())},
   Op::Start=>(p.cursor.begin_close_demand().unwrap(),p.cursor.begin_close_work_demand().unwrap()),
   Op::Close=>{assert!(!p.cursor.requires_original_birth());assert!(!p.cursor.requires_original_control());(p.cursor.close_demands(4096).unwrap(),p.cursor.close_work_demand(4096).unwrap())}
  })).unwrap();
  if matches!(op,Op::Advance|Op::Take){for grant in short_grants(d){
   let((poll,actual),step)=attempt!(source,authority,action,answer,op,grant,work);
   assert!(matches!(poll,RetainedWorkPoll::Complete(_)));assert_eq!(actual,None);assert_eq!(step.unwrap().progress(),RetainedCloneProgress::default());shorts+=1;
  }}
  let((poll,_),_)=attempt!(source,authority,action,answer,op,grant_of(d),work);
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
  assert_eq!(Arc::as_ptr(source.borrow().get().shared()),typed_pointer);
  if op==Op::Advance{advances+=1;if cut==Some(advances){op=Op::Start}}
  else if op==Op::Take{
   assert!(authority.as_ref().unwrap().inspect(|p|{let out=p.output.as_ref().unwrap();let shared=out.shared();out.typed()==expected.typed()&&Arc::strong_count(shared)==1&&Arc::weak_count(shared)==0&&!Arc::ptr_eq(shared,&holder)&&out.caches_empty()}));
   op=Op::Start
  }
  else if op==Op::Start{op=Op::Close}
 }
 if cut.is_none(){assert!(ready)}else{assert_eq!(Some(advances),cut)}
 assert!(shorts>0,"a grant one short is refused at least once");
 assert!(authority.as_ref().unwrap().inspect(Producer::<W>::terminal));
 assert_eq!(Arc::strong_count(&holder),2);
 assert!(source.borrow().get().typed()==expected.typed()&&source.borrow().get().caches_filled());
 source.with_bank(|original,bank|{
  let grant=grant_of(OriginalEffectAuthority::<Producer<W>>::producer_transfer_demand().unwrap());let mut producer=None;
  let((poll,_),heap)=allocator::observe_retirement_allocations(||bank.run_with_source(grant,1,|effect,witness|{let c=Context{source:original,turn:witness.identity(),op:Op::Close};RetainedWorkPoll::Complete(OriginalEffectAuthority::transfer_producer(&mut authority,&c,&mut producer,effect))}));
  let RetainedWorkPoll::Complete(done)=poll else{panic!("shared root producer transfer pending")};
  let progress=done.result.unwrap().unwrap();assert_eq!(bank.take_admitted(),Some(true));bank.post(progress,grant,heap);
  let witness=unsafe{RetainedCursorRelease::native(Producer::<W>::terminal)};let grant=grant_of(witness.inline_demand());let mut reply=None;
  let((poll,_),heap)=allocator::observe_retirement_allocations(||bank.run(grant,1,|effect|{let before=effect.performed_work();drop(witness.inline_into(&mut producer,effect,OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));let step=reply.take().unwrap().unwrap();assert_eq!(bank.take_admitted(),Some(true));bank.post(step.progress(),grant,heap)
 }).unwrap();
 drop(holder);
 for _ in 0..10000{if source.terminal_is_empty(){break}match source.close_once().unwrap(){fixture::FixtureCloseStep::Denied|fixture::FixtureCloseStep::Blocked=>panic!("shared root source close refused"),_=>{}}}
 assert!(source.terminal_is_empty());
}
