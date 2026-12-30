//! 🧪️ The decoded owner donates only its own pure wire under the native recipient.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
fn clock() -> Option<u64> { Some(1) }
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 64 * 1024 * 1024, maximum_capacity_bytes: 16 * 1024 * 1024, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 4096 } }
fn observed_turn<T>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<T,semio_framework_job::OriginalTurnFailure>)->T{
 let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(grant,decoder,run));
 let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));result.unwrap()
}
fn close_exchange(owner:&mut ControlledRetirement<OriginalCommandExchangeState>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
 let grant=cx.retained_grant();
 let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))? else{return Ok(())};
 let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|ValueError::invariant("exchange retirement remained pending"))?;
 if performed>turn.work{return Err(ValueError::invariant("exchange retirement work mismatch").into())}
 semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())
}
#[test]
fn actual_pure_wire_is_donated_and_bound_to_its_native_recipient() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️.json")).unwrap();
 let bytes:Vec<u8>=law["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();
 let mut owner=protocol::DecodedAppCommandOwner::new(protocol::AppCommand::PureCommand{seq:1,command:bytes.clone(),head:Vec::new()});
 let pointer=match owner.original_command().unwrap(){protocol::AppCommand::PureCommand{command,..}=>command.as_ptr(),_=>unreachable!()};
 let mut other=protocol::DecodedAppCommandOwner::new(protocol::AppCommand::PureCommand{seq:1,command:bytes.clone(),head:Vec::new()});
 let mut invalid=protocol::DecodedAppCommandOwner::new(protocol::AppCommand::ReadDocument{seq:1});
 let mut state=OriginalCommandExchangeState::empty();let stock=grant();
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(2027),Generation(1),stock,clock,600000000,10000000);
 caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();
 let denied=RetainedCloneGrant{maximum_items:0,..stock};
 observed_turn(&mut caller,&mut decoder,denied,|cx|{assert!(!state.admit_decoded_pure_wire(&mut owner,cx)?);Ok(())});
 assert!(state.pure_wire.is_none());
 observed_turn(&mut caller,&mut decoder,stock,|cx|{assert!(!state.admit_decoded_pure_wire(&mut owner,cx)?);Ok(())});
 assert!(state.pure_wire_preclaim.is_some());assert!(owner.original_command_mut().is_none()); assert!(owner.take_for_dispatch().is_none());
 observed_turn(&mut caller,&mut decoder,stock,|cx|{assert!(state.admit_decoded_pure_wire(&mut other,cx).is_err());Ok(())});
 for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|state.admit_decoded_pure_wire(&mut owner,cx)){break}assert!(index<99999);}
 let wire=state.pure_wire.as_ref().unwrap();assert_eq!(wire.bytes(),bytes.as_slice());assert_eq!(wire.bytes().as_ptr(),pointer);
 observed_turn(&mut caller,&mut decoder,stock,|cx|{assert!(state.admit_decoded_pure_wire(&mut other,cx).is_err());Ok(())});
 observed_turn(&mut caller,&mut decoder,stock,|cx|{assert!(state.admit_decoded_pure_wire(&mut invalid,cx).is_err());Ok(())});
 let mut foreign=caller.admitted_decoder();
 observed_turn(&mut caller,&mut foreign,stock,|cx|{assert!(state.admit_decoded_pure_wire(&mut owner,cx).is_err());Ok(())});
 let mut foreign_caller=OriginalJobFixtureCaller::admit(OperationId(9999),Generation(1),stock,clock,600000000,10000000);
 foreign_caller.retain_dispatch().unwrap();let mut foreign_source_decoder=foreign_caller.admitted_decoder();
 observed_turn(&mut foreign_caller,&mut foreign_source_decoder,stock,|cx|{assert!(state.admit_decoded_pure_wire(&mut owner,cx).is_err());Ok(())});
 while !foreign_source_decoder.terminal_is_empty(){foreign_caller.turn(stock,|cx|cx.with_original_retirement(|cx|foreign_source_decoder.close_on_source(cx))).unwrap();}
 foreign_caller.retire(stock);
 caller.cancel().cancel_now();
 observed_turn(&mut caller,&mut decoder,denied,|cx|cx.with_original_retirement(|cx|{assert!(!state.retire_pure_wire_admission(&mut owner,cx)?);Ok(())}));
 for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|state.retire_pure_wire_admission(&mut owner,cx))){break}assert!(index<99999);}
 let mut state=ControlledRetirement::new(state).unwrap_or_else(|_|panic!("exchange retirement"));
 for index in 0..100000 {if state.terminal_is_empty(){break}observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|close_exchange(&mut state,cx)));assert!(index<99999);}
 assert!(state.terminal_is_empty());
 for item in [&mut owner,&mut other,&mut invalid] {for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|item.close_original_step(cx))){break}assert!(index<99999);}}
 for decoder in [&mut decoder,&mut foreign] {while !decoder.terminal_is_empty(){caller.turn(stock,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}}
 caller.retire(stock);
}

