#[test]
fn cold_archive_contiguous_retirement_exceeds_one_mebibyte_ceiling() {
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
 let bytes=vec![7u8;1_052_672];
 let mut retirement=semio_framework_value::retirement::controlled::ControlledRetirement::retain(bytes);
 let mut blocked=false;
 for _ in 0..10000 {
  let quote=retirement.next_demand(32768).unwrap();
  if quote.release_bytes>1_048_576 { blocked=true; break; }
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let grant=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:32768,maximum_release_bytes:1_048_576,..cx.retained_grant()};
   cx.with_retained_loan(grant,|cx|{
    let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retirement.step(32768,effect))? else{return Ok(())};
    cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())
   })
  })).unwrap();
  if retirement.terminal_is_empty(){break}
 }
 assert!(blocked,"the original contiguous allocation must demand its complete capacity at release");
 caller.host_turn(|cx|cx.with_original_retirement(|cx|{
  let grant=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:32768,maximum_release_bytes:1_048_576,..cx.retained_grant()};
  cx.with_retained_loan(grant,|cx|{
   let before=retirement.next_demand(32768)?.release_bytes;
   let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retirement.step(32768,effect))? else{return Ok(())};
   cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}
   assert_eq!(retirement.next_demand(32768)?.release_bytes,before);Ok(())
  })
 })).unwrap();
 for _ in 0..10000 {if retirement.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{
  let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retirement.step(32768,effect))? else{return Ok(())};
  cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())
 })).unwrap();}
 assert!(retirement.terminal_is_empty());drop(retirement);caller.retire_host().unwrap();
}
