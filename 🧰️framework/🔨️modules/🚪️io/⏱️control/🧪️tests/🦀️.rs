//! 🧭️ Foreign IO phases never create or observe an inactive native ledger.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
#[test]
fn original_snapshot_body_wallet_preserves_exact_authored_span_currencies(){
 use semio_framework_value::{RetainedCloneGrant,retained_clone::RetainedCloneProgress};
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let policy=&neutral["producer"];let grant:RetainedCloneGrant=serde_json::from_value(policy["walletGrant"].clone()).unwrap();let mut wallet=super::NativeSnapshotBodyWallet::new(grant);
 for row in policy["receipts"].as_array().unwrap(){let progress:RetainedCloneProgress=serde_json::from_value(row.clone()).unwrap();let demand=RetainedCloneGrant{maximum_items:progress.copied_items,maximum_copy_bytes:progress.copied_bytes,maximum_capacity_bytes:progress.retained_capacity_bytes,maximum_release_bytes:progress.released_bytes,maximum_depth:grant.maximum_depth};wallet.admit_frontier(demand).unwrap();wallet.record_progress(progress).unwrap();}
 assert_eq!(serde_json::to_value(wallet.remaining_grant()).unwrap(),policy["remainingGrant"]);let original=wallet.progress();
 for axis in 0..5{let mut denied=wallet.remaining_grant();match axis{0=>denied.maximum_items+=1,1=>denied.maximum_copy_bytes+=1,2=>denied.maximum_capacity_bytes+=1,3=>denied.maximum_release_bytes+=1,4=>denied.maximum_depth+=1,_=>unreachable!()}assert!(wallet.admit_frontier(denied).is_err());assert_eq!(wallet.progress(),original);}
 let excess=RetainedCloneProgress{copied_bytes:1,..Default::default()};assert!(wallet.record_progress(excess).is_err());assert_eq!(wallet.progress(),original.checked_add(excess).unwrap(),"a refused receipt still records its actual effects");
}
#[test]
fn original_snapshot_decoder_body_receipt_is_debited_before_cleanup_and_preserved_on_refusal(){
 use semio_framework_value::{retained_clone::RetainedCloneProgress, RetainedCloneGrant};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let text=fixture["copy"].as_str().unwrap();let policy=&fixture["producer"];
 let demand=RetainedCloneGrant{maximum_items:policy["items"].as_u64().unwrap()as usize,maximum_copy_bytes:policy["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:policy["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:policy["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:policy["depth"].as_u64().unwrap()as usize};
 for cancelled in [false,true]{
  let live=Cell::new(true);let mut callback=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|{if cancelled&&event.total==text.len()&&event.completed==text.len(){live.set(false)}live.get()};let mut recipient=NativeDecodeRetirementRecipient::new();let mut native=NativeDecodeControl::new(fixture["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();funded_decode(&mut native,fixture_grant(),|native|{let grant=fixture_grant();let pointer=Cell::new(std::ptr::null::<u8>());let measured=Cell::new(RetainedCloneProgress::default());let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);
  let result=owner.receive_legacy::<String,String,_>(|destination,native,body|super::native_snapshot_turn(|work|{
   let remaining=body.remaining_grant();assert_eq!(remaining.maximum_items,grant.maximum_items-1);assert!(remaining.maximum_capacity_bytes<grant.maximum_capacity_bytes);assert_eq!(remaining.maximum_depth,grant.maximum_depth-1);body.admit_frontier(demand)?;*destination=Some(String::new());
   work.performed();let copied=body.copy_text_into(native,text,destination.as_mut().unwrap(),demand.maximum_depth);let original=destination.as_ref().unwrap();measured.set(body.progress());copied?;pointer.set(original.as_ptr());Ok(destination.take().unwrap())
  }));
  assert!(result.work>=1);let progress=owner.progress();assert_eq!(owner.grant(),grant);let copied=&policy["retirementCopy"];let header=copied["headers"].as_array().unwrap().iter().find(|row|row["nativeWordBytes"].as_u64().unwrap()as usize==std::mem::size_of::<usize>()).unwrap();assert_eq!(std::mem::size_of::<Option<String>>(),header["headerBytes"].as_u64().unwrap()as usize);assert_eq!(measured.get().copied_bytes,copied["payloadBytes"].as_u64().unwrap()as usize);assert_eq!(copied["payloadBytes"].as_u64().unwrap()+header["intermediateRetirementBytes"].as_u64().unwrap()+copied["publicationHeaderCount"].as_u64().unwrap()*header["headerBytes"].as_u64().unwrap(),header["aggregateBytes"].as_u64().unwrap());assert_eq!(progress.copied_bytes,if cancelled{copied["cancelledBytes"].as_u64().unwrap()}else{header["aggregateBytes"].as_u64().unwrap()}as usize);assert!(progress.retained_capacity_bytes>=measured.get().retained_capacity_bytes);assert!(progress.fits(grant));drop(owner);
  if cancelled{let error=result.result.unwrap_err();assert_eq!(error.kind(),ValueRefusalKind::Canceled);assert_eq!(error.retained_progress(),progress);assert!(native.has_retirement_owner());live.set(true);while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}}
  else{let output=result.result.unwrap();assert_eq!(output.as_ptr(),pointer.get());assert_eq!(serde_json::to_value(&output).unwrap(),serde_json::to_value(text).unwrap());while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}assert!(!native.has_retirement_owner());let mut retirement=semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap_or_else(|_|unreachable!());while !retirement.terminal_is_empty(){retirement.step_with(grant).unwrap();}}
  });drop(native);assert!(!recipient.has_owner());
 }
}
use super::{IoRunControl,IoNativeDirection};
use semio_framework_value::{NativeEncodeControl, ValueRefusalKind, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::cell::Cell;
use semio_framework_value::{RetainedCloneProgress,OriginalRetirementFailure,RetainedCloneGrant as HGrant,RetainedCloneStep,RetainedWorkOutcome as HOutcome,RetainedWorkPoll as HPoll,retirement::{RetireOwned,controlled::ControlledRetirement}};
use semio_framework_value_native_owned::native_decoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalConstructionAuthority,OriginalConstructionRecipient,OriginalConstructionGrant,OriginalConstructionGrantComplete,OriginalConstructionAccept,OriginalConstructionAcceptComplete,OriginalSourceTurnIdentity};
use semio_framework_value_control_contract::NativeAllocationAuthority;
use semio_framework_value_testing_admission::{BankWallet,EffectBank,bank_run,driven};
pub(crate) struct ByRef<'a,R>(pub &'a mut R);
impl<R:OriginalConstructionRecipient> OriginalConstructionRecipient for ByRef<'_,R>{
 type Context<'t,'s>=R::Context<'t,'s> where 's:'t;
 fn validate_context<'t,'s>(&self,c:&Self::Context<'t,'s>)->Result<(),ValueError>where 's:'t{self.0.validate_context(c)}
 fn source_turn<'t,'s>(&self,c:&Self::Context<'t,'s>)->Option<OriginalSourceTurnIdentity>where 's:'t{self.0.source_turn(c)}
 fn submitted<'t,'s>(&self,c:&Self::Context<'t,'s>)->RetainedCloneProgress where 's:'t{self.0.submitted(c)}
 fn grant<'a,'t,'s>(&mut self,c:&mut Self::Context<'t,'s>,quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{self.0.grant(c,quote)}
 fn accept<'a,'t,'s>(&mut self,c:&mut Self::Context<'t,'s>,receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{self.0.accept(c,receipt)}
}
impl<R:OriginalWorkRecipient> OriginalWorkRecipient for ByRef<'_,R>{
 type Context<'t,'s>=R::Context<'t,'s> where 's:'t;
 fn validate_context<'t,'s>(&self,c:&Self::Context<'t,'s>)->Result<(),ValueError>where 's:'t{self.0.validate_context(c)}
 fn source_turn<'t,'s>(&self,c:&Self::Context<'t,'s>)->Option<OriginalSourceTurnIdentity>where 's:'t{self.0.source_turn(c)}
 fn admits<'r,'t,'s>(&mut self,c:&mut Self::Context<'t,'s>,quote:OriginalWorkQuote<'r>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'r>where 's:'t{self.0.admits(c,quote,observed,additional)}
 fn settle_partial<'r,'t,'s>(&mut self,c:&mut Self::Context<'t,'s>,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r>where 's:'t{self.0.settle_partial(c,check)}
 fn recover_partial<'r,'t,'s>(&mut self,c:&mut Self::Context<'t,'s>,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r>where 's:'t{self.0.recover_partial(c,check)}
}
pub(crate) struct Port<F>(pub F);
impl<F:FnMut(semio_framework_value_control_contract::NativeAllocationEvent)->Result<(),ValueError>> semio_framework_value_control_contract::NativeAllocationAuthorityPort for Port<F>{
 type Context<'turn,'source>=() where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&())->Result<(),ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'source:'turn{None}
 fn receive<'reply,'turn,'source>(&mut self,_:&mut (),event:semio_framework_value_control_contract::NativeAllocationEvent,reply:semio_framework_value_control_contract::NativeAllocationReply<'reply>)->Result<semio_framework_value_control_contract::NativeAllocationReplyComplete<'reply>,ValueError>where 'source:'turn{Ok(reply.complete((self.0)(event).map_err(Into::into)))}
 fn recover<'reply,'turn,'source>(&mut self,_:&mut (),_:semio_framework_value_control_contract::NativeAllocationEvent,reply:semio_framework_value_control_contract::NativeAllocationReply<'reply>)->Result<semio_framework_value_control_contract::NativeAllocationReplyComplete<'reply>,ValueError>where 'source:'turn{Ok(reply.pending())}
}
macro_rules! legacy_owner{($trait:ident,$owner:ident,$control:ident)=>{
/// 🪢️ Adapts the closure-returning receive shape onto the output-slot API.
pub(crate) trait $trait<'c>{
 fn receive_legacy<T:RetireOwned,O:RetireOwned,E:Into<super::NativeSnapshotFailure>>(&mut self,f:impl FnMut(&mut Option<T>,&mut $control<'_>,&mut super::NativeSnapshotBodyWallet)->HOutcome<O,E>)->HOutcome<O,super::NativeSnapshotFailure>;
 fn drive_legacy<T:RetireOwned,O:RetireOwned,E:Into<super::NativeSnapshotFailure>>(&mut self,cursor:&mut Option<T>,f:impl FnMut(&mut T,&mut $control<'_>,HGrant)->HOutcome<(Option<O>,semio_framework_value::RetainedCloneProgress),E>)->HOutcome<O,super::NativeSnapshotFailure>;
 fn nested_legacy<T:RetireOwned,O:RetireOwned,E:Into<super::NativeSnapshotFailure>>(&mut self,f:impl FnMut(&mut Option<T>,&mut super::$owner<'_,'c>)->HOutcome<O,E>)->HOutcome<O,super::NativeSnapshotFailure>;
}
impl<'o,'c> $trait<'c> for super::$owner<'o,'c>{
 fn receive_legacy<T:RetireOwned,O:RetireOwned,E:Into<super::NativeSnapshotFailure>>(&mut self,mut f:impl FnMut(&mut Option<T>,&mut $control<'_>,&mut super::NativeSnapshotBodyWallet)->HOutcome<O,E>)->HOutcome<O,super::NativeSnapshotFailure>{
  let mut output:Option<O>=None;
  let turn=self.receive::<T,O,super::NativeSnapshotFailure>(&mut output,&mut |slot,out,_marker,_unwind,native,body|{let turn=f(slot,native,body);HOutcome{work:turn.work,result:turn.result.map(|value|{*out=Some(value)}).map_err(Into::into)}});
  HOutcome{work:turn.work,result:turn.result.map(|_|output.take().expect("receive published its output"))}
 }
 fn drive_legacy<T:RetireOwned,O:RetireOwned,E:Into<super::NativeSnapshotFailure>>(&mut self,cursor:&mut Option<T>,mut f:impl FnMut(&mut T,&mut $control<'_>,HGrant)->HOutcome<(Option<O>,semio_framework_value::RetainedCloneProgress),E>)->HOutcome<O,super::NativeSnapshotFailure>{
  let mut output:Option<O>=None;
  let turn=self.drive_cursor::<T,O,super::NativeSnapshotFailure>(cursor,&mut output,&mut |cursor,out,_marker,_unwind,native,body|{let remaining=body.remaining_grant();let turn=f(cursor,native,remaining);let work=turn.work;match turn.result{Ok((value,progress))=>{let recorded=body.record_progress(progress);if let Some(value)=value{*out=Some(value)}HOutcome{work,result:recorded.map_err(Into::into)}},Err(error)=>HOutcome{work,result:Err(error.into())}}});
  HOutcome{work:turn.work,result:turn.result.map(|_|output.take().expect("cursor published its output"))}
 }
 fn nested_legacy<T:RetireOwned,O:RetireOwned,E:Into<super::NativeSnapshotFailure>>(&mut self,mut f:impl FnMut(&mut Option<T>,&mut super::$owner<'_,'c>)->HOutcome<O,E>)->HOutcome<O,super::NativeSnapshotFailure>{
  let mut output:Option<O>=None;
  let turn=self.receive_nested::<T,O,super::NativeSnapshotFailure>(&mut output,&mut |slot,out,_marker,_unwind,owner|{let turn=f(slot,owner);HOutcome{work:turn.work,result:turn.result.map(|value|{*out=Some(value)}).map_err(Into::into)}});
  HOutcome{work:turn.work,result:turn.result.map(|_|output.take().expect("nested receive published its output"))}
 }
}
}}
legacy_owner!(LegacyEncode,NativeSnapshotEncodeOwner,NativeEncodeControl);
legacy_owner!(LegacyDecode,NativeSnapshotDecodeOwner,NativeDecodeControl);
/// ♻️ Closes one typed cursor turn inside one genuine original effect, observing only the cursor action's allocations.
pub(crate) fn close_cursor<C:semio_framework_value::retirement::RetirementCursor+?Sized>(cursor:&mut C,grant:HGrant)->(semio_framework_value::retirement::RetirementStep,usize,usize){
 let mut bank=closing_bank(grant);let mut observed=None;
 settled(bank_run(&mut bank,grant,CLOSE_WORK,|effect|HPoll::Complete(invoke(effect,|effect|{
  let mut slot=None;
  let((),born,released)=semio_framework_trace_memory_testing::observe_backing(||{let reply=semio_framework_value_control_contract::OriginalEffectReply::borrow(&mut slot).unwrap();drop(cursor.close_into(grant.maximum_copy_bytes,effect,reply).unwrap());});
  observed=Some((slot.take().expect("cursor close recorded its reply").unwrap_or_else(|failure|semio_framework_value::retirement::RetirementStep::Failure(failure,0)),born,released));
  HOutcome{result:Ok::<(),ValueError>(()),work:effect.performed_work()}
 }))).0).result.unwrap();
 observed.expect("cursor close ran")
}
pub(crate) struct Open(pub HGrant,pub RetainedCloneProgress);
impl OriginalConstructionRecipient for Open{
 type Context<'t,'s>=() where 's:'t;
 fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
 fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
 fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.1}
 fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete(Ok(self.0))}
 fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let progress=receipt.progress();let result=self.1.checked_add(progress).map(|total|self.1=total);receipt.complete(result)}
}
macro_rules! funded{($name:ident,$control:ident)=>{
/// 🏦️ Lends one original Work stock and one open construction recipient to an existing native control for the whole run.
pub(crate) fn $name<R>(native:&mut $control<'_>,grant:HGrant,run:impl FnOnce(&mut $control<'_>)->R)->R{
 let mut work=semio_framework_value_testing_admission::finite_work(u64::MAX,None);let mut physical=OriginalConstructionAuthority::new(Open(grant,Default::default()));
 work.with_loan(&mut (),|wl|physical.with_loan(&mut (),|cl|native.with_work_recipient(wl,|native|native.with_construction_recipient(cl,|native|Ok::<_,ValueError>(run(native)))))).unwrap().unwrap().unwrap()
}
}}
funded!(funded_encode,NativeEncodeControl);
funded!(funded_decode,NativeDecodeControl);
pub(crate) const CLOSE_WORK:u64=1<<20;
fn invoke<T>(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,call:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->T)->T{let mut call=Some(call);let mut out=None;semio_framework_value_control_contract::with_original_invocation(None,effect,&mut |effect|out=Some(call.take().expect("fixture invocation ran once")(effect))).unwrap();out.expect("fixture invocation ran")}
fn settled<T,E>(poll:HPoll<T,E>)->HOutcome<T,E>{match poll{HPoll::Complete(turn)=>turn,HPoll::Pending{..}=>panic!("fixture turn stayed pending")}}
pub(crate) fn closing_bank(grant:HGrant)->EffectBank{EffectBank::new(BankWallet::new(grant,CLOSE_WORK))}
/// ♻️ Closes one selected native recipient turn inside one genuine original effect.
pub(crate) trait CloseNative{fn close_native(&mut self,grant:HGrant)->HOutcome<RetainedCloneStep,OriginalRetirementFailure>;}
impl CloseNative for NativeDecodeControl<'_>{fn close_native(&mut self,grant:HGrant)->HOutcome<RetainedCloneStep,OriginalRetirementFailure>{if let Ok(Some(outcome))=self.with_retirement::<_,ValueError>(grant,|original|Ok(original.requires_original_birth().then(||settled(original.close_original_birth_step(grant))))){return outcome}let mut bank=closing_bank(grant);settled(bank_run(&mut bank,grant,CLOSE_WORK,|effect|HPoll::Complete(invoke(effect,|effect|settled(self.close_retirement_recipient(grant.maximum_copy_bytes,effect))))).0)}}
impl CloseNative for NativeEncodeControl<'_>{fn close_native(&mut self,grant:HGrant)->HOutcome<RetainedCloneStep,OriginalRetirementFailure>{let mut bank=closing_bank(grant);settled(driven::<OriginalRetirementFailure>(&mut bank,grant,CLOSE_WORK,|effect,reply,recover|if recover{self.recover_close_retirement_recipient_into(grant.maximum_copy_bytes,effect,reply)}else{self.close_retirement_recipient_into(grant.maximum_copy_bytes,effect,reply)}).0)}}
/// ♻️ Steps one typed owner inside one genuine original effect.
pub(crate) trait StepOwner{fn step_with(&mut self,grant:HGrant)->Result<RetainedCloneStep,OriginalRetirementFailure>;}
impl<T:RetireOwned> StepOwner for ControlledRetirement<T>{fn step_with(&mut self,grant:HGrant)->Result<RetainedCloneStep,OriginalRetirementFailure>{let mut bank=closing_bank(grant);settled(bank_run(&mut bank,grant,CLOSE_WORK,|effect|HPoll::Complete(invoke(effect,|effect|settled(self.step(grant.maximum_copy_bytes,effect))))).0).result}}
fn fixture_grant()->semio_framework_value::RetainedCloneGrant{let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();serde_json::from_value(neutral["cases"][0]["grant"].clone()).unwrap()}
#[test]
fn foreign_io_direction_observes_one_original_phase_and_refuses_the_opposite(){
 let decode_calls=Cell::new(0);let mut progress=|_|{decode_calls.set(decode_calls.get()+1);true};let mut original=NativeDecodeControl::new(3,&mut progress);let mut io=IoRunControl::decoding(&mut original,fixture_grant());io.checkpoint().unwrap();io.decode().unwrap().copy_text("雪").unwrap();assert_eq!(io.encode().err().unwrap().kind,ValueRefusalKind::UnsupportedOwner);assert_eq!(io.direction(),IoNativeDirection::Decode);io.checkpoint().unwrap();drop(io);assert_eq!(original.owned_bytes(),3);assert_eq!(decode_calls.get(),4);
 let calls=Cell::new(0);let mut progress=|_|{calls.set(calls.get()+1);true};let mut original=NativeEncodeControl::new(3,&mut progress);let mut io=IoRunControl::encoding(&mut original,fixture_grant());io.checkpoint().unwrap();io.encode().unwrap().copy_text("雪").unwrap();assert_eq!(io.decode().err().unwrap().kind,ValueRefusalKind::UnsupportedOwner);assert_eq!(io.direction(),IoNativeDirection::Encode);drop(io);assert_eq!(original.owned_bytes(),3);assert!(calls.get()>0);
}
#[test]
fn original_native_io_phase_transition_finishes_previous_lifetime_before_observing_next(){
 let decode_allowed=Cell::new(true);let encode_calls=Cell::new(0);let mut decode_progress=|_|decode_allowed.get();let mut encode_progress=|_|{encode_calls.set(encode_calls.get()+1);true};let mut decode=NativeDecodeControl::new(3,&mut decode_progress);let mut encode=NativeEncodeControl::new(3,&mut encode_progress);let mut io=IoRunControl::new(&mut decode,&mut encode,fixture_grant());io.decode().unwrap().copy_text("雪").unwrap();decode_allowed.set(false);assert_eq!(io.encode().err().unwrap().kind,ValueRefusalKind::Canceled);assert_eq!(io.direction(),IoNativeDirection::Decode);assert_eq!(encode_calls.get(),0);decode_allowed.set(true);io.encode().unwrap().copy_text("雪").unwrap();assert_eq!(io.direction(),IoNativeDirection::Encode);drop(io);assert_eq!(decode.owned_bytes(),3);assert_eq!(encode.owned_bytes(),3);
}

