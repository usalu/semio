//! 🧪️ Original-source lifecycle for an array inverse revision.
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::*;
use semio_framework_value_clone_source_testing::{FixtureSourceBirth,FixtureCloseStep};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address,create_array_formula::CreateArrayFormula,XlsxMutation};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::inverse_revision::ArrayInverseRevision;
use std::mem::ManuallyDrop;

#[derive(semio_framework_value::RetireOwned)]
struct Originals { mutation:XlsxMutation, snapshot:XlsxSnapshot }
fn mutation<'a>(root:RetainedCloneRef<'a,Originals>)->RetainedCloneRef<'a,XlsxMutation>{root.project(0,|v|&v.mutation)}
fn snapshot<'a>(root:RetainedCloneRef<'a,Originals>)->RetainedCloneRef<'a,XlsxSnapshot>{root.project(1,|v|&v.snapshot)}
fn fixture(revision:&str)->Originals{
 let snapshot=XlsxSnapshot::default();
 let address=cell_address::XlsxWorksheetAddress{part_path:"xl/worksheets/sheet1.xml".into(),node_path:vec![0],namespace_uri:"http://schemas.openxmlformats.org/spreadsheetml/2006/main".into(),local_name:"sheetData".into(),revision:revision.into()};
 Originals{mutation:XlsxMutation::CreateArrayFormula(CreateArrayFormula{dynamic:false,worksheet:address,first_row:1,first_col:0,last_row:1,last_col:0,formula:"1".into()}),snapshot}
}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Op{Advance,Take,Start,Close,Output}
struct Context<'a>{root:RetainedCloneRef<'a,Originals>,turn:OriginalSourceTurnIdentity,op:Op}
struct Producer{owner:ManuallyDrop<ArrayInverseRevision>,root:(u64,usize,usize,usize),turn:OriginalSourceTurnIdentity,route:Option<(OriginalEffectInvocationIdentity,Op)>,output:ManuallyDrop<Option<String>>,retirement:ManuallyDrop<RetainedCloneClose>}
impl Producer{
 fn terminal(&self)->bool{self.route.is_none()&&self.owner.terminal_is_empty()&&self.output.is_none()&&self.retirement.is_empty()}
 fn dispatch<'r>(&mut self,c:&mut Context<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let invocation=effect.invocation().ok_or_else(||ValueError::invariant("inverse law invocation absent"))?;
  let mode=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive};
  if invocation.mode()!=mode{return Err(ValueError::invariant("inverse law mode changed"))}
  let key=(invocation.identity(),c.op);
  if recover{if self.route!=Some(key){return Err(ValueError::invariant("inverse law route changed"))}}else if self.route.is_some(){return Err(ValueError::invariant("inverse law route occupied"))}
  let mut scope=reply.scope(&mut self.route,key)?;
  let done=match(c.op,recover){
   (Op::Advance,false)=>self.owner.advance_into(mutation(c.root),snapshot(c.root),4096,4096,effect,scope.borrow()?)?,
   (Op::Advance,true)=>self.owner.recover_advance_into(mutation(c.root),snapshot(c.root),4096,4096,effect,scope.borrow()?)?,
   (Op::Take,false)=>{let mut result=None;drop(self.owner.take_into(mutation(c.root),snapshot(c.root),&mut self.output,effect,OriginalEffectReply::borrow(&mut result)?)?);scope.borrow()?.complete(result.ok_or_else(||ValueError::invariant("inverse output reply absent"))?.map_err(Into::into))},
   (Op::Take,true)=>return Err(ValueError::invariant("native inverse output has no pending recovery")),
   (Op::Start,false)=>{let turn=self.owner.begin_close_paid(effect);scope.borrow()?.complete(turn.result.map(RetainedCloneStep::Progress).map_err(Into::into))},
   (Op::Start,true)=>return Err(ValueError::invariant("native inverse close start has no recovery")),
   (Op::Close,false)=>self.owner.close_into(4096,effect,scope.borrow()?)?,
   (Op::Close,true)=>self.owner.recover_close_into(4096,effect,scope.borrow()?)?,
   (Op::Output,false)=>{if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.output,effect);scope.borrow()?.complete(turn.result.map(|s|s.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into))}else{self.retirement.step_into(4096,effect,scope.borrow()?)?}},
   (Op::Output,true)=>self.retirement.recover_step_into(4096,effect,scope.borrow()?)?,
  };drop(done);Ok(scope.forwarded())
 }
}
impl Drop for Producer{fn drop(&mut self){if std::thread::panicking(){return}assert!(self.terminal());unsafe{ManuallyDrop::drop(&mut self.owner);ManuallyDrop::drop(&mut self.output);ManuallyDrop::drop(&mut self.retirement)}}}
impl OriginalEffectProducer for Producer{
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=Context<'a> where 'b:'a;
 fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{if c.root.reference_identity()!=self.root||c.turn!=self.turn{return Err(ValueError::invariant("inverse law Source changed"))}Ok(())}
 fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.turn)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.dispatch(c,e,r,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.dispatch(c,e,r,true)}
}

