//! 🧪️ Retained page sources keep their original owners between work turns.
use super::*;
use semio_framework_value::paged::{ByteReadSource,PagedBytes};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn original_pages_are_stable_across_turns_and_funded_close(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("source.json")).unwrap();let seed:Vec<u8>=fixture["seed"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();let len=fixture["length"].as_u64().unwrap() as usize;let expected:Vec<u8>=(0..len).map(|i|seed[i%seed.len()]).collect();let original=PagedBytes::<16384>::try_from_slice(&expected).unwrap();let pointer=original.contiguous_fragment(0).unwrap().as_ptr();let mut original=Some(original);let mut retained=StableSource::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
 caller.work_turn(grant,0,|cx|{assert!(!retained.admit(&mut original,cx)?);Ok(())}).unwrap();assert_eq!(original.as_ref().unwrap().contiguous_fragment(0).unwrap().as_ptr(),pointer);assert!(!retained.ready());
 for _ in 0..10000{if retained.ready(){break}caller.work_turn(grant,4096,|cx|{retained.admit(&mut original,cx)?;Ok(())}).unwrap()}assert!(original.is_none());assert!(retained.ready());
 for offset in fixture["offsets"].as_array().unwrap(){let index=offset.as_u64().unwrap() as usize;caller.work_turn(grant,4096,|cx|{let source=retained.source(cx)?.unwrap();assert_eq!(source.contiguous_fragment(0).unwrap().as_ptr(),pointer);assert_eq!(source.byte_at(index),Some(expected[index]));Ok(())}).unwrap()}
 for _ in 0..100000{if retained.empty(){break}caller.turn(grant,|cx|{retained.close(cx)?;Ok(())}).unwrap()}assert!(retained.empty());caller.finish();
}

#[test]
fn cancellation_hides_source_and_allows_its_paid_retirement(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("source.json")).unwrap();let bytes:Vec<u8>=fixture["seed"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();let mut original=Some(PagedBytes::<64>::try_from_slice(&bytes).unwrap());let mut retained=StableSource::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();for _ in 0..10000{if retained.ready(){break}caller.work_turn(grant,4096,|cx|{retained.admit(&mut original,cx)?;Ok(())}).unwrap()}assert!(retained.ready());{let future=caller.cancel().cancel();let mut future=std::pin::pin!(future);assert!(std::future::Future::poll(future.as_mut(),&mut std::task::Context::from_waker(std::task::Waker::noop())).is_ready());}caller.turn(grant,|cx|{assert!(retained.source(cx)?.is_none());Ok(())}).unwrap();for _ in 0..100000{if retained.empty(){break}caller.turn(grant,|cx|{retained.close(cx)?;Ok(())}).unwrap()}assert!(retained.empty());caller.finish();
}

#[test]
fn final_file_package_keeps_original_vectors_while_frozen(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧵️file-transaction/🧪️tests/transaction.json")).unwrap();let files:super::super::pending::Files=fixture["files"].as_array().unwrap().iter().map(|row|(row["name"].as_str().unwrap().to_owned(),row["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect())).collect();let pointers:Vec<*const u8>=files.iter().map(|(_,bytes)|bytes.as_ptr()).collect();let mut original=Some(files);let mut retained=StableSource::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
 for _ in 0..10000{if retained.ready(){break}caller.work_turn(grant,4096,|cx|{retained.admit(&mut original,cx)?;Ok(())}).unwrap()}assert!(original.is_none());for _ in 0..3{caller.work_turn(grant,4096,|cx|{let files=retained.source(cx)?.unwrap();for(index,(_,bytes))in files.iter().enumerate(){assert_eq!(bytes.as_ptr(),pointers[index]);}Ok(())}).unwrap()}for _ in 0..100000{if retained.empty(){break}caller.turn(grant,|cx|{retained.close(cx)?;Ok(())}).unwrap()}assert!(retained.empty());caller.finish();
}