#[test]
fn native_snapshot_encode_owner_preserves_independent_grant_and_original_native_receipt(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let literal=&row["grant"];let grant=semio_framework_value::RetainedCloneGrant{maximum_items:literal["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:literal["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:literal["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:literal["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:literal["maximumDepth"].as_u64().unwrap()as usize};
  let events=std::cell::RefCell::new(Vec::new());let mut callback=|event:semio_framework_value::native_encoding::NativeEncodeProgress|{events.borrow_mut().push(event.owned_bytes);true};let maximum=fixture["nativeMaximumBytes"].as_u64().unwrap()as usize;let mut native=NativeEncodeControl::new(maximum,&mut callback);native.charge(fixture["initialBytes"].as_u64().unwrap()as usize).unwrap();events.borrow_mut().clear();
  let pointer=&native as *const _;let mut owner=super::NativeSnapshotEncodeOwner::new(&mut native,grant);assert_eq!(owner.grant(),grant);assert_eq!(owner.native()as *const _,pointer);let copied=owner.native().copy_text(fixture["copy"].as_str().unwrap()).unwrap();assert_eq!(copied,fixture["copy"].as_str().unwrap());assert_eq!(owner.grant(),grant);drop(owner);assert_eq!(native.owned_bytes(),row["expectedNativeOwnedBytes"].as_u64().unwrap()as usize);assert_eq!(native.maximum_bytes(),maximum);assert_eq!(events.borrow().as_slice(),[7,10]);
 }
}

#[test]
fn native_snapshot_decode_owner_preserves_every_original_grant_currency_and_prefunded_receipt(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let grant:semio_framework_value::RetainedCloneGrant=serde_json::from_value(row["grant"].clone()).unwrap();let events=std::cell::RefCell::new(Vec::new());let mut progress=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|{events.borrow_mut().push(event.owned_bytes);true};let maximum=fixture["nativeMaximumBytes"].as_u64().unwrap()as usize;let mut original=NativeDecodeControl::new(maximum,&mut progress);original.charge(fixture["initialBytes"].as_u64().unwrap()as usize).unwrap();events.borrow_mut().clear();let pointer=&original as *const _;
  let mut io=IoRunControl::decoding(&mut original,grant);let mut owner=io.snapshot_decode().unwrap();assert_eq!(owner.grant(),grant);assert_eq!(owner.native()as *const _,pointer);assert_eq!(owner.native().copy_text(fixture["copy"].as_str().unwrap()).unwrap(),fixture["copy"].as_str().unwrap());assert_eq!(owner.grant(),grant);drop(owner);assert_eq!(io.snapshot_encode().err().unwrap().kind,ValueRefusalKind::UnsupportedOwner);drop(io);assert_eq!(original.owned_bytes(),row["expectedNativeOwnedBytes"].as_u64().unwrap()as usize);assert_eq!(original.maximum_bytes(),maximum);assert_eq!(events.borrow().as_slice(),[10,10]);
 }
}

