//! 🚪️ Idle retained credits never starve another owner's quoted receiving call: it is admitted or refused with a typed error, never left waiting forever.
use super::{account,quantum,OriginalJobDecodeOwner,OriginalJobFixtureCaller};
use semio_framework_job::{OperationId,Generation,OriginalCreditedOutput,OriginalConstructionAdmission,OriginalConstructionDemand,admit_original_construction_settled,close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome};
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🏭️ A Source stock scaled like the browser plugin host: about 2^21 items, 2^25 copy bytes and 2^21 work.
fn source()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<21,maximum_copy_bytes:1<<25,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<26,maximum_depth:128}}

/// 🧱️ Constructs one retained payload through the decoder's receiving scope and adopts the scope credit the payload keeps.
fn construct(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,credits:&mut Vec<OriginalCreditedOutput<()>>,value:u64,capacity:usize)->Box<u64>{
 let mut value=Some(value);let mut admission=OriginalConstructionAdmission::default();let mut slot=None;
 let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:capacity,release_bytes:0,depth:1};
 for _ in 0..64{
  let wide=caller.within_stock(source());
  if caller.turn_with_decoder(wide,decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut slot,demand,1,|_,actual|{*actual=Some(size_of::<u64>());RetainedWorkOutcome{result:Ok((Box::new(value.take().unwrap()),RetainedCloneProgress{copied_items:1,retained_capacity_bytes:size_of::<u64>(),..Default::default()})),work:1}})).unwrap(){
   let wide=caller.within_stock(source());
   if let Ok(credit)=caller.turn_with_decoder(wide,decoder,|cx|cx.adopt_original_credit(())).unwrap(){credits.push(credit)}
   return slot.unwrap()
  }
 }
 panic!("the payload construction must settle: value {:?} capacity {capacity}",value)
}

/// ♻️ Retires one constructed payload through the Source's own closing turns.
fn retire(caller:&mut OriginalJobFixtureCaller,payload:Box<u64>){
 let mut original=Some(payload);let mut owner=None;
 caller.turn(quantum(),|cx|{let bytes=size_of::<Option<Box<u64>>>()+size_of::<Option<ControlledRetirement<Box<u64>>>>();cx.consume_retained(RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(2);owner=Some(ControlledRetirement::retain(original.take().unwrap()));Ok(())}).unwrap();
 for _ in 0..10000{if owner.as_ref().unwrap().terminal_is_empty(){break}caller.turn(quantum(),|cx|{let demand=owner.as_ref().unwrap().next_demand(cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,demand,|effect|owner.as_mut().unwrap().step(effect.grant().maximum_copy_bytes,effect)).map(|_|())}).unwrap();}
 assert!(owner.as_ref().unwrap().terminal_is_empty());
 caller.turn(quantum(),|cx|{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of_val(&owner),..Default::default()})?;cx.consume_fuel(1);owner=None;Ok(())}).unwrap();
}

#[test]
fn idle_retained_credits_leave_stock_for_a_typed_quoted_receiving_call(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(753),Generation(6),source(),||Some(0),u64::MAX,1<<22);caller.birth_returns(source());
 let mut credits=Vec::new();let mut payloads=Vec::new();let mut decoders=Vec::new();
 for index in 0..4{
  let mut decoder=caller.admitted_decoder();payloads.push(construct(&mut caller,&mut decoder,&mut credits,index,size_of::<u64>()));decoders.push(decoder);
  let held=caller.turn(quantum(),|cx|Ok(semio_framework_job::testkit::return_budget_snapshot(cx).held_items)).unwrap();assert_eq!(held,0,"an adopted credit pins no items beyond its retirement: credit {index}");
 }
 let mut typed=caller.admitted_decoder();
 let quote=(RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:6<<20,maximum_depth:1,..Default::default()},1<<16);
 let mut ran=false;let mut refused=None;
 for _ in 0..64{
  let wide=caller.within_stock(source());let mut work_refusal=None;
  let result=caller.turn_with_decoder(wide,&mut typed,|cx|{let mut out=None;let opened=account(cx,|cx|cx.with_native_receiving_adaptive_work(&mut out,quote,&mut work_refusal,|_,_,_|{Ok(())}));let opened=match opened{Ok(opened)=>opened,Err(error)=>{account(cx,|_|drop(out));return Err(error)}};account(cx,|_|drop(out));if opened{cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),RetainedCloneProgress::default())?;}Ok(opened)});
  match result{Ok(true)=>{ran=true;break}Ok(false)=>{}Err(error)=>{refused=Some(error);break}}
 }
 assert!(ran||refused.is_some(),"the quoted receiving call neither ran nor was refused: it waits forever");
 assert!(ran,"idle retained credits left no stock for a funded quote: {:?}",refused);
 for payload in payloads{retire(&mut caller,payload)}
 for mut credit in credits{let mut settled=false;for _ in 0..16{if caller.turn(quantum(),|cx|Ok(cx.settle_original_credit(&mut credit)?)).unwrap(){settled=true;break}}assert!(settled,"adopted scope credit must settle")}
 decoders.push(typed);
 for mut decoder in decoders{while !decoder.terminal_is_empty(){caller.turn(quantum(),|cx|{decoder.close_on_source(cx)?;Ok(())}).unwrap();}}
 caller.retire(quantum());
}

