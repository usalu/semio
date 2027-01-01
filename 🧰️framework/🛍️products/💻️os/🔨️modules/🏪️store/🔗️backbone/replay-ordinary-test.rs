//! 🧪️ The admission loan stays closed until one complete original row is validated.
use super::*;
use crate::{BackboneMessage,OpBinary};
use semio_framework_value::{RetainedCloneGrant,retirement::controlled::ControlledRetirement};
struct IssuedFrame<'a>{bytes:&'a [u8],authority:(u64,u64)}
impl RetainedWireByteSource for IssuedFrame<'_>{fn original_source_identity(&self)->OriginalWireSourceIdentity{OriginalWireSourceIdentity{address:self.bytes.as_ptr() as usize,extent:self.bytes.len(),range_start:0,authority:Some(self.authority)}}fn byte_at(&self,index:usize)->Option<u8>{self.bytes.get(index).copied()}fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>{self.bytes.get(start..start.checked_add(length)?)}}
impl crate::replay_source::ReplayFrameInput for IssuedFrame<'_>{fn lookup_work(&self)->u64{1}}
fn funded<R>(operation:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{semio_framework_value::AuthoringWallet::new(grant(),1<<20).run_invoked(grant(),1<<20,|outer|{let mut effect=outer.reborrow(grant(),1<<20).unwrap();operation(&mut effect)}).unwrap().unwrap().output}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn assert_retirement_turn<T, E: std::fmt::Debug>(poll: semio_framework_value::RetainedWorkPoll<T, E>) {
    if let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll { turn.result.unwrap(); }
}
fn retire<T:semio_framework_value::retirement::RetireOwned>(owner:T){let mut close=ControlledRetirement::retain(owner);for _ in 0..100000{if close.terminal_is_empty(){return}assert_retirement_turn(funded(|effect|close.step(4096,effect)));}panic!("admission did not retire")}
fn atomic_frame(original:&MutationEnvelope)->Vec<u8>{
 use semio_os_spr::atomic_group::{AtomicBackboneSender,AtomicBackbonePart,AtomicBackboneSections,ATOMIC_EDIT_PREFIX_BYTES};
 let mut row=original.clone();row.transaction.as_mut().unwrap().tool="app#original-media".into();let mut prefix=[0;ATOMIC_EDIT_PREFIX_BYTES];let length=AtomicBackboneSender::edit_prefix("edit-1",&mut prefix).unwrap();let mut logical=prefix[..length].to_vec();logical.extend_from_slice(&semio_os_spr::encode_envelopes(std::slice::from_ref(&row)));retire(row);
 let mut sender=AtomicBackboneSender::begin(&logical).unwrap();let mut frame=None;for _ in 0..1000{if frame.is_some(){break}funded(|effect|sender.advance(&logical,&mut frame,effect)).unwrap();}let frame=frame.expect("complete physical atomic frame");assert!(sender.terminal_is_empty());let(part,_)=AtomicBackbonePart::parse(&frame).unwrap();let mut sections=AtomicBackboneSections::new(part.key).unwrap();let mut input=Some(semio_os_spr::CausalPayload::try_from_slice(&frame).unwrap());funded(|effect|sections.admit(part,&mut input,effect)).unwrap();assert!(input.is_none());let mut digest=sections.complete().unwrap();let verified=loop{let (verified,_)=funded(|effect|digest.advance(&sections,4096,effect)).unwrap();if let Some(verified)=verified{break verified}};let verified=semio_os_spr::decode_verified_atomic_backbone_at_document(&verified,&original.document_id.0).unwrap();let (_,rows)=verified.into_parts();for row in rows{retire(row)}for _ in 0..10000{if sections.terminal_is_empty(){break}crate::test_effect::step(funded(|effect|sections.close(4096,effect)));}assert!(sections.terminal_is_empty());
 let wire=BackboneMessage::Mutations{envelopes:crate::original_outbox::OriginalBackboneMessageBytes::try_from_slice(&frame).unwrap()}.encode_op().unwrap();assert!(crate::atomic_transport::AtomicBackboneInbox::recognizes_hot(&wire));wire
}
#[test]
fn single_original_row_requires_exact_terminal_and_document_binding(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("replay-ordinary.json")).unwrap();let hex=include_str!("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();let source=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();let source=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&source).unwrap();let mut rows=semio_os_spr::decode_envelopes(&source).unwrap();let expected=rows.remove(0);for row in rows{retire(row)}
 for case in cases.as_array().unwrap(){let scenario=case["scenario"].as_str().unwrap();let mut wire=match scenario{"empty"=>BackboneMessage::from_envelopes(&[]).encode_op().unwrap(),"multi"=>BackboneMessage::from_envelopes(&[expected.clone(),expected.clone()]).encode_op().unwrap(),"atomic"=>atomic_frame(&expected),"trailing-body"=>{let mut body=semio_os_spr::encode_envelopes(std::slice::from_ref(&expected));body.push(0);BackboneMessage::Mutations{envelopes:crate::original_outbox::OriginalBackboneMessageBytes::try_from_slice(&body).unwrap()}.encode_op().unwrap()},_=>BackboneMessage::from_envelopes(std::slice::from_ref(&expected)).encode_op().unwrap()};if scenario=="trailing"{wire.push(0)}let document=if scenario=="wrong-document"{"wrong"}else{expected.document_id.0.as_str()};let source=IssuedFrame{bytes:&wire,authority:(1,1)};let admitted=funded(|effect|ReplayOrdinaryAdmission::admit(&source,document,Default::default(),effect));
 let mut owner=match admitted{Err(_)=>{assert!(!case["ready"].as_bool().unwrap(),"{scenario}");continue},Ok(None)=>panic!("admission unfunded"),Ok(Some((owner,_)))=>owner};assert!(funded(|effect|owner.ready(&source,document,effect)).unwrap().is_none());if scenario=="changed-authority"{let foreign=IssuedFrame{bytes:&wire,authority:(1,2)};assert!(funded(|effect|owner.advance(&foreign,document,effect)).is_err());}else if scenario=="cancel"{funded(|effect|owner.cancel(effect)).unwrap().unwrap();}else{for _ in 0..10000{if funded(|effect|owner.ready(&source,document,effect)).unwrap().is_some(){break}let result=funded(|effect|owner.advance(&source,document,effect));if result.is_err(){break}}}let ready=funded(|effect|owner.ready(&source,document,effect)).unwrap();assert_eq!(ready.is_some(),case["ready"].as_bool().unwrap(),"{scenario}");if let Some((row,_))=ready{assert_eq!(row,&expected)}let mut close=owner.retire();for _ in 0..100000{if close.terminal_is_empty(){break}assert_retirement_turn(funded(|effect|close.step(4096,effect)));}assert!(close.terminal_is_empty());
 }retire(expected);
}

#[test]
fn ordinary_admission_reborrows_the_real_sealed_large_source() {
 let hex=include_str!("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();
 let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
 let encoded=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
 let mut rows=semio_os_spr::decode_envelopes(&encoded).unwrap();let expected=rows.remove(0);for row in rows{retire(row)}
 let wire=BackboneMessage::from_envelopes(std::slice::from_ref(&expected)).encode_op().unwrap();
 let mut first=Box::new(crate::replay_large_source::ReplayLargeFrameSource::new(wire.len(),17).unwrap());
 let mut second=Box::new(crate::replay_large_source::ReplayLargeFrameSource::new(wire.len(),17).unwrap());
 for source in [&mut first,&mut second]{let mut cursor=0;for _ in 0..10000{if cursor==wire.len(){break}funded(|effect|source.append(&wire,&mut cursor,effect)).unwrap();}assert_eq!(cursor,wire.len());funded(|effect|source.seal(effect)).unwrap().unwrap();}
 let doc=expected.document_id.0.as_str();let view=first.view().unwrap();
 let mut admission=funded(|effect|ReplayOrdinaryAdmission::admit(&view,doc,Default::default(),effect)).unwrap().unwrap().0;
 for _ in 0..10000 {
  let view=first.view().unwrap();
  if funded(|effect|admission.ready(&view,doc,effect)).unwrap().is_some(){break}
  let body=128;
  let quoted=admission.advance_demands(&view,body).unwrap();
  let work=admission.advance_work(&view,body).unwrap();
  let turn=semio_framework_value::AuthoringWallet::new(grant(),u128::from(work))
   .run(grant(),work,|effect|admission.advance(&view,doc,effect)).unwrap().unwrap().output.unwrap();
  assert!(turn.1.copied_bytes<=quoted.copy_bytes);
 }
 let view=first.view().unwrap();assert_eq!(funded(|effect|admission.ready(&view,doc,effect)).unwrap().unwrap().0,&expected);
 let other=second.view().unwrap();assert!(funded(|effect|admission.ready(&other,doc,effect)).is_err());
 let mut closed=admission.retire();for _ in 0..100000{if closed.terminal_is_empty(){break}assert_retirement_turn(funded(|effect|closed.step(4096,effect)));}assert!(closed.terminal_is_empty());
 for source in [&mut first,&mut second]{let(mut closed,_)=funded(|effect|source.take_retirement(effect)).unwrap().unwrap();for _ in 0..100000{if closed.terminal_is_empty(){break}assert_retirement_turn(funded(|effect|closed.step(4096,effect)));}assert!(closed.terminal_is_empty());assert!(source.terminal_is_empty());}
 retire(expected);
}

#[test]
fn paid_atomic_receiver_retains_verified_group_until_acceptance_and_closes() {
 use crate::atomic_transport::{AtomicVerifiedReceiver, AtomicEditAcceptance, AtomicFrameRefusal};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧩️receiver.json")).unwrap();
 let hex=include_str!("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();
 let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
 let encoded=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
 let mut rows=semio_os_spr::decode_envelopes(&encoded).unwrap();let expected=rows.remove(0);for row in rows{retire(row)}
 let mut wire=Some(atomic_frame(&expected));let mut receiver=AtomicVerifiedReceiver::new("bound",[9;32],expected.document_id.0.clone());
 let refusal=funded(|effect|receiver.offer(&"foreign",&mut wire,effect)).unwrap_err();assert_eq!(refusal,AtomicFrameRefusal::Scope);assert!(wire.is_some());
 let unfunded=funded(|effect|{let mut limit=grant();limit.maximum_copy_bytes=0;let mut narrow=effect.reborrow(limit,1).unwrap();receiver.offer(&"bound",&mut wire,&mut narrow)}).unwrap();
 assert!(unfunded.is_none());assert!(wire.is_some());
 let receipt=funded(|effect|receiver.offer(&"bound",&mut wire,effect)).unwrap().unwrap();
 assert!(receipt.copied_bytes>=std::mem::size_of::<crate::atomic_transport::AtomicGroupOrder<()>>());assert!(wire.is_none());
 for _ in 0..100000 {if receiver.ready().is_some(){break}funded(|effect|receiver.advance(effect)).unwrap();}
 assert_eq!(receiver.ready().unwrap().events().len(),fixture["verifiedEvents"].as_u64().unwrap() as usize);
 receiver.begin_close();for _ in 0..100000 {if receiver.original_frames_terminal(){break}funded(|effect|receiver.close_step(effect)).unwrap();}
 assert!(!receiver.terminal_is_empty());
 let verified=receiver.take_ready(AtomicEditAcceptance::RetryableArchive).unwrap();let(_,events)=verified.into_parts();for event in events{retire(event)}
 assert!(receiver.terminal_is_empty());retire(expected);
}

#[test]
fn paid_atomic_receiver_closes_a_pending_original_frame() {
 use crate::atomic_transport::AtomicVerifiedReceiver;
 let hex=include_str!("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();
 let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
 let encoded=semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&bytes).unwrap();
 let mut rows=semio_os_spr::decode_envelopes(&encoded).unwrap();let expected=rows.remove(0);for row in rows{retire(row)}
 let mut receiver=AtomicVerifiedReceiver::new(1,[1;32],expected.document_id.0.clone());let mut wire=Some(atomic_frame(&expected));assert!(funded(|effect|receiver.offer(&1,&mut wire,effect)).unwrap().is_some());receiver.begin_close();
 for _ in 0..100000 {if receiver.terminal_is_empty(){break}funded(|effect|receiver.close_step(effect)).unwrap();}
 assert!(receiver.terminal_is_empty());retire(expected);
}