#[test]
fn original_snapshot_encoder_returns_refused_retirement_and_commits_only_after_terminal_drain(){
 use semio_framework_value::native_encoding::NativeEncodeRetirementRecipient;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let text=fixture["copy"].as_str().unwrap();
 for refused in [false,true]{let mut recipient=NativeEncodeRetirementRecipient::new();let mut progress=|_|true;let mut native=NativeEncodeControl::new(fixture["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut progress);native.install_retirement_recipient(&mut recipient).unwrap();funded_encode(&mut native,fixture_grant(),|native|{let mut grant=fixture_grant();if refused{grant.maximum_copy_bytes=size_of::<Option<Vec<String>>>()+text.len()*2-1;}let mut owner=super::NativeSnapshotEncodeOwner::new(native,grant);let result=owner.receive_legacy::<Vec<String>,String,_>(|intermediate,native,_body|super::native_snapshot_turn(|work|{work.performed();*intermediate=Some(native.allocate_vec(1)?);work.performed();intermediate.as_mut().unwrap().push(native.copy_text(text)?);work.performed();Ok(native.copy_text(text)?)}));assert!(result.work>=3);drop(owner);if refused{assert!(result.result.is_err());assert!(native.has_retirement_owner());assert!(native.has_retirement_owner());while native.has_retirement_owner(){native.close_native(fixture_grant()).result.unwrap();}}else{assert_eq!(serde_json::to_value(result.result.unwrap()).unwrap(),serde_json::to_value(text).unwrap());while native.has_retirement_owner(){native.close_native(fixture_grant()).result.unwrap();}assert!(!native.has_retirement_owner());}});drop(native);assert!(!recipient.has_owner());}
}

#[test]
fn returned_snapshot_retirement_keeps_original_allocation_port_during_physical_drain(){
 use semio_framework_value::native_encoding::{NativeEncodeRetirementRecipient,NativeAllocationRequest};
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let text=neutral["copy"].as_str().unwrap();let mut recipient=NativeEncodeRetirementRecipient::new();let ledger=std::sync::atomic::AtomicUsize::new(0);let allocations=std::sync::atomic::AtomicUsize::new(0);let mut allocation=|request:NativeAllocationRequest|{assert_eq!(request.owned_bytes,ledger.load(std::sync::atomic::Ordering::Relaxed));ledger.store(request.next_owned_bytes,std::sync::atomic::Ordering::Relaxed);allocations.fetch_add(1,std::sync::atomic::Ordering::Relaxed);Ok(())};let mut progress=|_|true;let mut allocation_authority=NativeAllocationAuthority::new(Port(|event:semio_framework_value_control_contract::NativeAllocationEvent|match event{semio_framework_value_control_contract::NativeAllocationEvent::Admit(request)=>allocation(request),semio_framework_value_control_contract::NativeAllocationEvent::Quote(request)=>{assert_eq!(request.owned_bytes,ledger.load(std::sync::atomic::Ordering::Relaxed));Ok(())},semio_framework_value_control_contract::NativeAllocationEvent::Post{request,actual}=>{ledger.store(request.owned_bytes+actual,std::sync::atomic::Ordering::Relaxed);Ok(())},_=>Ok(())}));allocation_authority.with_send_loan(&mut (),|allocation_loan|{let mut native=NativeEncodeControl::new_forwarded(neutral["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut progress,allocation_loan);native.install_retirement_recipient(&mut recipient).unwrap();funded_encode(&mut native,fixture_grant(),|native|{let mut grant=fixture_grant();grant.maximum_copy_bytes=size_of::<Option<Vec<String>>>()+text.len()*2-1;let mut owner=super::NativeSnapshotEncodeOwner::new(native,grant);assert!(owner.receive_legacy::<Vec<String>,String,_>(|intermediate,native,_body|super::native_snapshot_turn(|work|{work.performed();*intermediate=Some(native.allocate_vec(1)?);work.performed();intermediate.as_mut().unwrap().push(native.copy_text(text)?);work.performed();Ok(native.copy_text(text)?)})).result.is_err());drop(owner);assert!(native.has_retirement_owner());let before=native.owned_bytes();let calls=allocations.load(std::sync::atomic::Ordering::Relaxed);while native.has_retirement_owner(){native.close_native(fixture_grant()).result.unwrap();assert_eq!(native.owned_bytes(),ledger.load(std::sync::atomic::Ordering::Relaxed));}assert_eq!(native.owned_bytes(),before);assert_eq!(allocations.load(std::sync::atomic::Ordering::Relaxed),calls);});drop(native);assert!(!recipient.has_owner());
}).unwrap();allocation_authority.into_port().ok().expect("original allocation authority settled");}

#[test]
fn original_snapshot_decoder_returns_partial_owner_and_drains_with_its_same_physical_port(){
 use semio_framework_value_native_owned::{native_decoding::NativeDecodeRetirementRecipient, native_decoding::NativeAllocationRequest};
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let text=neutral["copy"].as_str().unwrap();let mut recipient=NativeDecodeRetirementRecipient::new();let ledger=std::sync::atomic::AtomicUsize::new(0);let mut allocation=|request:NativeAllocationRequest|{assert_eq!(request.owned_bytes,ledger.load(std::sync::atomic::Ordering::Relaxed));ledger.store(request.next_owned_bytes,std::sync::atomic::Ordering::Relaxed);Ok(())};let mut progress=|_|true;let mut allocation_authority=NativeAllocationAuthority::new(Port(|event:semio_framework_value_control_contract::NativeAllocationEvent|match event{semio_framework_value_control_contract::NativeAllocationEvent::Admit(request)=>allocation(request),semio_framework_value_control_contract::NativeAllocationEvent::Quote(request)=>{assert_eq!(request.owned_bytes,ledger.load(std::sync::atomic::Ordering::Relaxed));Ok(())},semio_framework_value_control_contract::NativeAllocationEvent::Post{request,actual}=>{ledger.store(request.owned_bytes+actual,std::sync::atomic::Ordering::Relaxed);Ok(())},_=>Ok(())}));allocation_authority.with_send_loan(&mut (),|allocation_loan|{let mut native=NativeDecodeControl::new_forwarded(neutral["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut progress,allocation_loan);native.install_retirement_recipient(&mut recipient).unwrap();funded_decode(&mut native,fixture_grant(),|native|{let mut grant=fixture_grant();grant.maximum_copy_bytes=size_of::<Option<Vec<String>>>()+text.len()*2-1;let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);assert!(owner.receive_legacy::<Vec<String>,String,_>(|intermediate,native,_body|super::native_snapshot_turn(|work|{work.performed();*intermediate=Some(native.allocate_vec(1)?);work.performed();intermediate.as_mut().unwrap().push(native.copy_text(text)?);work.performed();Ok(native.copy_text(text)?)})).result.is_err());drop(owner);assert!(native.has_retirement_owner());let before=native.owned_bytes();while native.has_retirement_owner(){native.close_native(fixture_grant()).result.unwrap();assert_eq!(native.owned_bytes(),ledger.load(std::sync::atomic::Ordering::Relaxed));}assert!(native.owned_bytes()>before);});drop(native);assert!(!recipient.has_owner());
}).unwrap();allocation_authority.into_port().ok().expect("original allocation authority settled");}

#[test]
fn native_snapshot_paid_wallet_preserves_all_axes_and_refused_receipt(){
 use semio_framework_value::{RetainedCloneGrant,retained_clone::RetainedCloneProgress};
 let grant=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:8,maximum_capacity_bytes:64,maximum_release_bytes:64,maximum_depth:4};
 let mut callback=|_|true;let mut native=NativeEncodeControl::new(1024,&mut callback);let mut owner=super::NativeSnapshotEncodeOwner::new(&mut native,grant);
 let first=RetainedCloneProgress{copied_items:1,copied_bytes:8,retained_capacity_bytes:64,released_bytes:0};
 owner.record_progress(first).unwrap();assert_eq!(owner.progress(),first);
 let remaining=owner.remaining_grant();assert_eq!(remaining,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:64,maximum_depth:4});
 for denied in [RetainedCloneProgress{copied_items:2,..Default::default()},RetainedCloneProgress{copied_bytes:1,..Default::default()},RetainedCloneProgress{retained_capacity_bytes:1,..Default::default()},RetainedCloneProgress{released_bytes:65,..Default::default()}]{let before=owner.progress();assert!(owner.record_progress(denied).is_err());assert_eq!(owner.progress(),before.checked_add(denied).unwrap(),"a refused receipt still records its actual effects");}
 drop(owner);let mut owner=super::NativeSnapshotEncodeOwner::new(&mut native,grant);owner.record_progress(first).unwrap();assert_eq!(owner.remaining_grant(),remaining);
 let second=RetainedCloneProgress{copied_items:1,copied_bytes:0,retained_capacity_bytes:0,released_bytes:64};owner.record_progress(second).unwrap();
 let expected:RetainedCloneProgress=serde_json::from_str(r#"{"copiedItems":2,"copiedBytes":8,"retainedCapacityBytes":64,"releasedBytes":64}"#).unwrap();
 assert_eq!(owner.progress(),expected);assert_eq!(owner.remaining_grant(),RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:4});assert_eq!(owner.grant(),grant);assert_eq!(owner.native().owned_bytes(),0);
}

#[test]
fn native_snapshot_cursor_retains_paid_original_on_cancellation_and_commits_same_output(){
 use semio_framework_value::{native_encoding::NativeEncodeRetirementRecipient,retained_clone::RetainedCloneProgress};
 for cancelled in [false,true]{
  let live=Cell::new(true);let mut callback=|_|live.get();let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(1<<30,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();funded_encode(&mut native,fixture_grant(),|native|{
  let mut cursor=Some(Vec::<u8>::new());let grant=fixture_grant();let mut phase=false;let mut pointer=std::ptr::null();let mut owner=super::NativeSnapshotEncodeOwner::new(native,grant);
  let result=owner.drive_legacy(&mut cursor,|cursor,native,remaining|fixture_cursor_turn(|work|{
   if !phase{
    if remaining.maximum_copy_bytes<3||remaining.maximum_capacity_bytes<3{return(Err(semio_framework_value::ValueError::literal(ValueRefusalKind::OwnershipLimit,"test cursor physical frontier denied")),Default::default())}
    work.performed();match native.allocate_vec::<u8>(3){Ok(bytes)=>{*cursor=bytes;cursor.extend_from_slice("雪".as_bytes());pointer=cursor.as_ptr();phase=true;live.set(!cancelled);(Ok(None),RetainedCloneProgress{copied_items:1,copied_bytes:3,retained_capacity_bytes:cursor.capacity(),released_bytes:0})},Err(error)=>(Err(error),Default::default())}
   }else{work.performed();(Ok(Some(std::mem::take(cursor))),RetainedCloneProgress{copied_items:1,..Default::default()})}
  }));
  assert!(result.work>=1);let progress=owner.progress();assert_eq!(owner.grant(),grant);assert!(progress.fits(grant));assert!(progress.retained_capacity_bytes>=3);let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let copied=&neutral["producer"]["cursorRetirementCopy"];let header=copied["headers"].as_array().unwrap().iter().find(|row|row["nativeWordBytes"].as_u64().unwrap()as usize==std::mem::size_of::<usize>()).unwrap();assert_eq!(std::mem::size_of::<Option<Vec<u8>>>(),header["headerBytes"].as_u64().unwrap()as usize);assert_eq!(copied["payloadBytes"].as_u64().unwrap()+(copied["cursorHandoffHeaderCount"].as_u64().unwrap()+copied["publicationHeaderCount"].as_u64().unwrap())*header["headerBytes"].as_u64().unwrap()+header["intermediateRetirementBytes"].as_u64().unwrap(),header["aggregateBytes"].as_u64().unwrap());assert_eq!(progress.copied_bytes,if cancelled{copied["cancelledBytes"].as_u64().unwrap()+copied["cancelledHeaderCount"].as_u64().unwrap()*header["headerBytes"].as_u64().unwrap()}else{header["aggregateBytes"].as_u64().unwrap()}as usize);drop(owner);assert!(cursor.is_none());
  if cancelled{let error=result.result.unwrap_err();assert_eq!(error.kind(),ValueRefusalKind::Canceled);assert_eq!(error.retained_progress(),progress);assert!(native.has_retirement_owner());live.set(true);while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}}
  else{let output=result.result.unwrap();assert_eq!(output.as_ptr(),pointer);assert_eq!(serde_json::to_value(&output).unwrap(),serde_json::to_value("雪".as_bytes()).unwrap());while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}assert!(!native.has_retirement_owner());let mut retirement=semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap_or_else(|_|unreachable!());while !retirement.terminal_is_empty(){retirement.step_with(grant).unwrap();}}
  });drop(native);assert!(!recipient.has_owner());
 }
}

#[test]
fn original_io_snapshot_receiving_wallet_survives_short_owner_reborrows(){
 use semio_framework_value::native_encoding::NativeEncodeRetirementRecipient;
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let grant=fixture_grant();let text=neutral["copy"].as_str().unwrap();let mut callback=|_|true;let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(neutral["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();funded_encode(&mut native,fixture_grant(),|native|{let mut io=IoRunControl::encoding(native,grant);
 let(delta,first)={let mut owner=io.snapshot_encode().unwrap();assert_eq!(serde_json::to_value(owner.receive_legacy::<Vec<String>,String,_>(|intermediate,native,_body|super::native_snapshot_turn(|work|{work.performed();*intermediate=Some(native.allocate_vec(1)?);work.performed();intermediate.as_mut().unwrap().push(native.copy_text(text)?);work.performed();Ok(native.copy_text(text)?)})).result.unwrap()).unwrap(),serde_json::to_value(text).unwrap());let delta=owner.progress();assert!(delta.copied_items>0);assert!(delta.retained_capacity_bytes>0);assert!(delta.released_bytes>0);while owner.native().has_retirement_owner(){let step=owner.native().close_native(fixture_grant()).result.unwrap();owner.record_progress(step.progress()).unwrap();}(delta,owner.progress())};
 let mut owner=io.snapshot_encode().unwrap();assert_eq!(owner.progress(),first);assert_eq!(owner.grant(),grant);let remaining=owner.remaining_grant();assert_eq!(remaining.maximum_items,grant.maximum_items-first.copied_items);assert_eq!(remaining.maximum_capacity_bytes,grant.maximum_capacity_bytes-first.retained_capacity_bytes);assert_eq!(remaining.maximum_release_bytes,grant.maximum_release_bytes-first.released_bytes);
 assert_eq!(owner.receive_legacy::<Vec<String>,String,_>(|intermediate,native,_body|super::native_snapshot_turn(|work|{work.performed();*intermediate=Some(native.allocate_vec(1)?);work.performed();intermediate.as_mut().unwrap().push(native.copy_text(text)?);work.performed();Ok(native.copy_text(text)?)})).result.unwrap(),text);assert_eq!(owner.progress(),first.checked_add(delta).unwrap());while owner.native().has_retirement_owner(){let step=owner.native().close_native(fixture_grant()).result.unwrap();owner.record_progress(step.progress()).unwrap();}drop(owner);drop(io);assert!(!native.has_retirement_owner());});drop(native);assert!(!recipient.has_owner());
}

#[test]
fn original_close_admission_refusals_preserve_actual_completed_progress(){
 use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep,admit_retained_clone_progress,admit_retained_clone_close};
 let progress:RetainedCloneProgress=serde_json::from_str(r#"{"copiedItems":2,"copiedBytes":8,"retainedCapacityBytes":64,"releasedBytes":64}"#).unwrap();let grant=fixture_grant();let error=admit_retained_clone_close(grant,RetainedCloneStep::Complete(progress),false,"original receipt law").unwrap_err();assert_eq!(error.kind,ValueRefusalKind::InvariantViolated);assert_eq!(serde_json::to_value(error.retained_progress()).unwrap(),serde_json::to_value(progress).unwrap());let mut denied=grant;denied.maximum_items=1;assert_eq!(admit_retained_clone_progress(denied,progress,"original receipt law").unwrap_err().retained_progress(),progress);
}

#[test]
fn original_nested_receiving_preserves_actual_child_in_one_original_recipient(){
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError};
 use std::sync::atomic::{AtomicUsize,Ordering};
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🪆️receiving/🔣️.json")).unwrap();let text=neutral["text"].as_str().unwrap();let grant:RetainedCloneGrant=serde_json::from_value(neutral["grant"].clone()).unwrap();let maximum=neutral["nativeMaximumBytes"].as_u64().unwrap()as usize;
 macro_rules! receiving{($control:path,$recipient:path,$request:path,$owner:path,$copy:expr)=>{{for case in neutral["cases"].as_array().unwrap(){
  let live=Cell::new(true);let ledger=AtomicUsize::new(0);let events=AtomicUsize::new(0);let mut allocation=|request:$request|{assert_eq!(request.owned_bytes,ledger.load(Ordering::Relaxed));ledger.store(request.next_owned_bytes,Ordering::Relaxed);events.fetch_add(1,Ordering::Relaxed);Ok(())};let mut callback=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|{if case["cancelChild"].as_bool().unwrap()&&event.total==text.len()&&event.completed==text.len(){live.set(false)}live.get()};
  let mut recipient=<$recipient>::new();let mut allocation_authority=NativeAllocationAuthority::new(Port(|event:semio_framework_value_control_contract::NativeAllocationEvent|match event{semio_framework_value_control_contract::NativeAllocationEvent::Admit(request)=>allocation(request),semio_framework_value_control_contract::NativeAllocationEvent::Quote(request)=>{assert_eq!(request.owned_bytes,ledger.load(std::sync::atomic::Ordering::Relaxed));Ok(())},semio_framework_value_control_contract::NativeAllocationEvent::Post{request,actual}=>{ledger.store(request.owned_bytes+actual,std::sync::atomic::Ordering::Relaxed);Ok(())},_=>Ok(())}));allocation_authority.with_send_loan(&mut (),|allocation_loan|{let mut native=<$control>::new_forwarded(maximum,&mut callback,allocation_loan);native.install_retirement_recipient(&mut recipient).unwrap();funded_decode(&mut native,fixture_grant(),|native|{let mut owner=<$owner>::new(native,grant);let pointer=Cell::new(std::ptr::null::<u8>());
  let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||owner.nested_legacy::<String,String,_>(|parent,original|super::native_snapshot_turn(|work|{
   let scoped_events=Cell::new(0usize);let mut scoped=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|{assert_eq!(event.owned_bytes,ledger.load(Ordering::Relaxed));scoped_events.set(scoped_events.get()+1);live.get()};let child=work.take(original.scoped_native(maximum,&mut scoped,|original|original.receive_legacy::<String,String,_>(|slot,native,body|super::native_snapshot_turn(|work|{body.admit_frontier(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:text.len(),maximum_capacity_bytes:text.len(),maximum_release_bytes:0,maximum_depth:1})?;*slot=Some(String::new());work.performed();let copied=($copy)(text,slot.as_mut().unwrap(),native);let actual=slot.as_ref().unwrap();body.record_progress(RetainedCloneProgress{copied_items:1,copied_bytes:actual.len(),retained_capacity_bytes:actual.capacity(),released_bytes:0})?;copied?;pointer.set(actual.as_ptr());Ok(slot.take().unwrap())}))))?;assert!(scoped_events.get()>0);
   *parent=Some(child);if case["cancelParent"].as_bool().unwrap(){live.set(false);{work.performed();original.native().checkpoint()}?;}Ok(parent.take().unwrap())
  })));assert!(result.work>=1);let progress=owner.progress();assert!(progress.fits(grant));assert_eq!(owner.grant(),grant);drop(owner);assert!(born>=text.len());assert_eq!(native.owned_bytes(),ledger.load(Ordering::Relaxed));
  if case["published"].as_bool().unwrap(){let output=result.result.unwrap();assert_eq!(output.as_ptr(),pointer.get());assert_eq!(serde_json::to_value(&output).unwrap(),serde_json::to_value(text).unwrap());while native.has_retirement_owner(){native.close_native(grant).result.unwrap();assert_eq!(native.owned_bytes(),ledger.load(Ordering::Relaxed));}assert!(!native.has_retirement_owner());let mut returned=semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap();while !returned.terminal_is_empty(){let capacity=returned.next_capacity_byte_demand(grant.maximum_copy_bytes).unwrap();native.checkpoint().unwrap();native.charge(capacity).unwrap();returned.step_with(grant).unwrap();}}
  else{assert_eq!(result.result.unwrap_err().kind(),ValueRefusalKind::Canceled);assert_eq!(released,progress.released_bytes,"only actual originally funded child publication may release backing before parent refusal");if case["cancelChild"].as_bool().unwrap(){assert_eq!(released,0);}assert!(native.has_retirement_owner());live.set(true);while native.has_retirement_owner(){native.close_native(grant).result.unwrap();assert_eq!(native.owned_bytes(),ledger.load(Ordering::Relaxed));}}
  assert!(events.load(Ordering::Relaxed)>=2);});drop(native);assert!(!recipient.has_owner());
 }).unwrap();allocation_authority.into_port().ok().expect("original allocation authority settled");}}};}
 receiving!(semio_framework_value_native_owned::native_decoding::NativeDecodeControl,semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient,semio_framework_value_native_owned::native_decoding::NativeAllocationRequest,super::NativeSnapshotDecodeOwner,|text:&str,slot:&mut String,native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>|native.copy_text_into(text,slot));
}

#[test]
fn original_nested_cursor_receiving_keeps_materialized_child_and_original_port(){
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError};use std::sync::atomic::{AtomicUsize,Ordering};
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🪆️receiving/🔣️.json")).unwrap();let text=neutral["text"].as_str().unwrap();let grant:RetainedCloneGrant=serde_json::from_value(neutral["grant"].clone()).unwrap();let maximum=neutral["nativeMaximumBytes"].as_u64().unwrap()as usize;
 for case in neutral["cases"].as_array().unwrap(){let live=Cell::new(true);let ledger=AtomicUsize::new(0);let mut allocation=|request:semio_framework_value::native_encoding::NativeAllocationRequest|{assert_eq!(request.owned_bytes,ledger.load(Ordering::Relaxed));ledger.store(request.next_owned_bytes,Ordering::Relaxed);Ok(())};let mut callback=|event:semio_framework_value::native_encoding::NativeEncodeProgress|{if case["cancelChild"].as_bool().unwrap()&&event.total==text.len()&&event.completed==text.len(){live.set(false)}live.get()};let mut recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();let mut allocation_authority=NativeAllocationAuthority::new(Port(|event:semio_framework_value_control_contract::NativeAllocationEvent|match event{semio_framework_value_control_contract::NativeAllocationEvent::Admit(request)=>allocation(request),semio_framework_value_control_contract::NativeAllocationEvent::Quote(request)=>{assert_eq!(request.owned_bytes,ledger.load(std::sync::atomic::Ordering::Relaxed));Ok(())},semio_framework_value_control_contract::NativeAllocationEvent::Post{request,actual}=>{ledger.store(request.owned_bytes+actual,std::sync::atomic::Ordering::Relaxed);Ok(())},_=>Ok(())}));allocation_authority.with_send_loan(&mut (),|allocation_loan|{let mut native=semio_framework_value::NativeEncodeControl::new_forwarded(maximum,&mut callback,allocation_loan);native.install_retirement_recipient(&mut recipient).unwrap();funded_encode(&mut native,fixture_grant(),|native|{let mut owner=super::NativeSnapshotEncodeOwner::new(native,grant);let pointer=Cell::new(std::ptr::null::<u8>());
 let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||owner.nested_legacy::<String,String,_>(|parent,original|super::native_snapshot_turn(|work|{let mut cursor=Some(String::new());let output=work.take(original.drive_legacy(&mut cursor,|cursor,native,remaining|fixture_cursor_turn(|work|{let mut progress=RetainedCloneProgress::default();let result=native.scoped_stage(|native|{if remaining.maximum_items==0||remaining.maximum_copy_bytes<text.len()||remaining.maximum_capacity_bytes<text.len(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original cursor fixture producer admission"))}work.performed();native.begin_stage(text.len())?;work.performed();native.charge(text.len())?;work.performed();cursor.try_reserve_exact(text.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original cursor fixture allocation"))?;cursor.push_str(text);progress=RetainedCloneProgress{copied_items:1,copied_bytes:cursor.len(),retained_capacity_bytes:cursor.capacity(),released_bytes:0};work.performed();native.advance(text.len())?;pointer.set(cursor.as_ptr());Ok(Some(std::mem::take(cursor)))});(result,progress)})))?;assert!(cursor.is_none());*parent=Some(output);if case["cancelParent"].as_bool().unwrap(){live.set(false);{work.performed();original.native().checkpoint()}?}Ok(parent.take().unwrap())})));let progress=owner.progress();drop(owner);assert_eq!(native.owned_bytes(),ledger.load(Ordering::Relaxed));
 if result.result.is_err(){assert_eq!(released,progress.released_bytes);live.set(true);while native.has_retirement_owner(){native.close_native(grant).result.unwrap();assert_eq!(native.owned_bytes(),ledger.load(Ordering::Relaxed));}}
 if case["published"].as_bool().unwrap(){let output=result.result.unwrap();assert_eq!(output.as_ptr(),pointer.get());assert_eq!(serde_json::to_value(&output).unwrap(),serde_json::to_value(text).unwrap());let mut returned=semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap();while !returned.terminal_is_empty(){let capacity=returned.next_capacity_byte_demand(grant.maximum_copy_bytes).unwrap();native.checkpoint().unwrap();native.charge(capacity).unwrap();returned.step_with(grant).unwrap();}}else{assert_eq!(result.result.unwrap_err().kind(),ValueRefusalKind::Canceled);assert!(born>=text.len());}while native.has_retirement_owner(){native.close_native(grant).result.unwrap();assert_eq!(native.owned_bytes(),ledger.load(Ordering::Relaxed));}
 });drop(native);assert!(!recipient.has_owner());}).unwrap();allocation_authority.into_port().ok().expect("original allocation authority settled");}
}

