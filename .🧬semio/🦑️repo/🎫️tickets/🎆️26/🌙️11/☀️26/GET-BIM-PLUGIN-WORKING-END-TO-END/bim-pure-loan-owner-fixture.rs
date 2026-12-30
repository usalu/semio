
/// 🪪️ A PureCommand loan remains tied to its exact owner and is returned on cancellation.
#[test]
fn original_pure_command_loan_rejects_replacement_and_retires_once() {
 let vector:serde_json::Value=serde_json::from_str(include_str!("🧫️pure-loan.json")).unwrap();
 assert_eq!(vector["sameOwnerStable"],true);assert_eq!(vector["substituteEqualBytes"],false);assert_eq!(vector["retireOnlyAfterRelease"],true);
 let stock=grant();let authority=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:268435456,..stock};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(919),Generation(1),authority,clock,10000000,10000000);
 caller.retain_dispatch().unwrap();let mut decoder=caller.admitted_decoder();
 let mut one=DecodedAppCommandOwner::new(AppCommand::PureCommand{seq:1,command:vec![1,2,3],head:vec![4]});
 let mut two=DecodedAppCommandOwner::new(AppCommand::PureCommand{seq:1,command:vec![1,2,3],head:vec![4]});
 let mut other=DecodedAppCommandOwner::new(AppCommand::ReadDocument{seq:1});
 let denied=RetainedCloneGrant{maximum_items:0,..stock};
 assert!(!caller.turn_with_decoder(denied,&mut decoder,|cx|one.admit_pure_loan(cx)).unwrap());
 assert!(one.original_command_mut().is_some());
 caller.turn_with_decoder(stock,&mut decoder,|cx|{assert!(other.admit_pure_loan(cx).is_err());Ok(())}).unwrap();
 for owner in [&mut one,&mut two] {while !caller.turn_with_decoder(stock,&mut decoder,|cx|owner.admit_pure_loan(cx)).unwrap() {}}
 let id1=caller.turn_with_decoder(stock,&mut decoder,|cx|{let loan=one.pure_loan(cx)?;assert_eq!(loan.fields(),(&[1,2,3][..],&[4][..]));Ok(loan.identity())}).unwrap();
 let id2=caller.turn_with_decoder(stock,&mut decoder,|cx|Ok(two.pure_loan(cx)?.identity())).unwrap();
 caller.turn_with_decoder(stock,&mut decoder,|cx|{assert_eq!(one.pure_loan(cx)?.identity(),id1);Ok(())}).unwrap();
 assert_ne!(id1,id2);assert!(one.original_command_mut().is_none());assert!(one.take_for_dispatch().is_none());assert_eq!(one.close_step(32768),(false,0,0));
 let mut wrong=semio_framework_job::OriginalJobDecodeOwner::empty();
 caller.turn_with_decoder(stock,&mut wrong,|cx|{assert!(one.pure_loan(cx).is_err());Ok(())}).unwrap();
 caller.cancel().cancel_now();
 assert!(!caller.turn_with_decoder(denied,&mut decoder,|cx|cx.with_original_retirement(|cx|one.close_pure_loan(cx))).unwrap());
 for owner in [&mut one,&mut two] {
  while !caller.turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|owner.close_pure_loan(cx))).unwrap() {}
  assert!(caller.turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|owner.close_pure_loan(cx))).unwrap());
  while !caller.turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))).unwrap() {}
  assert!(owner.terminal_is_empty());
 }
 while !caller.turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|other.close_original_step(cx))).unwrap() {}
 while !decoder.terminal_is_empty(){caller.turn(stock,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}
 caller.retire(stock);
}