/// 🧮️ One typed-style quoted receiving attempt on `decoder`: `Ok(true)` once the call ran, `Ok(false)` while it waits, `Err` for a typed refusal.
fn quoted_attempt(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,quote:(RetainedCloneGrant,u64))->Result<bool,String>{
 let wide=caller.within_stock(source());let mut work_refusal=None;
 caller.turn_with_decoder(wide,decoder,|cx|{let mut out=None;let opened=account(cx,|cx|cx.with_native_receiving_adaptive_work(&mut out,quote,&mut work_refusal,|_,_,_|Ok(())));let opened=match opened{Ok(opened)=>opened,Err(error)=>{account(cx,|_|drop(out));return Err(error)}};account(cx,|_|drop(out));if opened{cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),RetainedCloneProgress::default())?;}Ok(opened)}).map_err(|error|format!("{error:?}"))
}

#[test]
fn a_need_above_the_source_total_is_refused_at_once_and_a_returnable_need_waits_then_runs(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(754),Generation(6),source(),||Some(0),u64::MAX,1<<22);caller.birth_returns(source());
 let(mut credits,mut payloads,mut owners)=(Vec::new(),Vec::new(),Vec::new());
 for index in 0..2{let mut owner=caller.admitted_decoder();payloads.push(construct(&mut caller,&mut owner,&mut credits,index,3<<20));owners.push(owner)}
 let held=caller.turn(quantum(),|cx|Ok(semio_framework_job::testkit::return_budget_snapshot(cx).held_capacity_bytes)).unwrap();
 assert!(held>=6<<20,"retained outputs pin their retirement capacity on the Source: {held}");
 let mut typed=caller.admitted_decoder();
 let impossible=(RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:(1<<25)+1,maximum_depth:1,..Default::default()},1<<16);
 let mut refusal=None;let mut attempts=0;
 for _ in 0..4{attempts+=1;match quoted_attempt(&mut caller,&mut typed,impossible){Ok(true)=>panic!("an impossible need must not run"),Ok(false)=>{}Err(error)=>{refusal=Some(error);break}}}
 let refusal=refusal.expect("a need above the Source total must be refused, not waited on");
 assert!(attempts<=3,"the refusal must come from the first funded admission, not after {attempts} waits");
 assert!(refusal.contains("OwnershipLimit")&&refusal.contains("exceeds the Source's total stock"),"typed refusal expected: {refusal}");
 let quote=(RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:12<<20,maximum_depth:1,..Default::default()},1<<16);
 for _ in 0..16{assert_eq!(quoted_attempt(&mut caller,&mut typed,quote),Ok(false),"stock pinned by live scopes is returnable: the need waits, it is not refused")}
 for payload in payloads{retire(&mut caller,payload)}
 for mut credit in credits{let mut settled=false;for _ in 0..16{if caller.turn(quantum(),|cx|Ok(cx.settle_original_credit(&mut credit)?)).unwrap(){settled=true;break}}assert!(settled,"adopted scope credit must settle")}
 let mut ran=false;for _ in 0..64{match quoted_attempt(&mut caller,&mut typed,quote){Ok(true)=>{ran=true;break}Ok(false)=>{}Err(error)=>panic!("returned stock must admit the need: {error}")}}
 assert!(ran,"the need is admitted once the returnable stock came back");
 owners.push(typed);
 for mut decoder in owners{while !decoder.terminal_is_empty(){caller.turn(quantum(),|cx|{decoder.close_on_source(cx)?;Ok(())}).unwrap();}}
 caller.retire(quantum());
}
