
fn close_pure_wire_fixture(owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<OriginalPureWireLease>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
 let grant=cx.retained_grant();
 let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))? else{return Ok(())};
 let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|semio_framework_value::ValueError::invariant("pure wire close remained pending"))?;
 if performed>turn.work{return Err(semio_framework_value::ValueError::invariant("pure wire close work mismatch").into())}
 semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())
}

/// 🧷️ A donated pure wire retains its original buffer and either lease can retire first.
#[test]
fn pure_wire_leases_retain_the_original_buffer_through_cancellation() {
 use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, retirement::controlled::ControlledRetirement};
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️pure-wire.json")).unwrap();
 let stock=grant();
 for length in law["sizes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as usize) {
  for issuer_first in [true,false] {
   let input=vec![7u8;length];let pointer=input.as_ptr();let mut actual=None;
   let denied=RetainedCloneGrant{maximum_items:0,..stock};
   let turn=OriginalPureWireLease::admit(input,false,denied,&mut actual);assert_eq!(turn.work,0);
   let (_,input)=turn.result.err().unwrap();assert_eq!(input.as_ptr(),pointer);assert!(actual.is_none());
   let turn=OriginalPureWireLease::admit(input,true,stock,&mut actual);assert_eq!(turn.work,0);
   let (_,input)=turn.result.err().unwrap();assert_eq!(input.as_ptr(),pointer);assert!(actual.is_none());
   let ((turn,heap),expected)=(observed(||OriginalPureWireLease::admit(input,false,stock,&mut actual)),length);
   let (source,progress)=turn.result.unwrap();assert_eq!(source.bytes().len(),expected);assert_eq!(source.bytes().as_ptr(),pointer);
   assert_eq!((progress.retained_capacity_bytes,progress.released_bytes),heap);assert_eq!(actual,Some(progress.retained_capacity_bytes));
   let authority=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:268435456,..stock};
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(2025),Generation(1),authority,clock,10000000,10000000);
   let (_,heap)=observed(||caller.turn(stock,|cx|{
    let Some((turn,_))=cx.with_original_effect(stock,|_,effect|source.admit_clone(true,effect))? else{return Ok(())};
    assert!(turn.result.is_err());assert_eq!(turn.work,0);Ok(())
   }).unwrap());
   assert_eq!(heap,(0,0));
   let mut alias=None;
   let (_,heap)=observed(||caller.turn(stock,|cx|{
    let Some((turn,_))=cx.with_original_effect(stock,|_,effect|source.admit_clone(false,effect))? else{return Ok(())};
    let turn=RetainedWorkOutcome{result:turn.result.map(|(lease,progress)|{alias=Some(lease);RetainedCloneStep::Complete(progress)}),work:turn.work};
    semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())
   }).unwrap());
   let receipt=caller.receipt();assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert_eq!(heap,(0,0));
   let alias=alias.expect("funded lease");assert!(source.same_source(&alias));assert_eq!(alias.bytes().as_ptr(),pointer);
   let mut other_actual=None;let other=OriginalPureWireLease::admit(vec![7u8;length],false,stock,&mut other_actual).result.unwrap().0;
   assert!(!source.same_source(&other),"equal bytes from another owner are not the same source");
   let mut other=ControlledRetirement::new(other).unwrap_or_else(|_|panic!("other lease retirement"));
   for _ in 0..100000 {if other.terminal_is_empty(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|close_pure_wire_fixture(&mut other,cx))).unwrap();}
   assert!(other.terminal_is_empty());
   let (first,second)=if issuer_first {(source,alias)} else {(alias,source)};
   let mut first=ControlledRetirement::new(first).unwrap_or_else(|_|panic!("lease retirement"));
   let mut second=ControlledRetirement::new(second).unwrap_or_else(|_|panic!("lease retirement"));
   let denied=RetainedCloneGrant{maximum_items:0,..stock};
   let (_,heap)=observed(||caller.turn(denied,|cx|cx.with_original_retirement(|cx|super::close_controlled(&mut first,cx))).unwrap());
   assert_eq!(heap,(0,0));assert!(!first.terminal_is_empty());
   for _ in 0..100000 {if first.terminal_is_empty(){break}let (_,heap)=observed(||caller.turn(stock,|cx|cx.with_original_retirement(|cx|super::close_controlled(&mut first,cx))).unwrap());let receipt=caller.receipt();assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));}
   assert!(first.terminal_is_empty());
   caller.cancel().cancel_now();
   for _ in 0..100000 {if second.terminal_is_empty(){break}let (_,heap)=observed(||caller.turn(stock,|cx|cx.with_original_retirement(|cx|super::close_controlled(&mut second,cx))).unwrap());let receipt=caller.receipt();assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));}
   assert!(second.terminal_is_empty());caller.retire(stock);
  }
 }
}
