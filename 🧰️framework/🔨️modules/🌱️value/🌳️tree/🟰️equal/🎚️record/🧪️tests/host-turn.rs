//! 🧪 Record field equality follows settled host turns and keeps pending recovery bound.
use semio_framework_value_equality::retained_equality::{RetainedEquality,RetainedEqualityBirth,RetainedEqualityStep,record::{RetainedRecordBirthProducer,RetainedRecordFieldBirth}};
use semio_framework_value_retained_clone::*;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};

struct Birth;
unsafe impl RetainedEqualityBirth for Birth {
    type Output = <u64 as RetainedEquality>::Equality;
    fn work()->Result<u64,ValueError>{Ok(<u64 as RetainedEquality>::CURSOR_BIRTH_WORK)}
    fn birth()->Self::Output{u64::equality_cursor()}
}
#[derive(Clone,Copy)]
enum Op{Birth,Compare,Start,Close,Release,Hold}
struct Context{turn:OriginalSourceTurnIdentity,op:Op,value:u64}
struct Producer{field:RetainedRecordFieldBirth<u64,Birth>}
impl OriginalEffectProducer for Producer {
    type Output=RetainedCloneStep;
    type Failure=OriginalRetirementFailure;
    type Context<'a,'b>=Context where 'b:'a;
    fn validate_context<'a,'b>(&self,_:&Context)->Result<(),ValueError> where 'b:'a{Ok(())}
    fn source_turn<'a,'b>(&self,c:&Context)->Option<OriginalSourceTurnIdentity> where 'b:'a{Some(c.turn)}
    fn receive<'r,'a,'b>(&mut self,c:&mut Context,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{
        match c.op{
            Op::Birth=>self.field.step_into(e,r),
            Op::Start=>self.field.begin_close_into(e,r),
            Op::Close=>self.field.close_into(4096,e,r),
            Op::Release=>self.field.release_into(e,r),
            Op::Hold=>Ok(r.pending()),
            Op::Compare=>{let mut result=None;drop(self.field.advance_into(&c.value,&c.value,4096,4096,e,OriginalEffectReply::borrow(&mut result)?)?);Ok(match result{Some(Ok(RetainedEqualityStep{equal,progress}))=>{assert_eq!(equal,Some(true));r.complete(Ok(RetainedCloneStep::Complete(progress)))},Some(Err(error))=>r.complete(Err(error)),None=>r.pending()})}
        }
    }
    fn recover<'r,'a,'b>(&mut self,c:&mut Context,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{if !matches!(c.op,Op::Hold){return Err(ValueError::invariant("unexpected test recovery"))}Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
}
fn bank()->EffectBank{EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128},10000))}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn action(bank:&mut EffectBank,owner:&mut OriginalEffectAuthority<Producer>,op:Op,value:u64,d:RetirementDemand,work:u64){
    let g=grant(d);let mut action=None;let mut output=None;
    let (poll,_)=bank.run_with_source(g,work,|effect,witness|{let before=effect.performed_work();let mut context=Context{turn:witness.identity(),op,value};assert!(owner.drive(&mut context,effect,&mut action).unwrap());action.as_mut().unwrap().transfer_reply(&mut output).unwrap();owner.finish(&mut action).unwrap();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})});
    assert!(matches!(poll,RetainedWorkPoll::Complete(_)));let step=output.unwrap().unwrap();let _=bank.take_admitted();let p=step.progress();bank.post(p,g,(p.retained_capacity_bytes,p.released_bytes));
}
#[test]
fn settled_record_field_follows_new_host_turn_but_pending_action_cannot(){
    let law:serde_json::Value=serde_json::from_str(include_str!("host-turn.json")).unwrap();let value=law["value"].as_u64().unwrap();assert_eq!(law["equal"].as_bool(),Some(true));let mut a=bank();let mut b=bank();let mut owner=OriginalEffectAuthority::new(Producer{field:RetainedRecordFieldBirth::new()});
    for i in 0..law["birthActions"].as_u64().unwrap(){let(d,w)=owner.inspect(|p|(p.field.demand(),p.field.work_demand().unwrap()));action(if i%2==0{&mut a}else{&mut b},&mut owner,Op::Birth,value,d,w);}
    let(d,w)=owner.inspect(|p|{let child=p.field.child().unwrap();(child.demand(4096,4096).unwrap(),child.work_demand(4096,4096).unwrap())});action(&mut b,&mut owner,Op::Compare,value,d,w);
    let mut pending=None;let mut context=Context{turn:a.source_witness().identity(),op:Op::Hold,value};let g=grant(RetirementDemand{depth:1,..Default::default()});
    let(first,_)=a.run_with_source(g,1,|effect,_|{let before=effect.performed_work();assert!(!owner.drive(&mut context,effect,&mut pending).unwrap());RetainedWorkPoll::<(),ValueError>::Pending{work:effect.performed_work()-before}});assert!(matches!(first,RetainedWorkPoll::Pending{..}));
    let (foreign,_)=b.run_with_source(g,1,|effect,witness|{let mut other=Context{turn:witness.identity(),op:Op::Hold,value};let denied=owner.drive(&mut other,effect,&mut pending);assert!(denied.is_err());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:0})});assert!(matches!(foreign,RetainedWorkPoll::Complete(_)));let _=b.take_admitted();
    let(mut result,mut finished)=(None,false);let(done,_)=a.run_with_source(g,1,|effect,_|{let before=effect.performed_work();assert!(owner.drive(&mut context,effect,&mut pending).unwrap());pending.as_mut().unwrap().transfer_reply(&mut result).unwrap();owner.finish(&mut pending).unwrap();finished=true;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})});assert!(matches!(done,RetainedWorkPoll::Complete(_))&&finished&&result.unwrap().is_ok());let _=a.take_admitted();
    let(d,w)=owner.inspect(|p|{let child=p.field.child().unwrap();(child.begin_close_demand().unwrap(),child.begin_close_work_demand().unwrap())});action(&mut a,&mut owner,Op::Start,value,d,w);
    while owner.inspect(|p|!p.field.child().unwrap().terminal_is_empty()){let(d,w)=owner.inspect(|p|{let child=p.field.child().unwrap();(child.close_demand(4096).unwrap(),child.close_work_demand(4096).unwrap())});action(&mut b,&mut owner,Op::Close,value,d,w);}
    let d=owner.inspect(|p|p.field.release_demand().unwrap());action(&mut a,&mut owner,Op::Release,value,d,1);assert!(owner.inspect(|p|p.field.terminal_is_empty()));let producer=owner.into_producer().ok().unwrap();drop(producer);
}
