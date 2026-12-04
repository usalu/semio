//! 🧪️ The XLSX snapshot projection uses the original source and paid owned-copy cursor.
use semio_framework_value::{OriginalRetirementFailure, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::*;
use semio_framework_value::__private::snapshot_projection::{SnapshotProjection, SnapshotProjectionCursor};
use semio_framework_value_clone_source_testing::{FixtureCloseStep, FixtureSourceBirth};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::mem::ManuallyDrop;
#[derive(Clone,Copy,PartialEq,Eq)]
enum RecordOp { Advance, Take, Start, Close, Output }
fn grant(d:RetirementDemand)->RetainedCloneGrant {
 RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}
}
struct Context<'a>{source:RetainedCloneRef<'a,XlsxSnapshot>,turn:OriginalSourceTurnIdentity,op:RecordOp}
struct Producer{cursor:ManuallyDrop<<XlsxSnapshot as SnapshotProjection>::Projection>,source:(u64,usize,usize,usize),turn:OriginalSourceTurnIdentity,route:Option<(OriginalEffectInvocationIdentity,RecordOp)>,output:ManuallyDrop<Option<XlsxSnapshot>>,output_close:ManuallyDrop<RetainedCloneClose>,}
impl Producer{
 fn terminal(&self)->bool{self.route.is_none()&&self.cursor.terminal_is_empty()&&self.output.is_none()&&self.output_close.is_empty()}
 fn dispatch<'r>(&mut self,c:&mut Context<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{let inv=effect.invocation().ok_or_else(||ValueError::invariant("record law invocation absent"))?;let mode=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive};if inv.mode()!=mode{return Err(ValueError::invariant("record law mode changed"))}let key=(inv.identity(),c.op);if recover{if self.route!=Some(key){return Err(ValueError::invariant("record law route changed"))}}else if self.route.is_some(){return Err(ValueError::invariant("record law route occupied"))}let mut scope=reply.scope(&mut self.route,key)?;let done=match(c.op,recover){(RecordOp::Advance,false)=>self.cursor.advance_into(c.source,4096,4096,effect,scope.borrow()?)?,(RecordOp::Advance,true)=>self.cursor.recover_advance_into(c.source,4096,4096,effect,scope.borrow()?)?,(RecordOp::Take,false)=>{let mut inner=None;drop(self.cursor.take_into(&mut self.output,effect,OriginalEffectReply::borrow(&mut inner)?)?);scope.borrow()?.complete(inner.ok_or_else(||ValueError::invariant("record output reply absent"))?.map_err(Into::into))},(RecordOp::Take,true)=>return Err(ValueError::invariant("native output cannot recover without recorded reply")),(RecordOp::Output,false)=>{if self.output_close.is_empty(){let turn=self.output_close.begin_granted(&mut self.output,effect);scope.borrow()?.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into))}else{self.output_close.step_into(4096,effect,scope.borrow()?)?}},(RecordOp::Output,true)=>self.output_close.recover_step_into(4096,effect,scope.borrow()?)?,(RecordOp::Start,false)=>self.cursor.begin_close_into(effect,scope.borrow()?)?,(RecordOp::Start,true)=>self.cursor.recover_begin_close_into(effect,scope.borrow()?)?,(RecordOp::Close,false)=>self.cursor.close_into(4096,effect,scope.borrow()?)?,(RecordOp::Close,true)=>self.cursor.recover_close_into(4096,effect,scope.borrow()?)?};drop(done);Ok(scope.forwarded())}
}
impl Drop for Producer{fn drop(&mut self){if std::thread::panicking(){return}assert!(self.terminal());unsafe{ManuallyDrop::drop(&mut self.cursor);ManuallyDrop::drop(&mut self.output);ManuallyDrop::drop(&mut self.output_close)}}}
impl OriginalEffectProducer for Producer{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=Context<'a> where 'b:'a;
 fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{if c.source.reference_identity()!=self.source||c.turn!=self.turn{return Err(ValueError::invariant("record law Source changed"))}Ok(())}
 fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.turn)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.dispatch(c,e,r,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.dispatch(c,e,r,true)}
}


