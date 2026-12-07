//! 🧪️ A neutral four-member archive is independently readable by Python zipfile.
use super::*;
use crate::test_oracle::{layout_export_fixture_caller, LAYOUT_EXPORT_FIXTURE_STOCK, LAYOUT_EXPORT_FIXTURE_TURN};
use semio_framework_value::RetainedCloneGrant;

fn hex(text:&str)->Vec<u8>{text.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()}

#[test]
fn source_asset_roundtrip_and_grant_rejection(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧬️asset.json")).unwrap();
 let asset=hex(fixture["assetHex"].as_str().unwrap());
 let digest:[u8;32]=hex(fixture["sha256"].as_str().unwrap()).try_into().unwrap();
 let operation=semio_framework_job::Operation::new(semio_framework_job::OperationId(8294),semio_framework_job::RevisionId(1),semio_framework_job::Generation(4),7);
 let mut caller=layout_export_fixture_caller(operation,operation.generation);caller.retain_dispatch().unwrap();
 let mut output=ChunkRope::new();let mut metadata=ZipState::default();let mut state=ZipAssetState::default();
 let mut emit=|state:&mut ZipAssetState,output:&mut ChunkRope,length:usize,apply:&mut dyn FnMut(&mut ZipAssetState,&mut ChunkRope,&mut OutputWork)->Result<bool,String>|{
  while !output.has_room(length){caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|output.prepare_one(length,effect))? else{return Ok(())};cx.consume_work(work);let progress=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};cx.consume_retained(progress)?;result?;Ok(())}).unwrap();}
  let before=state.clone();let output_before=(output.len,output.digest,output.allocated_bytes());
  for denied in [RetainedCloneGrant{maximum_items:1,..LAYOUT_EXPORT_FIXTURE_TURN},RetainedCloneGrant{maximum_copy_bytes:0,..LAYOUT_EXPORT_FIXTURE_TURN}]{caller.turn(denied,|cx|{let mut work=OutputWork::new(cx.retained_grant());assert!(!apply(state,output,&mut work).unwrap());assert_eq!(work.receipt(),Default::default());assert_eq!(*state,before);assert_eq!((output.len,output.digest,output.allocated_bytes()),output_before);Ok(())}).unwrap();}
  caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let mut work=OutputWork::new(cx.retained_grant());assert!(apply(state,output,&mut work).map_err(crate::Fault::from)?);cx.consume_retained(work.receipt())?;Ok(())}).unwrap();
 };
 for(member,body)in[(PackageMember::Document,&b"{}"[..]),(PackageMember::Preflight,&b"[]"[..]),(PackageMember::Manifest,&b"{}"[..])]{
  emit(&mut state,&mut output,30+member.name().len(),&mut |_,out,w|begin(&mut metadata,out,member,w));
  emit(&mut state,&mut output,body.len(),&mut |_,out,w|data(&mut metadata,out,body,w));
  emit(&mut state,&mut output,16,&mut |_,out,w|finish(&mut metadata,out,w));
 }
 let crc=fixture["crc32"].as_u64().unwrap()as u32;
 emit(&mut state,&mut output,101,&mut |s,out,w|asset_begin(s,&metadata,out,digest,crc,asset.len()as u32,w));
 let grant=RetainedCloneGrant{maximum_copy_bytes:asset_data_copy_demand(1).unwrap()-1,..LAYOUT_EXPORT_FIXTURE_TURN};let mut insufficient=OutputWork::new(grant);let before=state.clone();let before_len=output.len;assert!(!asset_data(&mut state,&mut output,&asset[..1],&mut insufficient).unwrap());assert_eq!(state,before);assert_eq!(output.len,before_len);assert_eq!(insufficient.receipt(),Default::default());
 let before=state.clone();let before_len=output.len;let mut wrong=OutputWork::new(LAYOUT_EXPORT_FIXTURE_TURN);assert!(asset_data(&mut state,&mut output,b"hello!",&mut wrong).is_err());assert!(asset_finish(&mut state,&mut output,&mut wrong).is_err());assert_eq!(state,before);assert_eq!(output.len,before_len);assert_eq!(wrong.receipt(),Default::default());
 for chunk in asset.chunks(2){emit(&mut state,&mut output,chunk.len(),&mut |s,out,w|asset_data(s,out,chunk,w));}
 let mut entry=None;
 emit(&mut state,&mut output,16,&mut |s,out,w|{let result=asset_finish(s,out,w)?;if result.is_some(){entry=result;}Ok(result.is_some())});
 let entry=entry.unwrap();assert_eq!(entry.digest(),digest);assert_eq!(entry.crc(),crc);assert_eq!(entry.size(),asset.len()as u32);
 for i in 0..3{let n=metadata.entry(i).unwrap().member.name().len();emit(&mut state,&mut output,46+n,&mut |s,out,w|asset_central_metadata(s,&metadata,out,w));}
 emit(&mut state,&mut output,117,&mut |s,out,w|asset_central(s,entry,out,w));
 let mut foreign=entry;foreign.offset+=1;assert_ne!(asset_chain([0;32],entry),asset_chain([0;32],foreign));
 let saved=state.central_hash;state.central_hash=asset_chain([0;32],foreign);
 let output_before=output.len;let mut denied_end=OutputWork::new(LAYOUT_EXPORT_FIXTURE_TURN);assert!(asset_end(&mut state,&mut output,&mut denied_end).is_err());assert_eq!(output.len,output_before);assert_eq!(denied_end.receipt(),Default::default());state.central_hash=saved;
 emit(&mut state,&mut output,22,&mut |s,out,w|asset_end(s,out,w));
 assert!(state.ended());drop(emit);
 let mut wire=vec![0;output.len];for(index,chunk)in wire.chunks_mut(512).enumerate(){caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let grant=cx.retained_grant();let mut receipt=OutputWork::new(grant);let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<(),semio_framework_job::OriginalTurnFailure>{if !effect.performed(1)?{return Err(semio_framework_value::ValueError::invariant("zip fixture read was not funded").into())}output.copy_range(index*512,chunk,&mut receipt).map_err(crate::Fault::from)?;Ok(())})? else{return Err(semio_framework_value::ValueError::invariant("zip fixture source read was not admitted").into())};cx.consume_work(work);cx.consume_retained(receipt.receipt())?;result?;Ok(())}).unwrap();}
 assert_eq!(wire,hex(fixture["zipHex"].as_str().unwrap()));
 crate::close_output_fixture(&mut output,&mut caller);while metadata.pop().is_some(){}caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
}
