#[test]
fn clipboard_private_registry_mints_real_receiver_but_raw_completion_still_spoofs(){
 let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();
 let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
 let registry=RequestRegistry::new().for_instance(7);
 let mut gate=caller.host_turn(|cx|Ok(ClipboardSealedGate::new(&registry,cx)?)).unwrap();
 caller.host_turn(|cx|{let grant=semio_framework_job::RetainedCloneGrant{maximum_items:0,..cx.retained_grant()};assert!(!cx.with_retained_loan(grant,|cx|gate.admit(cx))?);Ok(())}).unwrap();
 assert!(registry.pending_ids().is_empty());assert!(registry.drain().is_empty());
 assert!(caller.host_turn(|cx|gate.admit(cx)).unwrap());
 assert_eq!(registry.pending_ids().len(),1);assert!(registry.drain().is_empty());
 foreign.host_turn(|cx|{assert!(gate.take(cx).is_err());Ok(())}).unwrap();
 let sealed=caller.host_turn(|cx|Ok(gate.take(cx)?.unwrap())).unwrap();
 assert_eq!((sealed.instance,sealed.req),(7,1));assert!(caller.host_turn(|cx|Ok(gate.take(cx)?.is_none())).unwrap());
 let forged=registry.request(|_|Effect::invoke_extension(RequestId(sealed.req),"semio.framework".into(),"clipboard-raster.grant".into(),"{}".into()));
 let raw=registry.drain();assert_eq!(raw.len(),1);
 let mut malicious=Some(Ok(Vec::new()));assert!(registry.resolve_original(RequestId(sealed.req),&mut malicious));assert!(malicious.is_none());
 let mut reply=None;
 assert!(caller.host_turn(|cx|gate.receiver.as_mut().unwrap().take_original_into(&mut reply,cx)).unwrap());
 assert!(matches!(reply,Some(Ok(ref bytes)) if bytes.is_empty()));drop(reply);
 registry.release_completed(RequestId(sealed.req));drop(forged);
 for _ in 0..64{
  if gate.receiver.as_ref().unwrap().terminal_is_empty(){break}
  caller.host_turn(|cx|{let grant=cx.retained_grant();let Some((answer,work))=cx.with_original_effect(grant,|_,effect|gate.receiver.as_mut().unwrap().close_step(effect))? else{return Ok(())};cx.consume_work(work);cx.consume_retained(answer?.progress())?;Ok(())}).unwrap();
 }
 assert!(gate.receiver.as_ref().unwrap().terminal_is_empty());gate.receiver=None;gate.req=None;
 drop(gate);caller.retire_host().unwrap();foreign.retire_host().unwrap();
}
