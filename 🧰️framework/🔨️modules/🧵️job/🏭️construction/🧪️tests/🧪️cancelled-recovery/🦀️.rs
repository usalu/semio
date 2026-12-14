use super::*;

/// 🛑️ A canceled interrupted construction recovers its actual Source before paid terminal close.
#[test]
fn cancelled_interrupted_original_construction_recovers_before_close(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../🔣️cancelled-recovery.json")).unwrap();let mut witnessed=false;
 for reads in 0..=law["clockSweep"].as_u64().unwrap() as usize{
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let(mut caller,mut decoder,mut admission)=prepared(39000+reads as u64);let mut output=None::<Box<u8>>;let entered=std::cell::Cell::new(false);let calls=std::cell::Cell::new(0u64);
  let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
  let (quote,_)=original_construction_reserve::<Box<u8>>(demand,1).unwrap();
  let mut first=Ok(OriginalConstructionStatus::Pending);
  for _ in 0..16{
  CLOCK_READS_LEFT.with(|left|left.set(reads));first=caller.refreshed_turn_with_decoder(quote_grant(quote),&mut decoder,|cx|admit_original_construction_resumable_step(cx,&mut output,&mut admission,demand,1,|_,actual|{calls.set(calls.get()+1);valued_byte_birth(7,&entered,actual)}));CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
  if first.is_err()||admission.is_failed()||output.is_some(){break}
  }
  let interrupted=admission.pending_recovery().is_some()||admission.deadline==Some(InterruptedConstruction::SettleCandidate);
  if interrupted&&output.is_some(){
   let identity=output.as_deref().map(std::ptr::from_ref);assert!(first.is_ok());caller.cancel().cancel_now();
   let denied=caller.refreshed_turn_with_decoder(RetainedCloneGrant::default(),&mut decoder,|cx|{assert_eq!(Some(cx.is_cancelled()),law["cancelled"].as_bool());cx.with_original_retirement(|cx|admission.retire_interrupted_step(cx))}).unwrap();assert_eq!(if denied{"empty"}else{"pending"},law["unfunded"].as_str().unwrap());
   let mut foreign=OriginalJobFixtureCaller::admit(OperationId(39000+reads as u64),Generation(2),stock(),clock,u64::MAX,200000);let refusal=foreign.turn(stock(),|cx|cx.with_original_retirement(|cx|admission.retire_interrupted_step(cx)));assert_eq!(if refusal.is_err(){"refused"}else{"accepted"},law["foreign"].as_str().unwrap());foreign.retire(stock());
   for _ in 0..1024{if caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|cx.with_original_retirement(|cx|admission.retire_interrupted_step(cx))).unwrap(){break}}
   assert_eq!(if admission.terminal_is_empty(){"empty"}else{"pending"},law["paid"].as_str().unwrap());assert_eq!(if identity==output.as_deref().map(std::ptr::from_ref){"unchanged"}else{"changed"},law["candidateIdentity"].as_str().unwrap());assert_eq!(Some(calls.get()),law["maximumConstructorCalls"].as_u64());
   if output.is_some(){retire(&mut caller,&mut output)}finish(&mut caller,&mut decoder);caller.retire(stock());witnessed=true;break
  }
  let _=first;
  if output.is_some(){retire(&mut caller,&mut output)}close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
 }
 assert!(witnessed,"the fixture must interrupt the actual construction Source after the candidate is born");
}