#[test]
fn native_snapshot_body_octets_keep_actual_cancelled_backing_and_cumulative_authority(){
 use super::NativeSnapshotBodyWallet;
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,retirement::controlled::ControlledRetirement};
 let plain:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🪆️receiving/🔣️.json")).unwrap();let row=&plain["bodyCopy"];
 let source=row["text"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap()as usize).into_bytes();let cancel_at=row["cancelAt"].as_u64().unwrap()as usize;
 let normal:RetainedCloneGrant=serde_json::from_value(row["grant"].clone()).unwrap();let close:RetainedCloneGrant=serde_json::from_value(row["closeGrant"].clone()).unwrap();
 for denied in [RetainedCloneGrant{maximum_items:0,..normal},RetainedCloneGrant{maximum_copy_bytes:source.len()-1,..normal},RetainedCloneGrant{maximum_capacity_bytes:source.len()-1,..normal},RetainedCloneGrant{maximum_depth:0,..normal}]{
  let calls=Cell::new(0usize);let mut callback=|_|{calls.set(calls.get()+1);true};let mut native=NativeDecodeControl::new(row["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut callback);let mut wallet=NativeSnapshotBodyWallet::new(denied);let mut output=Vec::new();
  let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||wallet.copy_bytes_into(&mut native,&source,&mut output,1));assert!(result.is_err());assert_eq!((born,released),(0,0));assert_eq!((output.len(),output.capacity(),native.owned_bytes(),calls.get()),(0,0,0,0));assert_eq!(wallet.progress(),RetainedCloneProgress::default());assert_eq!(wallet.remaining_grant(),denied);
 }
 for cancelled in [false,true]{
  let reached=Cell::new((0usize,0usize));let mut callback=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|{if event.total==source.len(){reached.set((reached.get().0+1,event.completed));!cancelled||event.completed<cancel_at}else{true}};
  let mut native=NativeDecodeControl::new(row["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut callback);let mut wallet=NativeSnapshotBodyWallet::new(normal);let mut output=Vec::new();
  let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||wallet.copy_bytes_into(&mut native,&source,&mut output,1));let performed=wallet.progress();
  assert_eq!((born,released),(output.capacity(),0));assert_eq!(performed,RetainedCloneProgress{copied_items:1,copied_bytes:output.len(),retained_capacity_bytes:output.capacity(),released_bytes:0});assert!(performed.fits(normal));assert_eq!(output,source[..output.len()]);
  if cancelled{let error=result.unwrap_err();assert_eq!(error.kind,ValueRefusalKind::Canceled);assert_eq!(error.retained_progress(),performed);assert_eq!(output.len(),cancel_at);assert_eq!(reached.get(),(2,cancel_at));}else{result.unwrap();assert_eq!(output,source);}
  let pointer=output.as_ptr();let remaining=wallet.remaining_grant();assert_eq!(remaining.maximum_release_bytes,normal.maximum_release_bytes);assert_eq!(remaining.maximum_depth,normal.maximum_depth);
  let before=(output.len(),output.capacity(),native.owned_bytes(),reached.get());let(result,new_born,new_released)=semio_framework_trace_memory_testing::observe_backing(||wallet.copy_bytes_into(&mut native,&source,&mut output,1));assert_eq!(result.unwrap_err().kind,ValueRefusalKind::InvariantViolated);assert_eq!((new_born,new_released),(0,0));assert_eq!((output.as_ptr(),output.len(),output.capacity(),native.owned_bytes(),reached.get()),(pointer,before.0,before.1,before.2,before.3));assert_eq!(wallet.progress(),performed);
  let mut second=Vec::new();let(result,new_born,new_released)=semio_framework_trace_memory_testing::observe_backing(||wallet.copy_bytes_into(&mut native,&source,&mut second,1));assert_eq!(result.unwrap_err().kind,ValueRefusalKind::OwnershipLimit);assert_eq!((new_born,new_released),(0,0));assert_eq!((second.len(),second.capacity()),(0,0));assert_eq!(wallet.remaining_grant(),remaining);assert_eq!(native.owned_bytes(),before.2);
  drop(native);drop(callback);assert_eq!(serde_json::from_str::<Vec<u8>>(&serde_json::to_string(&output).unwrap()).unwrap(),source[..output.len()]);
  let(admitted,extra,freed)=semio_framework_trace_memory_testing::observe_backing(||ControlledRetirement::new(output));assert_eq!(freed,0);let mut owner=admitted.unwrap_or_else(|(error,_)|panic!("{error}"));let(mut allocated,mut retired)=(born+extra,0);
  for _ in 0..row["maximumTurns"].as_u64().unwrap(){if owner.terminal_is_empty(){break;}let(step,birth,release)=semio_framework_trace_memory_testing::observe_backing(||owner.step_with(close).unwrap());assert!(step.progress().fits(close));assert_eq!((birth,release),(step.progress().retained_capacity_bytes,step.progress().released_bytes));allocated+=birth;retired+=release;}
  assert!(owner.terminal_is_empty());assert_eq!(retired,allocated);assert_eq!(semio_framework_trace_memory_testing::observe_backing(||drop(owner)),((),0,0));
 }
}

#[test]
fn original_optional_and_deferred_child_receipts_share_one_existing_frontier(){
 use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, retirement::{RetireOwned, RetirementStep}};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
 struct OriginalField{text:String,pointer:usize}
 impl RetireOwned for OriginalField{type RetirementCursor=<String as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{assert_eq!(self.text.as_ptr()as usize,self.pointer,"original child receives the same payload backing");assert_eq!(self.text,"雪");self.text.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.text.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
 let neutral:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let law=&neutral["originalFieldChild"];let caller:RetainedCloneGrant=serde_json::from_value(law["grant"].clone()).unwrap();let row=law["headers"].as_array().unwrap().iter().find(|row|row["nativeWordBytes"].as_u64().unwrap()as usize==std::mem::size_of::<usize>()).unwrap();let header=row["headerBytes"].as_u64().unwrap()as usize;assert_eq!(std::mem::size_of::<OriginalField>(),header);assert_eq!(std::mem::size_of::<Option<OriginalField>>(),header);assert_eq!(std::mem::size_of::<String>(),row["stringHeaderBytes"].as_u64().unwrap()as usize);
 for optional in [false,true]{
  let source=law["payload"].as_str().unwrap().to_owned();assert_eq!(serde_json::to_value(&source).unwrap(),law["payload"]);let source_capacity=source.capacity();let original=source.as_ptr();let mut original_source=Some(OriginalField{text:source,pointer:original as usize});let born=if optional{original_source.retirement_birth_bytes().unwrap()}else{semio_framework_value::retirement::deferred_birth_bytes_for(original_source.as_ref().unwrap())};let mut accept=|_|true;let mut native=NativeDecodeControl::new(law["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut accept);native.charge(born).unwrap();let(cursor,actual,released)=semio_framework_trace_memory_testing::observe_backing(||if optional{Box::new(original_source.take().retirement_seed())as Box<dyn semio_framework_value::retirement::RetirementCursor>}else{Box::new(semio_framework_value::retirement::deferred(original_source.take().unwrap()))as Box<dyn semio_framework_value::retirement::RetirementCursor>});assert_eq!((actual,released),(born,0));let mut cursor=cursor;let handoff=row["replyHandoffCopyBytes"].as_u64().unwrap()as usize;assert_eq!(cursor.next_work_byte_demand().unwrap(),if optional{handoff}else{0},"the original field transfer is native metadata, copies no header and pays only the optional reply handoff");let denied=RetainedCloneGrant{maximum_items:0,..caller};let(step,allocated,released)=close_cursor(&mut cursor,denied);assert!(matches!(step,RetirementStep::BudgetExhausted));assert_eq!((allocated,released),(0,0));assert!(!cursor.terminal_is_empty());
  let child_birth=cursor.next_birth_bytes(header).unwrap();assert_eq!(child_birth,row["childBirthBytes"].as_u64().unwrap()as usize);native.charge(child_birth).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_framework_value_control_contract::invocation_extent(Default::default(),0).unwrap().0.maximum_copy_bytes,..caller};let(step,allocated,released)=close_cursor(&mut cursor,grant);let(mut child,progress)=match step{RetirementStep::ChildProgress(child,progress,_)=>(child,progress),other=>panic!("original field must return actual child and receipt in one admitted transfer, got {}",match other{RetirementStep::Pending(work)=>format!("Pending({work})"),RetirementStep::Progress(progress,work)=>format!("Progress({progress:?},{work})"),RetirementStep::Child(_)=>"Child".to_owned(),RetirementStep::Bytes(_)=>"Bytes".to_owned(),RetirementStep::ProcessedBytes(_)=>"ProcessedBytes".to_owned(),RetirementStep::Advanced=>"Advanced".to_owned(),RetirementStep::Failure(..)=>"Failure".to_owned(),RetirementStep::Complete(_)=>"Complete".to_owned(),RetirementStep::BudgetExhausted=>"BudgetExhausted".to_owned(),RetirementStep::ChildProgress(..)=>"ChildProgress".to_owned()})};assert!(optional||cursor.terminal_is_empty());for _ in 0..8{if cursor.terminal_is_empty(){break}let(step,allocated,released)=close_cursor(&mut cursor,grant);match step{RetirementStep::Progress(receipt,_)=>assert_eq!((allocated,released),(receipt.retained_capacity_bytes,receipt.released_bytes)),RetirementStep::Complete(_)|RetirementStep::Advanced=>assert_eq!(released,0),_=>panic!("original optional cursor kept an unexpected step after its child transfer")}}assert!(cursor.terminal_is_empty());assert!(progress.fits(grant));assert_eq!((allocated,released),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!((progress.copied_items,progress.copied_bytes,progress.retained_capacity_bytes),(1,handoff,child_birth));let mut copied=progress.copied_bytes-handoff;let mut freed=0;let mut turns=0;
  while !child.terminal_is_empty(){turns+=1;assert!(turns<=law["maximumTurns"].as_u64().unwrap()as usize);let birth=child.next_birth_bytes(law["workBytes"].as_u64().unwrap()as usize).unwrap();native.charge(birth).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:law["workBytes"].as_u64().unwrap()as usize+semio_framework_value_control_contract::invocation_extent(Default::default(),0).unwrap().0.maximum_copy_bytes,..caller};let(step,allocated,released)=close_cursor(&mut child,grant);assert_eq!(allocated,0);match step{RetirementStep::ProcessedBytes(bytes)=>{assert_eq!(released,0);copied+=bytes},RetirementStep::Bytes(bytes)=>{assert_eq!(released,bytes);freed+=bytes},RetirementStep::Advanced|RetirementStep::Complete(_)=>assert_eq!(released,0),RetirementStep::Progress(receipt,_)=>{assert_eq!(released,receipt.released_bytes);assert_eq!(receipt.retained_capacity_bytes,0);copied+=receipt.copied_bytes;freed+=receipt.released_bytes},other=>panic!("original scalar child lost its exact payload, got {}",match other{RetirementStep::Pending(work)=>format!("Pending({work})"),RetirementStep::Progress(progress,work)=>format!("Progress({progress:?},{work})"),RetirementStep::Child(_)=>"Child".to_owned(),RetirementStep::Failure(..)=>"Failure".to_owned(),RetirementStep::BudgetExhausted=>"BudgetExhausted".to_owned(),RetirementStep::ChildProgress(..)=>"ChildProgress".to_owned(),_=>"other".to_owned()})}}
  let(_,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||drop(child));assert_eq!(allocated,0);freed+=released;let(_,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||drop(cursor));assert_eq!(allocated,0);freed+=released;if !optional{assert_eq!(copied,row["childRetirementCopyBytes"].as_u64().unwrap()as usize,"native field retirement copies exactly its child header receipts and no payload");}assert_eq!(freed,source_capacity+born+child_birth);assert_eq!(native.owned_bytes(),born+child_birth);assert!(native.owned_bytes()<law["nativeMaximumBytes"].as_u64().unwrap()as usize);assert!(!original.is_null());
 }
}

#[test]
fn original_wallet_loans_settle_exact_prior_receipts_across_native_directions_and_refusal(){
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🎟️encode-owner/🔣️.json")).unwrap();let law=&fixture["walletLoan"];let grant:RetainedCloneGrant=serde_json::from_value(law["grant"].clone()).unwrap();let mut wallet=super::NativeSnapshotBodyWallet::new(grant);let original_wallet=&wallet as*const _;let enabled=Cell::new(true);let encode_calls=Cell::new(0);let decode_calls=Cell::new(0);let mut encode_observer=|_|{encode_calls.set(encode_calls.get()+1);enabled.get()};let mut decode_observer=|_|{decode_calls.set(decode_calls.get()+1);true};let mut encode=NativeEncodeControl::new(law["originalNativeMaximum"].as_u64().unwrap()as usize,&mut encode_observer);let mut decode=NativeDecodeControl::new(law["originalNativeMaximum"].as_u64().unwrap()as usize,&mut decode_observer);encode.charge(law["nativePriorEncode"].as_u64().unwrap()as usize).unwrap();decode.charge(law["nativePriorDecode"].as_u64().unwrap()as usize).unwrap();let mut destination=[0u8;8];let source=law["spans"][0].as_str().unwrap().as_bytes();
 let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||{
  let mut owner=wallet.snapshot_encode(&mut encode);assert_eq!(owner.grant(),grant);assert_eq!(owner.progress(),RetainedCloneProgress::default());owner.native().checkpoint()?;destination[..source.len()].copy_from_slice(source);owner.record_progress(RetainedCloneProgress{copied_items:1,copied_bytes:source.len(),..Default::default()})?;enabled.set(false);owner.native().checkpoint()
 });assert_eq!((born,released),(0,0));assert_eq!(result.unwrap_err().kind,ValueRefusalKind::Canceled);assert_eq!(wallet.progress().copied_bytes,3);assert_eq!(wallet.progress().copied_items,1);assert_eq!(&wallet as*const _,original_wallet);enabled.set(true);let source=law["spans"][1].as_str().unwrap().as_bytes();
 let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||{
  let mut owner=wallet.snapshot_decode(&mut decode);assert_eq!(owner.grant(),grant);assert_eq!(owner.progress().copied_bytes,3);assert_eq!(owner.remaining_grant().maximum_copy_bytes,5);owner.native().checkpoint()?;destination[3..].copy_from_slice(source);owner.record_progress(RetainedCloneProgress{copied_items:1,copied_bytes:source.len(),..Default::default()})?;let before=owner.progress();let excess=RetainedCloneProgress{copied_bytes:1,..Default::default()};assert!(owner.record_progress(excess).is_err());assert_eq!(owner.progress(),before.checked_add(excess).unwrap(),"a refused receipt still records its actual effects");Ok::<_,ValueError>(())
 });result.unwrap();assert_eq!((born,released),(0,0));assert_eq!(serde_json::to_value(wallet.remaining_grant()).unwrap(),law["remaining"]);assert_eq!(destination,"雪ABCDE".as_bytes());assert_eq!(&wallet as*const _,original_wallet);assert_eq!(encode.owned_bytes(),7);assert_eq!(decode.owned_bytes(),11);assert!(encode_calls.get()>0&&decode_calls.get()>0);
 let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||{let mut owner=wallet.snapshot_encode(&mut encode);assert_eq!(owner.remaining_grant().maximum_copy_bytes,0);owner.record_progress(RetainedCloneProgress{copied_bytes:1,..Default::default()})});assert!(result.is_err());assert_eq!((born,released),(0,0));assert_eq!(serde_json::to_value(wallet.remaining_grant()).unwrap(),law["remaining"]);
}

