#[path = "cold-terminal-owner.rs"] mod cold_terminal;
#[test]
fn cold_terminal_preserves_exact_fault_and_source() {
 let mut issuer=crate::fixture::OriginalFixtureCaller::admit().unwrap();
 let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
 let mut owner=cold_terminal::ColdPairTerminal::empty();
 let mut input=Some(Err(vec![0,255,42,128]));
 issuer.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!owner.admit(&mut input,cx)?);Ok(())})}).unwrap();
 assert_eq!(input.as_ref().unwrap().as_ref().unwrap_err(),&[0,255,42,128]);
 assert!(issuer.host_turn(|cx|owner.admit(&mut input,cx)).unwrap());
 assert!(input.is_none());
 let mut output=None;
 foreign.host_turn(|cx|{assert!(owner.take(&mut output,cx).is_err());Ok(())}).unwrap();
 assert!(output.is_none());
 issuer.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!owner.take(&mut output,cx)?);Ok(())}))}).unwrap();
 assert!(output.is_none());
 assert!(issuer.host_turn(|cx|cx.with_original_retirement(|cx|owner.take(&mut output,cx))).unwrap());
 assert_eq!(output.unwrap().unwrap_err(),vec![0,255,42,128]);
 assert!(owner.is_empty());drop(owner);foreign.retire_host().unwrap();issuer.retire_host().unwrap();
}