#[test]
fn only_the_released_wire_can_unlock_the_original_direct_vector(){
 use super::super::wire_receive::WireReceive;use semio_framework_pack_json::JsonReadLimits;use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧾️wire-receive/🧪️tests/wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap().as_bytes();let mut bytes=Vec::with_capacity(256);bytes.extend_from_slice(input);let pointer=bytes.as_ptr();let capacity=bytes.capacity();let mut original=Some(vec![("scene.gltf".to_owned(),bytes)]);let mut source=StableSource::default();let mut receiver=WireReceive::<GltfDocument>::new(JsonReadLimits{maximum_bytes:4096,maximum_allocation_bytes:1<<20,maximum_depth:64,maximum_items:4096});let mut transfer=DirectTransfer::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
 for _ in 0..10000{if source.ready(){break}caller.work_turn(grant,4096,|cx|{source.admit(&mut original,cx)?;Ok(())}).unwrap()}for _ in 0..100000{if receiver.output().is_some(){break}caller.work_turn(grant,4096,|cx|{let files=source.source(cx)?.unwrap();receiver.advance(&files[0].1,cx)?;Ok(())}).unwrap()}assert!(receiver.output().is_some());assert!(receiver.release_proof().is_none());for _ in 0..100000{if receiver.wire_released(){break}caller.turn(grant,|cx|{receiver.finish_wire(cx)?;Ok(())}).unwrap()}assert!(receiver.wire_released());
 {let proof=receiver.release_proof().unwrap();assert!(caller.work_turn(grant,4096,|cx|{transfer.step(&mut source,&proof,1..input.len(),cx)?;Ok(())}).is_err());assert!(caller.work_turn(grant,4096,|cx|{assert!(source.source(cx)?.is_some());Ok(())}).is_ok());for _ in 0..100000{if transfer.ready(){break}caller.work_turn(grant,4096,|cx|{transfer.step(&mut source,&proof,0..input.len(),cx)?;Ok(())}).unwrap()}assert!(transfer.ready());}let file=transfer.file_mut().unwrap().as_ref().unwrap();assert_eq!(file.1.as_ptr(),pointer);assert_eq!(file.1.capacity(),capacity);caller.work_turn(grant,4096,|cx|{assert!(source.source(cx)?.is_none());Ok(())}).unwrap();
 for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}for _ in 0..100000{if transfer.empty(){break}caller.turn(grant,|cx|{transfer.close(cx)?;Ok(())}).unwrap()}for _ in 0..100000{if source.empty(){break}caller.turn(grant,|cx|{source.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty()&&transfer.empty()&&source.empty());caller.finish();
}

#[test]
fn zip_vec_is_unchanged_on_denial_and_moves_once_into_the_original_source(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🚪️io/🎬️scene-assembly/📦️package/🧷️verified-member/🧪️tests/cases.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap().iter().filter(|row|matches!(row["name"].as_str(),Some("stored"|"deflated"))){
  let expected:Vec<u8>=row["archive"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();let mut bytes=Vec::with_capacity(expected.len()+64);bytes.extend_from_slice(&expected);let pointer=bytes.as_ptr();let capacity=bytes.capacity();let mut original=Some(bytes);let mut source=StableSource::<Vec<u8>>::default();let mut caller=OriginalWorkFixture::new();let mut foreign=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(8801),semio_framework_job::Generation(52));let grant=OriginalWorkFixture::stock();
  for axis in 0..3{let mut denied=grant;match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes=0,_=>denied.maximum_depth=0};caller.work_turn(denied,4096,|cx|{assert!(!source.admit(&mut original,cx)?);Ok(())}).unwrap();let unchanged=original.as_ref().unwrap();assert_eq!(unchanged.as_ptr(),pointer);assert_eq!(unchanged.capacity(),capacity);assert_eq!(unchanged,&expected);assert!(!source.ready());}
  let mut bind_only=grant;bind_only.maximum_copy_bytes=std::mem::size_of::<semio_framework_job::OriginalSourceBinding>();caller.work_turn(bind_only,4096,|cx|{assert!(!source.admit(&mut original,cx)?);Ok(())}).unwrap();assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);
  let failure=foreign.work_turn(grant,4096,|cx|source.admit(&mut original,cx)).unwrap_err();foreign.retire_owned(failure,grant);assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);assert!(!source.ready());
  for _ in 0..10000{if source.ready(){break}caller.work_turn(grant,4096,|cx|{source.admit(&mut original,cx)?;Ok(())}).unwrap()}assert!(source.ready());assert!(original.is_none());
  for _ in 0..3{caller.work_turn(grant,4096,|cx|{let bytes=source.source(cx)?.unwrap();assert_eq!(bytes.as_ptr(),pointer);assert_eq!(bytes.capacity(),capacity);assert_eq!(bytes,&expected);Ok(())}).unwrap()}
  caller.cancel().cancel_now();caller.turn(grant,|cx|{assert!(source.source(cx)?.is_none());Ok(())}).unwrap();for _ in 0..100000{if source.empty(){break}caller.turn(grant,|cx|{source.close(cx)?;Ok(())}).unwrap()}assert!(source.empty());caller.finish();foreign.finish();
 }
}