#[test]
fn original_typed_decode_cursor_retains_canceled_backing_and_exact_supplied_receipts(){
 use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError, retirement::controlled::ControlledRetirement};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 let law:serde_json::Value=serde_json::from_str(include_str!("../🛫️snapshot/🧪️tests/🧫️fixtures/🛬️cursor.json")).unwrap();let payload=law["payload"].as_str().unwrap().as_bytes();let grant:RetainedCloneGrant=serde_json::from_value(law["grant"].clone()).unwrap();let maximum=law["nativeMaximumBytes"].as_u64().unwrap()as usize;
 for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_capacity_bytes:0,..grant},RetainedCloneGrant{maximum_depth:1,..grant}]{
  let mut cursor=Some(payload.to_vec());let original=(cursor.as_ref().unwrap().as_ptr(),cursor.as_ref().unwrap().len(),cursor.as_ref().unwrap().capacity());let calls=Cell::new(0);let mut callback=|_|{calls.set(calls.get()+1);true};let mut recipient=NativeDecodeRetirementRecipient::new();let mut native=NativeDecodeControl::new(maximum,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();funded_decode(&mut native,fixture_grant(),|native|{let mut owner=super::NativeSnapshotDecodeOwner::new(native,denied);
  let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||owner.drive_legacy::<Vec<u8>,Vec<u8>,semio_framework_value::ValueError>(&mut cursor,|_,_,_|panic!("denied frame must not invoke producer")));assert_eq!(result.work,0);assert!(result.result.is_err());assert_eq!((born,released),(0,0));assert_eq!(owner.progress(),RetainedCloneProgress::default());drop(owner);assert_eq!((cursor.as_ref().unwrap().as_ptr(),cursor.as_ref().unwrap().len(),cursor.as_ref().unwrap().capacity()),original);assert_eq!((native.owned_bytes(),calls.get()),(0,0));assert!(!native.has_retirement_owner());
 });}
 for cut in law["cancelCuts"].as_array().unwrap().iter().map(|value|Some(value.as_u64().unwrap()as usize)).chain(std::iter::once(None)){
  let live=Cell::new(true);let calls=Cell::new(0usize);let mut callback=|_|{let turn=calls.get();calls.set(turn+1);if cut==Some(turn){live.set(false)}live.get()};let mut recipient=NativeDecodeRetirementRecipient::new();let mut native=NativeDecodeControl::new(maximum,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();funded_decode(&mut native,fixture_grant(),|native|{let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let mut cursor=Some(Vec::<u8>::new());let mut phase=false;let pointer=Cell::new(std::ptr::null());
  let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||owner.drive_legacy(&mut cursor,|cursor,native,remaining|fixture_cursor_turn(|work|{
   if phase{work.performed();return(Ok(Some(std::mem::take(cursor))),RetainedCloneProgress{copied_items:1,..Default::default()})}
   if remaining.maximum_items==0||remaining.maximum_depth==0||remaining.maximum_copy_bytes<payload.len()||remaining.maximum_capacity_bytes<payload.len(){return(Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original decoder cursor fixture admission")),Default::default())}
   work.performed();let result=native.copy_bytes_into(payload,cursor);let progress=RetainedCloneProgress{copied_items:usize::from(result.is_ok()||cursor.capacity()>0),copied_bytes:cursor.len(),retained_capacity_bytes:cursor.capacity(),released_bytes:0};pointer.set(cursor.as_ptr());phase=result.is_ok();(result.map(|_|None),progress)
  })));let progress=owner.progress();assert!(progress.fits(grant));assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));drop(owner);let mut allocated=born;let mut retired=released;
  match result.result{
   Ok(output)=>{assert!(cut.is_none()||live.get());assert!(cursor.is_none());assert_eq!(output.as_ptr(),pointer.get());assert_eq!(serde_json::to_value(&output).unwrap(),serde_json::to_value(payload).unwrap());let transfers=&law["headerTransfers"];assert_eq!(transfers["originalPayloadCopies"].as_u64().unwrap(),1);let intermediate=transfers["intermediateNativeWords"].as_u64().unwrap()as usize*std::mem::size_of::<usize>();let publication=transfers["publicationNativeWords"].as_u64().unwrap()as usize*std::mem::size_of::<usize>();assert_eq!(intermediate,std::mem::size_of::<Option<Vec<u8>>>());assert_eq!(publication,std::mem::size_of::<Option<Vec<u8>>>());assert_eq!(progress.copied_bytes,payload.len()+intermediate+transfers["intermediateRetirementBytes"][std::mem::size_of::<usize>().to_string()].as_u64().unwrap()as usize+publication);for _ in 0..grant.maximum_items{if !native.has_retirement_owner(){break;}let(step,birth,release)=semio_framework_trace_memory_testing::observe_backing(||native.close_native(grant).result.unwrap());assert_eq!((birth,release),(step.progress().retained_capacity_bytes,step.progress().released_bytes));allocated+=birth;retired+=release;}assert!(!native.has_retirement_owner());let(owner,birth,release)=semio_framework_trace_memory_testing::observe_backing(||ControlledRetirement::new(output));assert_eq!(release,0);allocated+=birth;let mut output=owner.unwrap_or_else(|_|panic!("intrinsic output supports controlled retirement"));for _ in 0..grant.maximum_items{if output.terminal_is_empty(){break;}let(step,birth,release)=semio_framework_trace_memory_testing::observe_backing(||output.step_with(grant).unwrap());assert_eq!((birth,release),(step.progress().retained_capacity_bytes,step.progress().released_bytes));allocated+=birth;retired+=release;}assert!(output.terminal_is_empty());assert_eq!(semio_framework_trace_memory_testing::observe_backing(||drop(output)),((),0,0));}
   Err(error)=>{assert_eq!(error.kind(),ValueRefusalKind::Canceled);assert_eq!(error.retained_progress(),progress);assert_eq!(native.has_retirement_owner(),progress!=RetainedCloneProgress::default());live.set(true);for _ in 0..grant.maximum_items{if !native.has_retirement_owner(){break;}let(step,birth,release)=semio_framework_trace_memory_testing::observe_backing(||native.close_native(grant).result.unwrap());assert_eq!((birth,release),(step.progress().retained_capacity_bytes,step.progress().released_bytes));allocated+=birth;retired+=release;}assert!(!native.has_retirement_owner());}
  }
  assert_eq!(allocated,retired);});drop(native);assert!(!recipient.has_owner());
 }
}