#[test]
fn actual_xlsx_projection_preserves_authored_snapshot_and_closes_at_each_cut() {
 for cut in [None, Some(0), Some(1), Some(3), Some(12), Some(50)] {
  let mut value=XlsxSnapshot::default();
  value.opc.comment="source comment".into();
  value.opc.set_part("custom/payload.bin","application/octet-stream",vec![0,255,1,128]);
  value.opc.set_part("custom/second.bin","application/octet-stream",vec![13,10,0]);
  value.xml_parts[0].document.prolog.push(semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Comment { text: "kept <&>".into() });
  let expected=value.clone();
  let original_xml=value.xml_parts.iter().map(|p|p.document.clone()).collect::<Vec<_>>();
  let mut source=RetainedCloneSource::<XlsxSnapshot>::from_owner(value);
  let identity=source.borrow().reference_identity();
  let original_ptr=source.borrow().get().xml_parts.as_ptr();
  let mut authority=None;
  source.with_bank(|_,bank|{
   let(poll,_)=bank.run_with_source(RetainedCloneGrant::default(),0,|_,witness|{
    authority=Some(OriginalEffectAuthority::new(Producer{
     cursor:ManuallyDrop::new(XlsxSnapshot::projection_seed()),source:identity,turn:witness.identity(),
     route:None,output:ManuallyDrop::new(None),output_close:ManuallyDrop::new(Default::default()),
    }));
    RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:0})
   });
   assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
  }).unwrap();
  let(mut action,mut answer)=(None,None);
  let(mut op,mut advances)=(if cut==Some(0){RecordOp::Start}else{RecordOp::Advance},0usize);
  for _ in 0..250000 {
   let p=authority.as_ref().unwrap();
   if op==RecordOp::Advance && p.inspect(|p|p.cursor.ready()){op=RecordOp::Take;}
   if op==RecordOp::Close && p.inspect(|p|p.cursor.terminal_is_empty()) {if cut.is_none(){op=RecordOp::Output}else{break}}
   if op==RecordOp::Output && p.inspect(Producer::terminal){break}
   let(d,work)=source.with_bank(|original,_|p.inspect(|p|match op {
    RecordOp::Advance=>(p.cursor.demands(original,4096,4096).unwrap(),p.cursor.advance_work_demand(original,4096,4096).unwrap()),
    RecordOp::Take=>(p.cursor.take_demand().unwrap(),p.cursor.take_work_demand().unwrap()),
    RecordOp::Start=>(p.cursor.begin_close_demand().unwrap(),p.cursor.begin_close_work_demand().unwrap()),
    RecordOp::Close=>{assert!(!p.cursor.requires_original_birth());assert!(!p.cursor.requires_original_control());(p.cursor.close_demands(4096).unwrap(),p.cursor.close_work_demand(4096).unwrap())},
    RecordOp::Output=>{assert!(!p.output_close.requires_original_birth());assert!(!p.output_close.requires_original_control());(p.output_close.next_owner_demands::<XlsxSnapshot>(p.output.is_some(),&None,4096).unwrap(),p.output_close.next_owner_work::<XlsxSnapshot>(p.output.is_some(),&None,4096).unwrap())}
   })).unwrap();
   let g=grant(d);
   let((poll,actual),heap)=source.with_bank(|original,bank|{
    let observed=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run_with_source(g,work,|effect,witness|{
     let before=effect.performed_work();
     let mut c=Context{source:original,turn:witness.identity(),op};
     let done=authority.as_mut().unwrap().drive(&mut c,effect,&mut action).unwrap();
     let work=effect.performed_work()-before;
     if done{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}
    }));
    if let(RetainedWorkPoll::Complete(_),_)=&observed.0{
     assert!(action.as_mut().unwrap().transfer_reply(&mut answer).unwrap());
     authority.as_mut().unwrap().finish(&mut action).unwrap();
     let step=answer.as_ref().unwrap().as_ref().unwrap();
     assert_eq!(observed.1,(step.progress().retained_capacity_bytes,step.progress().released_bytes));
     assert_ne!(bank.take_admitted(),Some(false));bank.post(step.progress(),g,observed.1);
    }
    observed
   }).unwrap();
   assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
   if let Some(actual)=actual{assert_eq!(actual,heap.0)}
   answer.take().unwrap().unwrap();
   assert_eq!(source.borrow().get().xml_parts.as_ptr(),original_ptr);
   match op {
    RecordOp::Advance=>{advances+=1;if cut==Some(advances){op=RecordOp::Start}},
    RecordOp::Take=>{
     authority.as_ref().unwrap().inspect(|p|{
      let copied=p.output.as_ref().unwrap();
      assert_eq!(copied,&expected);
      assert_eq!(copied.xml_parts.iter().map(|p|&p.document).collect::<Vec<_>>(),original_xml.iter().collect::<Vec<_>>());
      assert_ne!(copied.xml_parts.as_ptr(),original_ptr);
     });
     op=RecordOp::Start;
    },
    RecordOp::Start=>op=RecordOp::Close,
    _=>{}
   }
  }
  if let Some(cut)=cut{assert_eq!(advances,cut)}
  assert!(authority.as_ref().unwrap().inspect(Producer::terminal));
  source.with_bank(|original,bank|{
   let d=OriginalEffectAuthority::<Producer>::producer_transfer_demand().unwrap();
   let mut producer=None;
   let((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run_with_source(grant(d),1,|effect,witness|{
    let c=Context{source:original,turn:witness.identity(),op:RecordOp::Close};
    RetainedWorkPoll::Complete(OriginalEffectAuthority::transfer_producer(&mut authority,&c,&mut producer,effect))
   }));
   let RetainedWorkPoll::Complete(done)=poll else{panic!("producer transfer pending")};
   let progress=done.result.unwrap().unwrap();assert_eq!(bank.take_admitted(),Some(true));bank.post(progress,grant(d),heap);
   let witness=unsafe{RetainedCursorRelease::native(Producer::terminal)};
   let g=grant(witness.inline_demand());let mut reply=None;
   let((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(g,1,|effect|{
    let before=effect.performed_work();drop(witness.inline_into(&mut producer,effect,OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());
    RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})
   }));
   assert!(matches!(poll,RetainedWorkPoll::Complete(_)));
   let step=reply.take().unwrap().unwrap();assert_eq!(bank.take_admitted(),Some(true));bank.post(step.progress(),g,heap);
  }).unwrap();
  for _ in 0..250000{if source.terminal_is_empty(){break}match source.close_once().unwrap(){FixtureCloseStep::Denied|FixtureCloseStep::Blocked=>panic!("source close refused"),_=>{}}}
  assert!(source.terminal_is_empty());
 }
}
