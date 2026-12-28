//! 🔁️ One actor Source over a thousand commands, and its owned succession turn row by row; data in `🧫️fixtures/succession.json`.
use super::{CAPSULE,DEBIT,GUEST_HANDLES,OriginalActorFixedKind,OriginalActorFixedReceipt};
use super::super::super::OriginalActorGuestEntry;
use semio_framework_actor::{OriginalActorSuccession,RetainedTurnInput,retained_turn::OriginalActorTurnWork};
use semio_framework_job::OriginalTurnFailure;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueRefusalKind};
use std::cell::RefCell;

fn law()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/succession.json")).unwrap()}
fn clock()->Option<u64>{Some(1)}
struct Guest{entry:OriginalActorGuestEntry,input:RetainedTurnInput,stock:RetainedCloneGrant,fuel:u64,percent:u64}
impl Guest{
 fn admitted()->Self{
  let law=law();let source=&law["source"];let stock:RetainedCloneGrant=serde_json::from_value(law["stock"]["grant"].clone()).unwrap();let fuel=law["stock"]["fuel"].as_u64().unwrap();
  let input=RetainedTurnInput{operation:source["operation"].as_u64().unwrap(),generation:source["generation"].as_u64().unwrap(),epoch:1,work:OriginalActorTurnWork{clock_binding:source["clockBinding"].as_u64().unwrap(),absolute_deadline_us:source["deadlineUs"].as_u64().unwrap(),fuel},grant:stock};
  let mut guest=Self{entry:OriginalActorGuestEntry::new(),input,stock,fuel,percent:law["spendPercent"].as_u64().unwrap()};
  for _ in 0..64{if guest.entry.context.is_ready(){break}let call=guest.entry.admit_step(guest.input,guest.budget().step_budget(),clock);assert!(call.result.is_ok());guest.settle(call.receipt_spent,call.work_units_spent);}
  assert!(guest.entry.context.is_ready());guest
 }
 fn budget(&self)->semio_framework_actor::OriginalJobBudget{semio_framework_actor::OriginalJobBudget{input:self.input,retained_policy:self.input.grant,fuel:self.input.work.fuel,deadline_us:self.input.work.absolute_deadline_us,cancelled:false}}
 fn settle(&mut self,spent:RetainedCloneProgress,work:u64){let returned=self.input.return_original(spent,work).unwrap();self.input.epoch+=1;self.input.grant=returned.remaining;self.input.work.fuel=returned.remaining_fuel;}
 fn whole(&self)->RetainedTurnInput{RetainedTurnInput{grant:self.stock,work:OriginalActorTurnWork{fuel:self.fuel,..self.input.work},..self.input}}
 fn offer(&self,successor:u64)->OriginalActorSuccession{OriginalActorSuccession{operation:self.input.operation,generation:self.input.generation,epoch:self.input.epoch,successor,grant:self.stock,fuel:self.fuel}}
 fn command(&mut self)->bool{
  let part=|value:usize|value*self.percent as usize/100;let spend=RetainedCloneProgress{copied_items:part(self.stock.maximum_items),copied_bytes:part(self.stock.maximum_copy_bytes),retained_capacity_bytes:part(self.stock.maximum_capacity_bytes),released_bytes:part(self.stock.maximum_release_bytes)};
  let work=self.fuel*self.percent/100;if !spend.fits(self.input.grant)||work>self.input.work.fuel{return false}
  let mut spent=RetainedCloneProgress::default();let call=self.entry.dispatch_value_step(self.input,self.budget().step_budget(),&mut spent,clock,|cx|{cx.consume_retained(spend)?;cx.consume_fuel(work);Ok::<_,OriginalTurnFailure>(())});
  let accepted=call.result.is_ok();if accepted{self.settle(call.receipt_spent,call.work_units_spent);}accepted
 }
}

#[test]
fn a_long_lived_guest_runs_a_thousand_commands_only_by_succession(){
 let commands=law()["commands"].as_u64().unwrap();
 let mut guest=Guest::admitted();assert!(guest.command());assert!(guest.command());assert!(!guest.command(),"one stock holds two such commands");std::mem::forget(guest);
 let mut guest=Guest::admitted();
 for index in 0..commands{
  let offered=guest.offer(guest.input.operation+index+1);let call=guest.entry.succeed_step(guest.budget(),clock,offered);assert!(call.result.is_ok_and(|admission|admission.ready),"succession {index}");
  guest.input.epoch+=1;guest.input=guest.whole();assert!(guest.command(),"command {index}");
 }
 std::mem::forget(guest);
}