#[path="🧭️drive/🦀️.rs"]
mod rich_drive_tests;

fn fixture_cursor_turn<T>(operation:impl FnOnce(&mut super::NativeSnapshotWork)->(Result<T,semio_framework_value::ValueError>,semio_framework_value::RetainedCloneProgress))->semio_framework_value::RetainedWorkOutcome<(T,semio_framework_value::RetainedCloneProgress),super::NativeSnapshotFailure>{super::native_snapshot_turn(|work|{let(result,progress)=operation(work);result.map(|value|(value,progress)).map_err(|error|error.with_retained_progress(progress).into())})}

#[path="🧾️receipt/🦀️.rs"]
mod body_receipt_tests;


#[test]
fn encoder_effect_quote_posts_after_mutation_even_when_work_and_receipt_refuse(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let grant:RetainedCloneGrant=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{assert_eq!(grant,self.grant);self.submitted=self.submitted.checked_add(progress)?;Err(ValueError::literal(ValueRefusalKind::Canceled,"receipt refused"))})())}
 }
 let grant=fixture_grant();let mut recipient_grant=grant;recipient_grant.maximum_copy_bytes+=1;let mut physical=Physical{grant:recipient_grant,submitted:Default::default()};let mut work=semio_framework_value_testing_admission::finite_work(u64::MAX,Some("work refused"));let mut observe=|_|true;let mut native=NativeEncodeControl::new(64,&mut observe);let mut seen=RetainedCloneProgress::default();let mut slot=0u8;
 let mut physical_auth=OriginalConstructionAuthority::new(physical);let turn=work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotEncodeOwner::new(native,grant);let mut marker=super::NativeSnapshotEffectProgress::default();let mut unwind=None;let turn=owner.effect(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1,maximum_depth:1,..Default::default()},&mut marker,&mut unwind,&mut |performed,physical|{slot=7;*performed=true;*physical=RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()};Ok(())});seen=owner.progress();Ok::<_,ValueError>(turn)
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();
 assert_eq!(slot,7);assert_eq!(turn.work,1);let failure=turn.result.unwrap_err();assert_eq!(failure.work_refusal().unwrap().message.as_ref(),"work refused");assert_eq!(failure.receipt_refusal().unwrap().message.as_ref(),"receipt refused");assert_eq!(physical.submitted.copied_bytes,1);assert_eq!(seen.copied_bytes,1);
}

