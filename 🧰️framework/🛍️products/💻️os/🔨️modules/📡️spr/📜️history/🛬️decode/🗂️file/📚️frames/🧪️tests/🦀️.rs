use super::*;
use crate::test_retirement::{native_turn,NativeWorkWallet};
use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;

struct Authenticated<'a>(&'a [u8]);
impl RetainedWireByteSource for Authenticated<'_>{fn original_source_identity(&self)->OriginalWireSourceIdentity{OriginalWireSourceIdentity{authority:Some((1,2)),..self.0.original_source_identity()}}fn byte_at(&self,index:usize)->Option<u8>{self.0.get(index).copied()}fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>{self.0.get(start..start.checked_add(length)?)}}

#[test]
fn atomic_history_frame_fixture_binds_and_reads_one_byte_per_turn(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🧪️tests/🧫️atomic-record/🔣️.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let hex=case["hex"].as_str().unwrap();let bytes:Vec<u8>=hex.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
  let mut observer=|_|true;let mut retirement=NativeDecodeRetirementRecipient::new();let mut control=NativeDecodeControl::new(1<<20,&mut observer);control.install_retirement_recipient(&mut retirement).unwrap();
  let source=Authenticated(bytes.as_slice());let frame=RetainedHistorySourceFrame{source:source.original_source_identity(),control_identity:(control.ledger_identity(),control.retirement_recipient_identity()),start:0,end:bytes.len(),payload:(0,bytes.len()),kind:0x47,flags:protocol::wire::FRAME_FLAG_CRITICAL,raw_bytes:None};
  let mut wallet=NativeWorkWallet::new(10000,4096);let birth=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<RetainedAtomicHistoryFrame>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
  let admitted=native_turn(&mut control,&mut wallet,|native|native.with_effect(birth,4096,|native,effect|RetainedAtomicHistoryFrame::admit(&frame,&source,native,effect))).unwrap().unwrap();
  let mut reader=match admitted{Ok(Some((reader,_)))=>reader,Err(_)=>{assert!(!case["framing"].as_bool().unwrap());continue},_=>panic!("reader admission was denied")};
  let changed=bytes.clone();let replacement=Authenticated(changed.as_slice());assert!(reader.body(&replacement,&control).is_err());
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1+std::mem::size_of::<usize>()+std::mem::size_of::<bool>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};let mut valid=true;
  for index in 0..9{let result=native_turn(&mut control,&mut wallet,|native|native.with_effect(grant,4096,|native,effect|reader.step(&source,native,effect))).unwrap().unwrap();match result{Ok((done,progress))=>{assert_eq!(done,index==8);assert_eq!(progress.copied_bytes,1+std::mem::size_of::<usize>()+std::mem::size_of::<bool>())},Err(_)=>{valid=false;break}}}
  assert_eq!(valid,case["framing"].as_bool().unwrap());
  if valid{let body=reader.body(&source,&control).unwrap().unwrap();assert_eq!(body.original_source_identity().extent,bytes.len()-9);assert_eq!(body.byte_at(0),bytes.get(9).copied());drop(body);reader.cancel();assert!(reader.body(&source,&control).unwrap().is_none())}
  drop(control);assert!(retirement.terminal_is_empty());
 }
}

#[test]
fn atomic_history_frame_comes_from_verified_committed_stream(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let limits:HistoryReadLimits=serde_json::from_value(law["limits"].clone()).unwrap();
 let payload=[0x80,0,0x47,2,1,3,0,0,0,b'a',b'b',b'c'];
 let bytes=semio_framework_async::poll::resolve_ready(async{let options=protocol::format::WriteOptions{required_flags:protocol::REQUIRED_HASH_CHAIN,optional_flags:protocol::OPTIONAL_CANONICAL};let mut writer=protocol::format::SprWriter::begin(Vec::new(),&options).await.unwrap();writer.write_record(0x47,true,&payload,protocol::codec::ids::CodecId(0)).await.unwrap();writer.commit().await.unwrap();writer.into_sink().await});
 let source=Authenticated(&bytes);let mut observer=|_|true;let mut retirement=NativeDecodeRetirementRecipient::new();let mut control=NativeDecodeControl::new(1<<20,&mut observer);control.install_retirement_recipient(&mut retirement).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};let mut frames=RetainedHistorySourceFrames::admit(&source,(0,bytes.len()),limits,&control,grant).unwrap().unwrap();frames.take_receipt().unwrap();
 let mut frame=None;for _ in 0..10000{match frames.step(&source,&mut control,grant).unwrap(){RetainedHistorySourceFramesStep::Frame=>{frames.take_receipt();assert!(frames.take_frame_into(&source,&control,&mut frame,grant).unwrap());frames.take_receipt();break},RetainedHistorySourceFramesStep::Progress=>{frames.take_receipt();},other=>panic!("unexpected verified frame state {other:?}")}}
 let frame=frame.expect("committed frame");assert_eq!(frame.kind(),0x47);assert_eq!(frame.flags(),protocol::wire::FRAME_FLAG_CRITICAL);
 let mut wallet=NativeWorkWallet::new(10000,4096);let (mut reader,_)=native_turn(&mut control,&mut wallet,|native|native.with_effect(grant,4096,|native,effect|RetainedAtomicHistoryFrame::admit(&frame,&source,native,effect))).unwrap().unwrap().unwrap().unwrap();
 for _ in 0..9{native_turn(&mut control,&mut wallet,|native|native.with_effect(grant,4096,|native,effect|reader.step(&source,native,effect))).unwrap().unwrap().unwrap();}
 let body=reader.body(&source,&control).unwrap().unwrap();assert_eq!((0..3).map(|i|body.byte_at(i).unwrap()).collect::<Vec<_>>(),b"abc".to_vec());drop(body);reader.cancel();frames.cancel();assert_eq!(frames.close_step(&source,&control,grant).unwrap(),RetainedHistorySourceFramesStep::Closed);frames.take_receipt();assert!(frames.terminal_is_empty());drop(frames);drop(control);assert!(retirement.terminal_is_empty());
}
