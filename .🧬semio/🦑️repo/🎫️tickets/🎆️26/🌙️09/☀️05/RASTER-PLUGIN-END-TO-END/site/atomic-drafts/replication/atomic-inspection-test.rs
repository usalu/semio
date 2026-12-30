//! 🧪️ Exact sealed source, paid row return and neutral group laws.
use super::*;
use super::super::{AtomicBackboneKey,AtomicBackbonePart,AtomicBackboneSections,prepared_header::PreparedAtomicHeader};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetirementPollExit};
use semio_framework_value_clone_source_testing::drive::drive;
use sha2::{Digest,Sha256};

const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
fn text(out:&mut Vec<u8>,value:&str){assert!(value.len()<128);out.push(value.len() as u8);out.extend_from_slice(value.as_bytes())}
fn group(rows:&[serde_json::Value])->Vec<u8>{
 let mut bytes=vec![0x80,0,b'G',0];text(&mut bytes,"edit");bytes.push(rows.len() as u8);
 for row in rows{for key in ["id","document","actor"]{text(&mut bytes,row[key].as_str().unwrap())}bytes.extend_from_slice(&[0,0,0]);text(&mut bytes,"s");bytes.push(0);text(&mut bytes,"s");bytes.push(0);bytes.extend_from_slice(&[1,1,1,1]);text(&mut bytes,row["transaction"].as_str().unwrap());text(&mut bytes,row["tool"].as_str().unwrap());}
 bytes
}
fn inspect(bytes:&[u8],expected_doc:&str,expected_actor:&str)->(bool,Vec<String>){
 let key=AtomicBackboneKey{digest:Sha256::digest(bytes).into(),extent:bytes.len() as u32};let part=AtomicBackbonePart{key,ordinal:0};let mut raw=part.encode_header().unwrap().to_vec();raw.extend_from_slice(bytes);
 let mut input=Some(crate::CausalPayload::try_from_slice(&raw).unwrap());let mut sections=AtomicBackboneSections::new(key).unwrap();
 drive(GRANT,1<<20,|effect|{let result=sections.admit(part,&mut input,effect).map(|(_,progress)|RetainedCloneStep::Progress(progress)).map_err(Into::into);RetirementPollExit::settle(effect,result)}).result.unwrap();
 let mut digest=sections.complete().unwrap();let mut verified=None;drive(GRANT,1<<20,|effect|{let result=digest.advance(&sections,bytes.len(),effect).map(|(value,progress)|{verified=value;RetainedCloneStep::Progress(progress)}).map_err(Into::into);RetirementPollExit::settle(effect,result)}).result.unwrap();
 let source=verified.take().unwrap();let mut header=PreparedAtomicHeader::new(source);for _ in 0..512{if header.is_ready(){break}header.advance(GRANT,1).unwrap();header.take_receipt();}assert!(header.is_ready());
 let mut payload=None;assert!(header.take_payload(&mut payload,GRANT,1).unwrap());header.take_receipt();
 let mut inspection=None;assert!(AtomicGroupInspection::birth(&mut payload,&mut inspection,expected_doc,Some(expected_actor),RetainedCloneGrant::default(),1).unwrap().is_none());assert!(payload.is_some());
 assert!(AtomicGroupInspection::birth(&mut payload,&mut inspection,expected_doc,Some(expected_actor),GRANT,AtomicGroupInspection::birth_work()).unwrap().is_some());let mut inspection=inspection.unwrap();let mut rows=Vec::new();let mut failed=false;
 for _ in 0..100_000{if inspection.is_complete(){break}if let Some(row)=inspection.row(){rows.push(row.mutation_id.0.clone());let ordinal=inspection.row_ordinal().unwrap();assert_eq!(ordinal,rows.len()-1);while inspection.row_retirement_pending(){drive(GRANT,1<<20,|effect|inspection.retire_row(4096,effect)).result.unwrap();}continue}
  let before=inspection.inspected_rows();assert!(inspection.step(RetainedCloneGrant::default(),1<<20).unwrap().is_none());assert_eq!(inspection.inspected_rows(),before);assert_eq!(inspection.last_turn_work(),0);
  if inspection.step(GRANT,1<<20).is_err(){failed=true;break}
 }
 let ok=inspection.is_complete()&&!failed;for _ in 0..100_000{if inspection.terminal_is_empty(){break}drive(GRANT,1<<20,|effect|inspection.close(4096,effect)).result.unwrap();}assert!(inspection.terminal_is_empty());drop(inspection);drop(header);drop(verified);
 for _ in 0..100_000{if sections.terminal_is_empty(){return (ok,rows)}drive(GRANT,1<<20,|effect|sections.close(4096,effect)).result.unwrap();}panic!("original sections did not retire")
}
#[test]
fn neutral_groups_preserve_order_and_refuse_invalid_binding(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("atomic-inspection.json")).unwrap();let document=fixture["document"].as_str().unwrap();let actor=fixture["actor"].as_str().unwrap();
 for case in fixture["cases"].as_array().unwrap(){let rows=case["rows"].as_array().unwrap();let (ok,actual)=inspect(&group(rows),document,actor);assert_eq!(ok,case["expected"].as_bool().unwrap(),"{}",case["id"]);if ok{assert_eq!(actual,rows.iter().map(|row|row["id"].as_str().unwrap().to_string()).collect::<Vec<_>>())}}
}