#[test]
fn decoder_effect_quote_denial_precedes_mutation_and_refusal_retains_effect(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let _g=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;Err(ValueError::literal(ValueRefusalKind::Canceled,"receipt refused"))})())}
 }
 for mode in 0..3{
  let admitted=mode==2;let grant=fixture_grant();let mut recipient_grant=grant;if mode==0{recipient_grant.maximum_items=0}let mut physical=Physical{grant:recipient_grant,submitted:Default::default()};let mut work=semio_framework_value_testing_admission::finite_work(if mode!=1{1_000_000}else{0},None);let mut observe=|_|true;let mut native=NativeDecodeControl::new(64,&mut observe);let mut body=super::NativeSnapshotBodyWallet::new(grant);let mut slot=0u8;
  let mut physical_auth=OriginalConstructionAuthority::new(physical);let turn=work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
   let quote=super::NativeSnapshotDecodeEffectQuote::decode(&mut body,native,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1,maximum_depth:1,..Default::default()});
   match quote{Err(error)=>Ok::<_,ValueError>(semio_framework_value::RetainedWorkOutcome{work:0,result:Err(error)}),Ok(quote)=>{slot=7;Ok(quote.post_decode(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()},Ok(())))}}
  })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();
  assert_eq!(turn.work,u128::from(admitted));assert_eq!(slot,if admitted{7}else{0});let failure=turn.result.unwrap_err();assert_eq!(physical.submitted.copied_bytes,usize::from(admitted));assert_eq!(body.progress().copied_bytes,usize::from(admitted));if admitted{assert_eq!(failure.receipt_refusal().unwrap().message.as_ref(),"receipt refused");}
 }
}

#[test]
fn cursor_handoff_quote_denial_keeps_the_original_cursor_with_its_caller(){
 use semio_framework_value::{ValueError,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress,quotes:usize}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{self.quotes+=1;let mut grant=self.grant;if self.quotes>1{grant.maximum_copy_bytes=0}Ok(grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let _g=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;Ok(())})())}
 }
 let grant=fixture_grant();let mut retirement=NativeDecodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let mut work=semio_framework_value_testing_admission::finite_work(1_000_000,None);let mut physical=Physical{grant,submitted:Default::default(),quotes:0};let mut cursor=Some(vec![1u8,2,3]);let pointer=cursor.as_ref().unwrap().as_ptr();
 let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let mut output=None;let turn=owner.drive_cursor::<Vec<u8>,Vec<u8>,ValueError>(&mut cursor,&mut output,&mut |_,_,_,_,_,_|panic!("denied cursor handoff cannot call the cursor"));assert_eq!(turn.work,1);assert!(turn.result.is_err());drop(owner);assert_eq!(cursor.as_ref().unwrap().as_ptr(),pointer);assert!(native.has_retirement_owner());
  while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}Ok::<_,ValueError>(())
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();assert_eq!(physical.quotes,3);assert_eq!(physical.submitted.copied_items,1);
}

#[test]
fn cursor_handoff_receipt_refusal_keeps_the_moved_original_in_the_retained_frame(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress,receipts:usize}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let _g=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;self.receipts+=1;if self.receipts==2{Err(ValueError::literal(ValueRefusalKind::Canceled,"cursor receipt refused"))}else{Ok(())}})())}
 }
 let grant=fixture_grant();let mut retirement=NativeDecodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let mut work=semio_framework_value_testing_admission::finite_work(1_000_000,None);let mut physical=Physical{grant,submitted:Default::default(),receipts:0};let mut cursor=Some(vec![1u8,2,3]);
 let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let mut output=None;let turn=owner.drive_cursor::<Vec<u8>,Vec<u8>,ValueError>(&mut cursor,&mut output,&mut |_,_,_,_,_,_|panic!("refused cursor receipt cannot call the cursor"));assert_eq!(turn.work,2);let failure=turn.result.unwrap_err();assert_eq!(failure.receipt_refusal().unwrap().message.as_ref(),"cursor receipt refused");assert_eq!(owner.progress().copied_bytes,std::mem::size_of::<Option<Vec<u8>>>());drop(owner);assert!(cursor.is_none());assert!(native.has_retirement_owner());
  while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}Ok::<_,ValueError>(())
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();assert_eq!(physical.receipts,2);assert_eq!(physical.submitted.copied_bytes,std::mem::size_of::<Option<Vec<u8>>>());
}

#[test]
fn frame_work_denial_performs_no_allocation_or_callback(){
 use semio_framework_value::{ValueError,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let _g=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;panic!("denied frame cannot submit physical progress")})())}
 }
 let grant=fixture_grant();let mut retirement=NativeDecodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let mut work=semio_framework_value_testing_admission::finite_work(0,None);let mut physical=Physical{grant,submitted:Default::default()};
 let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let mut output=None;let turn=owner.receive::<(),(),ValueError>(&mut output,&mut |_,_,_,_,_,_|panic!("denied frame cannot invoke callback"));assert_eq!(turn.work,0);assert!(turn.result.is_err());drop(owner);assert_eq!(native.owned_bytes(),0);assert!(!native.has_retirement_owner());Ok::<_,ValueError>(())
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();
}

#[test]
fn frame_work_post_refusal_still_publishes_its_actual_birth(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,native_encoding::NativeEncodeRetirementRecipient};
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress,first:Option<RetainedCloneProgress>}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let _g=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{if self.first.is_none(){self.first=Some(progress)}self.submitted=self.submitted.checked_add(progress)?;Ok(())})())}
 }
 let grant=fixture_grant();let mut retirement=NativeEncodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeEncodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let accepted=Cell::new(RetainedCloneProgress::default());let mut work=semio_framework_value_testing_admission::finite_work(u64::MAX,Some("frame work refused"));let mut physical=Physical{grant,submitted:Default::default(),first:None};
 let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotEncodeOwner::new(native,grant);let mut output=None;let ran=Cell::new(0);let turn=owner.receive::<(),(),ValueError>(&mut output,&mut |_,_,_,_,_,_|{ran.set(ran.get()+1);semio_framework_value::RetainedWorkOutcome{result:Ok::<(),ValueError>(()),work:0}});assert_eq!(ran.get(),1);assert_eq!(turn.work,2);assert_eq!(turn.result.unwrap_err().message(),"frame work refused");assert!(owner.progress().retained_capacity_bytes>0);accepted.set(owner.progress());drop(owner);assert!(native.has_retirement_owner());while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}Ok::<_,ValueError>(())
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();let first=physical.first.unwrap();assert_eq!((first.copied_items,first.copied_bytes,first.released_bytes),(1,0,0));assert!(first.retained_capacity_bytes>0);assert!(physical.submitted.retained_capacity_bytes>=accepted.get().retained_capacity_bytes);assert!(physical.submitted.copied_items>=accepted.get().copied_items);
}