#[test]
fn the_owned_succession_turn_adopts_exactly_the_admissible_rows(){
 for row in law()["rows"].as_array().unwrap(){
  let name=row["name"].as_str().unwrap();let mut guest=Guest::admitted();
  let mut debit=RetainedCloneProgress::default();let call=guest.entry.context.dispatch_step(guest.input,guest.budget().step_budget(),&mut debit,clock,|cx|{cx.select_original_return_acknowledgement(true)?;Ok::<(),OriginalTurnFailure>(())});assert!(call.result.is_ok());guest.settle(call.receipt_spent,call.work_units_spent);
  assert!(guest.command(),"{name}");
  if row["held"]=="job"{let mut incoming=Some(semio_framework_actor::OriginalJobSource{job:5,kind:"kind".into(),input:Some(vec![1,2]),checkpoint:None});let mut spent=RetainedCloneProgress::default();let call=guest.entry.dispatch_job_start_step(guest.input,guest.budget().step_budget(),&mut spent,clock,&mut incoming,|_,_|Ok(false));assert!(call.result.is_ok(),"{name}");guest.settle(call.receipt_spent,call.work_units_spent);}
  let tenure=guest.entry.context.tenure().unwrap();let mut offered=guest.offer(tenure+1);
  match row["change"].as_str().unwrap(){"epoch"=>offered.epoch+=1,"successor"=>offered.successor=tenure,"generation"=>offered.generation+=1,_=>{}}
  let admissible=if row["held"]=="actor"{Err(ValueRefusalKind::OwnershipLimit)}else{guest.entry.succession_free(guest.budget()).and_then(|()|guest.entry.context.succession_admissible(guest.input,clock,offered)).map_err(|error|error.kind)};
  let refusal=admissible.err();let expected:Option<ValueRefusalKind>=serde_json::from_value(row["refusal"].clone()).unwrap();assert_eq!(refusal,expected,"{name}");
  let(mut answered,mut reply)=(false,None);
  for _ in 0..64{
   GUEST_HANDLES.set(true);CAPSULE.set(Some(0));DEBIT.set(None);
   let word=guest.entry.dispatch_context_succession_header_step(guest.input,guest.budget().step_budget(),clock,refusal,&mut answered).unwrap();
   let(progress,work)=DEBIT.take().unwrap();let capsule=CAPSULE.take().unwrap();GUEST_HANDLES.set(false);guest.settle(progress,work);
   if word.is_some(){reply=Some(OriginalActorFixedReceipt::read(unsafe{std::slice::from_raw_parts(capsule as *const u8,144)}).unwrap().0.kind);break}
  }
  assert_eq!(reply,Some(OriginalActorFixedKind::Admission{ready:refusal.is_none(),refusal}),"{name}");assert!(answered,"{name}");
  if refusal.is_none(){guest.entry.context.adopt_succession(offered).unwrap();assert_eq!(guest.entry.context.tenure(),Some(offered.successor),"{name}");guest.input=guest.whole();assert!(guest.command(),"{name}: the successor funds the next command");}
  else{
   assert_eq!(guest.entry.context.tenure(),Some(tenure),"{name}");
   let(old,whole)=(guest.input,guest.whole());guest.input=whole;assert!(!guest.command(),"{name}: a refused successor funds nothing");guest.input=old;
   let mut spent=RetainedCloneProgress::default();assert!(guest.entry.dispatch_value_step(old,guest.budget().step_budget(),&mut spent,clock,|_|Ok::<_,OriginalTurnFailure>(())).result.is_ok(),"{name}: the old stock still serves");
  }
  std::mem::forget(guest);
 }
}

/// 🔮️ The wire is written by a third-party JSON encoder, travels the owned input header and reaches the slot both admissions read.
#[test]
fn a_succession_wire_from_the_oracle_encoder_reaches_the_admission_slot(){
 let mut guest=Guest::admitted();
 let mut debit=RetainedCloneProgress::default();let call=guest.entry.context.dispatch_step(guest.input,guest.budget().step_budget(),&mut debit,clock,|cx|{cx.select_original_return_acknowledgement(true)?;Ok::<(),OriginalTurnFailure>(())});assert!(call.result.is_ok());guest.settle(call.receipt_spent,call.work_units_spent);
 let offered=guest.offer(guest.input.operation+1);
 let wire=serde_json::to_vec(&serde_json::json!({"operation":"succeed","succession":offered})).unwrap();
 assert!(crate::admitted_input::succession_wire(br#"{"Poll":{"events":[]}}"#).is_none());
 let pack=crate::admitted_input::succession_wire(&wire).expect("a succession wire is recognized");let slot=RefCell::new(None);
 let mut reply=None;
 for _ in 0..64{
  GUEST_HANDLES.set(true);CAPSULE.set(Some(0));DEBIT.set(None);
  let word=guest.entry.dispatch_actor_input_header_step(&wire,false,guest.input,guest.budget().step_budget(),clock,|_|Ok(None),|cx|crate::admitted_input::stash_succession(&slot,&pack,false,false,cx)).unwrap();
  let(progress,work)=DEBIT.take().unwrap();let capsule=CAPSULE.take().unwrap();GUEST_HANDLES.set(false);guest.settle(progress,work);
  if word.is_some(){reply=Some(OriginalActorFixedReceipt::read(unsafe{std::slice::from_raw_parts(capsule as *const u8,144)}).unwrap().0.kind);break}
 }
 assert_eq!(reply,Some(OriginalActorFixedKind::InputAdmission{ready:true,input_returned:true,refusal:None}));
 assert_eq!(crate::admitted_input::take_succession(&slot).unwrap(),Some(offered));
 std::mem::forget(guest);
}
