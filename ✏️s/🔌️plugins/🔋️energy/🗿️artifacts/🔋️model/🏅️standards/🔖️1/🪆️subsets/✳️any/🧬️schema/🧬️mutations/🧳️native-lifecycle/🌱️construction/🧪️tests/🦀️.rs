use semio_s_artifact_energy_model_native_mutations_lifecycle::construction::*;
use semio_framework_value::{ValueError,retained_clone::RetainedCloneRef};
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_schedule as schedule;
use semio_framework_value_testing_allocator as _;
#[path="../../../../📸️snapshot/🧳️state/🧪️tests/🧰️helpers/🦀️.rs"]mod helpers;
use helpers::{receive,source,grant,observe,drain,denied_axes};
use crate::snapshot::state::StateShadingSurface;
#[derive(semio_framework_value::RetireOwned)]struct Payload{id:crate::model::EntityId,name:String,vertices_m:Vec<[f64;3]>,transmittance_schedule_id:Option<crate::schedule::ScheduleId>}
struct Name;impl RowFieldSource for Name{type Payload=Payload;type Value=String;fn field(p:RetainedCloneRef<'_,Payload>)->RetainedCloneRef<'_,String>{p.project(0,|p|&p.name)}}
struct Vertices;impl RowFieldSource for Vertices{type Payload=Payload;type Value=Vec<[f64;3]>;fn field(p:RetainedCloneRef<'_,Payload>)->RetainedCloneRef<'_,Self::Value>{p.project(1,|p|&p.vertices_m)}}
struct Schedule;impl RowFieldSource for Schedule{type Payload=Payload;type Value=Option<crate::schedule::ScheduleId>;fn field(p:RetainedCloneRef<'_,Payload>)->RetainedCloneRef<'_,Self::Value>{p.project(2,|p|&p.transmittance_schedule_id)}}
struct Shading;
impl RowBirthSpec for Shading{
 type Payload=Payload;type Context=();type Row=StateShadingSurface;type Fields=RowFieldsPair<Payload,SealedRowField<Name>,RowFieldsPair<Payload,SealedRowField<Vertices>,SealedRowField<Schedule>>>;
 fn finish(p:RetainedCloneRef<'_,Payload>,(name,(vertices_m,transmittance_schedule_id)):<Self::Fields as RowFieldsPreparation<Payload>>::Fields,_:())->Result<StateShadingSurface,ValueError>{Ok(StateShadingSurface{id:p.get().id,name,vertices_m,transmittance_schedule_id})}
}
#[derive(semio_framework_value::RetireOwned)]struct Recreated{id:u32,name:String,vertices_m:Vec<[f64;3]>,rank:usize}
struct OldName;impl RowFieldSource for OldName{type Payload=StateShadingSurface;type Value=String;fn field(p:RetainedCloneRef<'_,Self::Payload>)->RetainedCloneRef<'_,String>{p.project(0,|p|p.name.get())}}
struct OldVertices;impl RowFieldSource for OldVertices{type Payload=StateShadingSurface;type Value=Vec<[f64;3]>;fn field(p:RetainedCloneRef<'_,Self::Payload>)->RetainedCloneRef<'_,Self::Value>{p.project(1,|p|p.vertices_m.get())}}
struct Recreate;
impl RowBirthSpec for Recreate{type Payload=StateShadingSurface;type Context=usize;type Row=Recreated;type Fields=RowFieldsPair<StateShadingSurface,OwnedRowField<OldName>,OwnedRowField<OldVertices>>;fn finish(p:RetainedCloneRef<'_,Self::Payload>,(name,vertices_m):<Self::Fields as RowFieldsPreparation<Self::Payload>>::Fields,rank:usize)->Result<Recreated,ValueError>{Ok(Recreated{id:p.get().id.0,name,vertices_m,rank})}}

use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedCloneGrant,RetainedCloneStep}};
use semio_framework_value_testing_effect_bank::EffectBank;
use std::marker::PhantomData;

struct Advance<S:RowBirthSpec,F:RowBirthForm<S::Row>>(PhantomData<fn()->(S,F)>);
impl<S:RowBirthSpec,F:RowBirthForm<S::Row>> OriginalEffectProducer for Advance<S,F>{
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b:'a> = (RetainedCloneRef<'b,S::Payload>,&'a mut RowBirthPreparation<S,F>,usize,u64);
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{None}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.1.advance_reply(c.0,c.2,c.3,e,r,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.1.advance_reply(c.0,c.2,c.3,e,r,true)}
}
struct Close<S:RowBirthSpec,F:RowBirthForm<S::Row>>(PhantomData<fn()->(S,F)>);
impl<S:RowBirthSpec,F:RowBirthForm<S::Row>> OriginalEffectProducer for Close<S,F>{
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b:'a> = (&'a mut RowBirthPreparation<S,F>,usize);
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{None}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.0.close_into(c.1,e,r)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.0.recover_close_into(c.1,e,r)}
}
fn turn<'a,'b,P>(bank:&mut EffectBank,authority:&mut OriginalEffectAuthority<P>,context:&mut P::Context<'a,'b>,g:RetainedCloneGrant,units:u64)->RetainedCloneStep
where 'b:'a,P:OriginalEffectProducer<Output=RetainedCloneStep,Failure=OriginalRetirementFailure>{
 let(mut action,mut reply)=(None,None);let mut heap=(0,0);let mut spent=0u128;
 for _ in 0..100_000 {
  let((poll,actual),observed)=observe(||bank.run(g,units,|effect|{
   let boundary=effect.performed_boundary();let ready=authority.drive(context,effect,&mut action).unwrap();let work=effect.performed_since(boundary).unwrap();
   if ready{RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),ValueError>{result:Ok(()),work})}else{RetainedWorkPoll::Pending{work}}
  }));
  heap.0+=observed.0;heap.1+=observed.1;spent+=poll.work();if let Some(actual)=actual{assert_eq!(actual,heap.0)}
  if matches!(poll,RetainedWorkPoll::Complete(_)){assert!(action.as_mut().unwrap().transfer_reply(&mut reply).unwrap());authority.finish(&mut action).unwrap();break}
 }
 let result=reply.expect("the original birth action must complete").unwrap();
 assert_eq!(bank.take_admitted(),if spent==0{None}else{Some(true)});bank.post(result.progress(),g,heap);result
}
fn finish_authority<'a,'b,P>(bank:&mut EffectBank,authority:&mut Option<OriginalEffectAuthority<P>>,context:&P::Context<'a,'b>)
where 'b:'a,P:OriginalEffectProducer<Output=RetainedCloneStep,Failure=OriginalRetirementFailure>{
 let mut producer=None;let d=OriginalEffectAuthority::<P>::producer_transfer_demand().unwrap();let g=grant(d);
 let(turn,heap)=observe(||helpers::run_take(bank,g,|effect|OriginalEffectAuthority::transfer_producer(authority,context,&mut producer,effect)));
 let progress=turn.result.unwrap().unwrap();bank.post(progress,g,heap);assert!(authority.is_none());
 assert_eq!(observe(||drop(producer.take())).1,(0,0));
}
fn exercise<S,F>(context:S::Context,input:RetainedCloneRef<'_,S::Payload>,cut:Option<usize>)->Option<F::Output>
where S:RowBirthSpec,F:RowBirthForm<S::Row>{
 let mut owner=RowBirthPreparation::<S,F>::with_context(context);let mut bank=helpers::bank();
 let mut advance=Some(OriginalEffectAuthority::new(Advance::<S,F>(PhantomData)));
 for _ in 0..cut.unwrap_or(100_000){
  if owner.ready(){break}let(d,work)=owner.quote(input,4096,1_000_000).unwrap();let g=grant(d);
  for denied in denied_axes(g,d){let step=turn(&mut bank,advance.as_mut().unwrap(),&mut(input,&mut owner,4096,1_000_000),denied,work);assert_eq!(step.progress(),Default::default());assert_eq!(owner.quote(input,4096,1_000_000).unwrap(),(d,work));}
  let step=turn(&mut bank,advance.as_mut().unwrap(),&mut(input,&mut owner,4096,1_000_000),g,work);assert!(step.progress().fits(g));
 }
 finish_authority(&mut bank,&mut advance,&(input,&mut owner,4096,1_000_000));
 let output=if cut.is_none(){
  assert!(owner.ready());let(d,_)=owner.take_quote().unwrap();let g=grant(d);
  let(turn,heap)=observe(||helpers::run_take(&mut bank,g,|effect|{let before=effect.performed_work();let result=owner.take(effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}}));
  let(value,progress)=turn.result.unwrap().unwrap();bank.post(progress,g,heap);Some(value)
 }else{None};
 owner.begin_close();let mut close=Some(OriginalEffectAuthority::new(Close::<S,F>(PhantomData)));
 for _ in 0..100_000{
  if owner.terminal_is_empty(){break}let d=owner.close_demand(4096).unwrap();let w=owner.close_work_demand(4096).unwrap();let g=grant(d);
  for denied in denied_axes(g,d){let step=turn(&mut bank,close.as_mut().unwrap(),&mut(&mut owner,4096),denied,w);assert_eq!(step.progress(),Default::default());}
  let step=turn(&mut bank,close.as_mut().unwrap(),&mut(&mut owner,4096),g,w);assert!(step.progress().fits(g));
 }
 assert!(owner.terminal_is_empty());finish_authority(&mut bank,&mut close,&(&mut owner,4096));assert_eq!(observe(||drop(owner)).1,(0,0));output
}

#[test]
fn typed_row_birth_preserves_original_fields_and_cancelled_prefixes(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for wide in [false,true]{
  let p=&law["payload"];let vertices=if wide{vec![receive::<[f64;3]>(&law["wide"]["point"]);law["wide"]["vertices"].as_u64().unwrap()as usize]}else{receive::<Vec<[f64;3]>>(&p["vertices_m"])};
  let original=source(Payload{id:crate::model::EntityId(p["id"].as_u64().unwrap()as u32),name:p["name"].as_str().unwrap().into(),vertices_m:vertices,transmittance_schedule_id:None});
  for cut in std::iter::once(None).chain(law["cancelAt"].as_array().unwrap().iter().map(|n|Some(n.as_u64().unwrap()as usize))){
   if let Some(row)=exercise::<Shading,SealedRowForm>((),original.borrow(),cut){assert_eq!(row.get().id,original.borrow().get().id);assert_eq!(row.get().name.get(),&original.borrow().get().name);assert_eq!(row.get().vertices_m.get(),&original.borrow().get().vertices_m);assert_eq!(row.get().transmittance_schedule_id.get(),&None);drain(row);}
  }drain(original);
 }
}

#[test]
fn original_inverse_record_reconstructs_fields_and_rank_without_sealed_temporary(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let original=source(receive::<StateShadingSurface>(&law["payload"]));let rank=law["rank"].as_u64().unwrap()as usize;
 for cut in std::iter::once(None).chain(law["cancelAt"].as_array().unwrap().iter().map(|n|Some(n.as_u64().unwrap()as usize))){
  if let Some(row)=exercise::<Recreate,OwnedRecordForm>(rank,original.borrow(),cut){assert_eq!(row.id,original.borrow().get().id.0);assert_eq!(&row.name,original.borrow().get().name.get());assert_eq!(&row.vertices_m,original.borrow().get().vertices_m.get());assert_eq!(row.rank,rank);drain(row);}
 }drain(original);
}