#[test]
fn frame_slot_cancellation_does_not_charge_an_unborn_frame(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let _g=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;Ok(())})())}
 }
 let grant=fixture_grant();let mut retirement=NativeDecodeRetirementRecipient::new();let checks=Cell::new(0);let mut observe=|_|{checks.set(checks.get()+1);checks.get()<2};let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let mut work=semio_framework_value_testing_admission::finite_work(1_000_000,None);let mut physical=Physical{grant,submitted:Default::default()};
 let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let mut output=None;let turn=owner.receive::<(),(),ValueError>(&mut output,&mut |_,_,_,_,_,_|panic!("canceled frame cannot invoke callback"));assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap_err().kind(),ValueRefusalKind::Canceled);drop(owner);assert_eq!(native.owned_bytes(),0);assert_eq!(native.actual_work(),0);assert!(!native.has_retirement_owner());Ok::<_,ValueError>(())
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();assert_eq!(physical.submitted,RetainedCloneProgress::default());
}

#[test]
fn borrowed_producer_keeps_owned_input_in_caller_slot_on_preflight_refusal(){
 use semio_framework_value::{ValueError,RetainedWorkOutcome,retirement::controlled::ControlledRetirement};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 let grant=fixture_grant();let mut denied=grant;denied.maximum_items=0;let mut original=Some(String::from("borrowed producer 雪"));let pointer=original.as_ref().unwrap().as_ptr();let mut retirement=NativeDecodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();
 {
  let mut producer=|slot:&mut Option<String>,_:&mut Option<()>,_:&mut super::NativeSnapshotEffectProgress,_:&mut Option<super::NativeSnapshotFailure>,_:&mut NativeDecodeControl<'_>,_:&mut super::NativeSnapshotBodyWallet|{*slot=original.take();RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:0}};
  let mut owner=super::NativeSnapshotDecodeOwner::new(&mut native,denied);let mut output=None;let turn=owner.receive::<String,(),ValueError>(&mut output,&mut producer);assert_eq!(turn.work,0);assert!(turn.result.is_err());
 }
 assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);assert!(!native.has_retirement_owner());let mut close=ControlledRetirement::new(original.take().unwrap()).ok().unwrap();while !close.terminal_is_empty(){close.step_with(grant).unwrap();}
}

#[test]
fn borrowed_snapshot_producer_unwind_parks_its_populated_frame_for_paid_close(){
 use semio_framework_value::{ValueError,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{Ok(self.grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let grant:RetainedCloneGrant=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{assert_eq!(grant,self.grant);self.submitted=self.submitted.checked_add(progress)?;Ok(())})())}
 }
 let grant=fixture_grant();let mut retirement=NativeDecodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let mut work=semio_framework_value_testing_admission::finite_work(1_000_000,None);let mut physical=Physical{grant,submitted:Default::default()};let pointer=Cell::new(std::ptr::null::<u8>());let text="雪";
 let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
  let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);
  let mut producer=|slot:&mut Option<String>,_:&mut Option<()>,_:&mut super::NativeSnapshotEffectProgress,_:&mut Option<super::NativeSnapshotFailure>,native:&mut NativeDecodeControl<'_>,body:&mut super::NativeSnapshotBodyWallet|{
   let header=std::mem::size_of::<Option<String>>();let quote=super::NativeSnapshotDecodeEffectQuote::decode(body,native,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:header,maximum_depth:1,..Default::default()}).unwrap();*slot=Some(String::new());quote.post_decode(RetainedCloneProgress{copied_items:1,copied_bytes:header,..Default::default()},Ok(())).result.unwrap();
   body.copy_text_receiving(native,text,slot.as_mut().unwrap(),1).unwrap();pointer.set(slot.as_ref().unwrap().as_ptr());panic!("original producer unwind")
  };
  let mut output=None;let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||owner.receive::<String,(),ValueError>(&mut output,&mut producer)));assert!(panic.is_err());assert!(!pointer.get().is_null());assert!(owner.progress().copied_bytes>=std::mem::size_of::<Option<String>>()+text.len());drop(owner);assert!(native.has_retirement_owner());while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}Ok::<_,ValueError>(())
 })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();assert!(physical.submitted.copied_bytes>=std::mem::size_of::<Option<String>>()+text.len());
}

#[test]
fn publication_slot_keeps_original_output_when_post_refuses(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,retirement::controlled::ControlledRetirement};
 use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress,armed:std::sync::Arc<std::sync::atomic::AtomicBool>,posts:usize,mode:u8}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{let mut grant=self.grant;if self.mode==0&&self.armed.swap(false,std::sync::atomic::Ordering::SeqCst){grant.maximum_items=0}Ok(grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let grant:RetainedCloneGrant=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;self.posts+=1;if self.mode==1&&progress.copied_items==1&&progress.copied_bytes==std::mem::size_of::<Option<String>>()&&progress.retained_capacity_bytes==0&&progress.released_bytes==0{Err(ValueError::literal(ValueRefusalKind::Canceled,"publication receipt refused"))}else{assert_eq!(grant,self.grant);Ok(())}})())}
 }
 for mode in 0..3{
  let grant=fixture_grant();let mut retirement=NativeDecodeRetirementRecipient::new();let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);native.install_retirement_recipient(&mut retirement).unwrap();let mut work=semio_framework_value_testing_admission::finite_work(1_000_000,None);let armed=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));let physical=Physical{grant,submitted:Default::default(),armed:armed.clone(),posts:0,mode};let mut source=Some(String::from("owned publication 雪"));let pointer=source.as_ref().unwrap().as_ptr();let mut output=None;
  let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{
   let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let turn=owner.receive::<(),String,super::NativeSnapshotFailure>(&mut output,&mut |_,frame_output,_marker,_failure,native,body|{
    let quote=super::NativeSnapshotDecodeEffectQuote::decode(body,native,RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()}).unwrap();armed.store(true,std::sync::atomic::Ordering::SeqCst);*frame_output=source.take();quote.post_decode(RetainedCloneProgress{copied_items:1,..Default::default()},Ok(()))
   });assert_eq!(turn.result.is_ok(),mode==2);if mode==1{assert_eq!(turn.result.unwrap_err().receipt_refusal().unwrap().message.as_ref(),"publication receipt refused");}drop(owner);assert!(source.is_none());assert!(native.has_retirement_owner());while native.has_retirement_owner(){native.close_native(grant).result.unwrap();}Ok::<_,ValueError>(())
  })))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();
  if mode==0{assert!(output.is_none())}else{assert_eq!(output.as_ref().unwrap().as_ptr(),pointer);let mut owner=ControlledRetirement::new(output.take().unwrap()).ok().unwrap();while !owner.terminal_is_empty(){owner.step_with(grant).unwrap();}}
 }
}

#[test]
fn work_only_guard_commits_the_actual_effect_exactly_once_on_operation_refusal_and_unwind(){
 use semio_framework_value::{ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
 let grant=fixture_grant();
 for mode in 0..3{
  let mut observe=|_|true;let mut native=NativeEncodeControl::new(0,&mut observe);let mut bank=semio_framework_value_testing_admission::finite_work(u64::MAX,None);let mut performed=false;let mut failure=None;
  bank.with_loan(&mut (),|loan|native.with_work_recipient(loan,|native|{
   let quote=super::NativeSnapshotEncodeWorkQuote::reserve(native).unwrap();
   if mode==2{
    let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||quote.run(&mut performed,&mut failure,&mut |performed|{*performed=true;panic!("work effect unwind")})));assert!(panic.is_err());assert!(performed);assert!(failure.is_none());
   }else{
    let turn=quote.run(&mut performed,&mut failure,&mut |performed|{if mode==1{*performed=true;Err(ValueError::literal(ValueRefusalKind::InvalidValue,"operation refused"))}else{Ok(())}});assert_eq!(turn.work,u128::from(mode==1));if mode==1{let error=turn.result.unwrap_err();assert_eq!(error.message(),"operation refused");assert!(error.work_refusal().is_none());failure=Some(error)}else{turn.result.unwrap()}
   }
   assert_eq!(native.actual_work(),u128::from(mode!=0));Ok::<_,ValueError>(())
  })).unwrap().unwrap();
  if let Some(error)=failure.take(){let mut owner=ControlledRetirement::new(error).ok().unwrap();while !owner.terminal_is_empty(){owner.step_with(grant).unwrap();}}
 }
}

#[test]
fn original_owner_move_keeps_pointer_and_retains_post_refusal(){
 use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,retirement::controlled::ControlledRetirement};
 
 struct Physical{grant:RetainedCloneGrant,submitted:RetainedCloneProgress,mode:u8}
 impl OriginalConstructionRecipient for Physical{
  type Context<'t,'s>=() where 's:'t;
  fn validate_context<'t,'s>(&self,_:&())->Result<(),ValueError>where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 's:'t{None}
  fn submitted<'t,'s>(&self,_:&())->RetainedCloneProgress where 's:'t{self.submitted}
  fn grant<'a,'t,'s>(&mut self,_:&mut (),quote:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a>where 's:'t{quote.complete((||->Result<RetainedCloneGrant,ValueError>{let mut grant=self.grant;if self.mode==0{grant.maximum_items=0}Ok(grant)})())}
  fn accept<'a,'t,'s>(&mut self,_:&mut (),receipt:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a>where 's:'t{let grant:RetainedCloneGrant=receipt.grant();let progress:RetainedCloneProgress=receipt.progress();receipt.complete((||->Result<(),ValueError>{assert_eq!(grant,self.grant);self.submitted=self.submitted.checked_add(progress)?;if self.mode==1{Err(ValueError::literal(ValueRefusalKind::Canceled,"owner move receipt refused"))}else{Ok(())}})())}
 }
 let grant=fixture_grant();for mode in 0..3{
  let mut observe=|_|true;let mut native=NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);let mut work=semio_framework_value_testing_admission::finite_work(1_000_000,None);let mut physical=Physical{grant,submitted:Default::default(),mode};let mut source=Some(String::from("original metadata 雪"));let pointer=source.as_ref().unwrap().as_ptr();let mut output=None;let mut marker=super::NativeSnapshotEffectProgress::default();let mut unwind=None;
  let mut physical_auth=OriginalConstructionAuthority::new(physical);work.with_loan(&mut (),|loan|physical_auth.with_loan(&mut (),|ploan|native.with_work_recipient(loan,|native|native.with_construction_recipient(ploan,|native|{let mut owner=super::NativeSnapshotDecodeOwner::new(native,grant);let turn=owner.move_existing(&mut source,&mut output,&mut marker,&mut unwind);assert_eq!(turn.work,u128::from(mode!=0));assert_eq!(turn.result.is_ok(),mode==2);if mode==1{assert_eq!(turn.result.unwrap_err().receipt_refusal().unwrap().message.as_ref(),"owner move receipt refused");}Ok::<_,ValueError>(())})))).unwrap().unwrap().unwrap();let physical=physical_auth.into_recipient().ok().unwrap();
  assert!(unwind.is_none());let retained=if mode==0{assert!(output.is_none());source.take().unwrap()}else{assert!(source.is_none());output.take().unwrap()};assert_eq!(retained.as_ptr(),pointer);let mut close=ControlledRetirement::new(retained).ok().unwrap();while !close.terminal_is_empty(){close.step_with(grant).unwrap();}
 }
}
