#[test]
fn cold_fault_wire_matches_original_fault_semantics() {
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
 let fault=Fault::new(FaultOrigin::Plugin,"cold.test","naïve 🧬 \" quote");
 let expected=semio_framework_diagnostic::encode_fault_bytes(&fault);
 let mut window=[std::mem::MaybeUninit::<u8>::uninit();4096];let mut wire=actual_fault_wire::FaultWireCursor::new();
 for _ in 0..20000 { if wire.is_complete(){break} caller.host_turn(|cx|{let grant=cx.retained_grant();let turn=wire.advance_one(&fault,&mut window,grant);semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())}).unwrap(); }
 assert!(wire.is_complete());let bytes=wire.buffered_bytes(&window).unwrap();
 let got:serde_json::Value=serde_json::from_slice(bytes).unwrap();let oracle:serde_json::Value=serde_json::from_slice(&expected).unwrap();assert_eq!(got,oracle);
 println!("fault wire exact byte match: {}",bytes==expected);
 caller.host_turn(|cx|cx.with_original_retirement(|cx|{let turn=wire.close_step(cx.retained_grant());semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())})).unwrap();
 assert!(wire.terminal_is_empty());drop(wire);caller.retire_host().unwrap();
}

#[test]
fn cold_static_refusal_oracles() {
 for (code,message,expected) in [("plugin.cold-pair.guest-memory-ceiling","the guest's linear memory passed its refusal ceiling, so the document load is refused instead of allocated into an abort",early_refusals::GUEST_MEMORY),("plugin.cold-pair.load-stalled","the archive load made no progress across its idle-poll ceiling",early_refusals::LOAD_STALLED)] {
  let fault=Fault::new(FaultOrigin::Plugin,code,message);let actual=semio_framework_diagnostic::encode_fault_bytes(&fault);assert_eq!(actual,expected);let decoded:serde_json::Value=serde_json::from_slice(expected).unwrap();assert_eq!(decoded["code"],code);assert_eq!(decoded["message"],message);
 }
}