#[test]
fn interrupted_pure_wire_admission_retains_the_original_until_paid_close() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️.json")).unwrap();
 for cut in law["cancelAfter"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as usize) {
  let mut owner=protocol::DecodedAppCommandOwner::new(protocol::AppCommand::PureCommand{seq:2,command:vec![5;4096],head:Vec::new()});
  let mut state=OriginalCommandExchangeState::empty();let stock=grant();
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(2028),Generation(1),stock,clock,600000000,10000000);
  caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();
  for _ in 0..cut {observed_turn(&mut caller,&mut decoder,stock,|cx|state.admit_decoded_pure_wire(&mut owner,cx));}
  caller.cancel().cancel_now();
  let denied=RetainedCloneGrant{maximum_items:0,..stock};
  observed_turn(&mut caller,&mut decoder,denied,|cx|cx.with_original_retirement(|cx|{assert!(!state.retire_pure_wire_admission(&mut owner,cx)?);Ok(())}));
  for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|state.retire_pure_wire_admission(&mut owner,cx))){break}assert!(index<99999);}
  let mut state=ControlledRetirement::new(state).unwrap_or_else(|_|panic!("exchange retirement"));
  for index in 0..100000 {if state.terminal_is_empty(){break}observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|close_exchange(&mut state,cx)));assert!(index<99999);}
  assert!(state.terminal_is_empty());
  for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))){break}assert!(index<99999);}
  while !decoder.terminal_is_empty(){caller.turn(stock,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}
  caller.retire(stock);
 }
}

#[test]
fn non_pure_owner_is_refused_before_native_construction() {
 let mut owner=protocol::DecodedAppCommandOwner::new(protocol::AppCommand::ReadDocument{seq:3});
 let mut state=OriginalCommandExchangeState::empty();let stock=grant();
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(2029),Generation(1),stock,clock,600000000,10000000);
 caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();let mut failed=false;
 for index in 0..100000 {
  let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(stock,&mut decoder,|cx|state.admit_decoded_pure_wire(&mut owner,cx)));
  let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
  if result.is_err(){failed=true;break}assert!(index<99999);
 }
 assert!(failed);assert!(state.pure_wire.is_none());
 for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|state.retire_pure_wire_admission(&mut owner,cx))){break}assert!(index<99999);}
 assert!(state.pure_wire_preclaim.is_none());
 let mut state=ControlledRetirement::new(state).unwrap_or_else(|_|panic!("exchange retirement"));
 for index in 0..100000 {if state.terminal_is_empty(){break}observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|close_exchange(&mut state,cx)));assert!(index<99999);}
 for index in 0..100000 {if observed_turn(&mut caller,&mut decoder,stock,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))){break}assert!(index<99999);}
 while !decoder.terminal_is_empty(){caller.turn(stock,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}
 caller.retire(stock);
}