fn run(cut:Option<usize>){
 let revision="a".repeat(8192);
 let mut source=RetainedCloneSource::<Originals>::from_owner(fixture(&revision));
 let mut foreign=RetainedCloneSource::<Originals>::from_owner(fixture(&revision));
 let identity=source.borrow().reference_identity();
 let mut authority=None;
 source.with_bank(|_,bank|{
  let(poll,_)=bank.run_with_source(RetainedCloneGrant::default(),0,|_,witness|{
   authority=Some(OriginalEffectAuthority::new(Producer{owner:ManuallyDrop::new(ArrayInverseRevision::default()),root:identity,turn:witness.identity(),route:None,output:ManuallyDrop::new(None),retirement:ManuallyDrop::new(Default::default())}));
   RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:0})
  });assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
 }).unwrap();
 let(mut action,mut answer)=(None,None);
 let(mut op,mut turns)=(if cut==Some(0){Op::Start}else{Op::Advance},0usize);
 let(mut denied,mut payload_allocated,mut partial)=(false,false,false);
 for _ in 0..250000{
  let producer=authority.as_ref().unwrap();
  if op==Op::Advance&&producer.inspect(|p|p.owner.ready()){op=Op::Take}
  if op==Op::Close&&producer.inspect(|p|p.owner.terminal_is_empty()){if cut.is_none(){op=Op::Output}else{break}}
  if op==Op::Output&&producer.inspect(Producer::terminal){break}
  let(d,work)=source.with_bank(|root,_|producer.inspect(|p|match op{
   Op::Advance=>(p.owner.demand(mutation(root),snapshot(root),4096,4096).unwrap(),p.owner.work_demand(mutation(root),snapshot(root),4096,4096).unwrap()),
   Op::Take=>(p.owner.take_demand(mutation(root),snapshot(root)).unwrap(),1),
   Op::Start=>(p.owner.begin_close_demand(),p.owner.begin_close_work_demand()),
   Op::Close=>{assert!(!p.owner.requires_original_birth());assert!(!p.owner.requires_original_control());(p.owner.close_demand(4096).unwrap(),p.owner.close_work_demand(4096).unwrap())},
   Op::Output=>{assert!(!p.retirement.requires_original_birth());assert!(!p.retirement.requires_original_control());(p.retirement.next_owner_demands::<String>(p.output.is_some(),&None,4096).unwrap(),p.retirement.next_owner_work::<String>(p.output.is_some(),&None,4096).unwrap())}
  })).unwrap();
  let short=op==Op::Advance&&turns==1&&!denied;
  let mut g=grant(d);if short{g.maximum_items=0}
  let((poll,actual),heap)=source.with_bank(|root,bank|{
   let observed=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run_with_source(g,work,|effect,witness|{
    let before=effect.performed_work();let mut c=Context{root,turn:witness.identity(),op};
    let done=authority.as_mut().unwrap().drive(&mut c,effect,&mut action).unwrap();
    let work=effect.performed_work()-before;
    if done{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}
   }));
   if let(RetainedWorkPoll::Complete(_),_)=&observed.0{
    assert!(action.as_mut().unwrap().transfer_reply(&mut answer).unwrap());authority.as_mut().unwrap().finish(&mut action).unwrap();
    let step=answer.as_ref().unwrap().as_ref().unwrap();
    assert_eq!(observed.1,(step.progress().retained_capacity_bytes,step.progress().released_bytes));
    assert_ne!(bank.take_admitted(),Some(false));bank.post(step.progress(),g,observed.1);
   }observed
  }).unwrap();
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
  if let Some(actual)=actual{assert_eq!(actual,heap.0)}
  let step=answer.take().unwrap().unwrap();
  if short{assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));denied=true;continue}
  match op{
   Op::Advance=>{turns+=1;
    if payload_allocated && step.progress().copied_bytes>=256 && !authority.as_ref().unwrap().inspect(|p|p.owner.ready()){partial=true;}
    if step.progress().retained_capacity_bytes>=revision.len(){payload_allocated=true;}
    if turns==1{let f=foreign.borrow();let a=source.borrow();assert!(authority.as_ref().unwrap().inspect(|p|p.owner.demand(mutation(f),snapshot(a),4096,4096).is_err()));assert!(authority.as_ref().unwrap().inspect(|p|p.owner.demand(mutation(a),snapshot(f),4096,4096).is_err()));}
    if cut==Some(turns) || cut==Some(usize::MAX)&&partial {op=Op::Start}
   },
   Op::Take=>{authority.as_ref().unwrap().inspect(|p|assert_eq!(p.output.as_ref().unwrap(),&revision));op=Op::Start},
   Op::Start=>op=Op::Close,
   _=>{}
  }
 }
 if let Some(cut)=cut{if cut==usize::MAX{assert!(partial)}else{assert_eq!(turns,cut)}}
 if cut.is_none_or(|cut|cut>1){assert!(denied)}
 assert!(authority.as_ref().unwrap().inspect(Producer::terminal));
 source.with_bank(|root,bank|{
  let d=OriginalEffectAuthority::<Producer>::producer_transfer_demand().unwrap();let mut producer=None;
  let((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run_with_source(grant(d),1,|effect,witness|{
   let c=Context{root,turn:witness.identity(),op:Op::Close};
   RetainedWorkPoll::Complete(OriginalEffectAuthority::transfer_producer(&mut authority,&c,&mut producer,effect))
  }));
  let RetainedWorkPoll::Complete(done)=poll else{panic!("producer transfer pending")};
  let progress=done.result.unwrap().unwrap();assert_eq!(bank.take_admitted(),Some(true));bank.post(progress,grant(d),heap);
  let witness=unsafe{RetainedCursorRelease::native(Producer::terminal)};let g=grant(witness.inline_demand());let mut reply=None;
  let((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(g,1,|effect|{
   let before=effect.performed_work();drop(witness.inline_into(&mut producer,effect,OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());
   RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})
  }));assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
  let step=reply.take().unwrap().unwrap();assert_eq!(bank.take_admitted(),Some(true));bank.post(step.progress(),g,heap);
 }).unwrap();
 for owner in [&mut source,&mut foreign]{for _ in 0..250000{if owner.terminal_is_empty(){break}match owner.close_once().unwrap(){FixtureCloseStep::Denied|FixtureCloseStep::Blocked=>panic!("source close refused"),_=>{}}}assert!(owner.terminal_is_empty())}
}
#[test]
fn issued_array_inverse_revision_closes_on_short_foreign_partial_and_complete_work(){
 for cut in [Some(0),Some(1),Some(3),Some(usize::MAX),None]{run(cut)}
}
