//! 🧪️ The natural source reader retains the actual pages across denial and cancellation.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant, paged::PagedBytes, retirement::controlled::ControlledRetirement};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}

#[test]
fn paid_tree_reader_returns_the_same_source_at_every_cut(){
 let law:serde_json::Value=serde_json::from_str(include_str!("source-reader.json")).unwrap();let length=law["length"].as_u64().unwrap() as usize;let modulus=law["modulus"].as_u64().unwrap() as usize;assert_eq!(NATURAL_READ_CHUNK,law["chunk"].as_u64().unwrap() as usize);
 let expected:Vec<u8>=(0..length).map(|index|(index%modulus)as u8).collect();
 for cut in law["cuts"].as_array().unwrap(){
  let bytes=PagedBytes::<8192>::try_from_slice(&expected).unwrap();let pointer=bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();let mut input=Some(ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("natural source owner")));
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
  let mut reader=None;assert!(caller.turn(grant(),|cx|NaturalPagedRead::admit(&mut input,&mut reader,cx)).unwrap());assert!(input.is_none());let mut reader=reader.unwrap();
  let mut denied=[0xa5;NATURAL_READ_CHUNK];let before=reader.position();assert_eq!(caller.turn(grant(),|cx|cx.with_original_work_loan(1,u64::MAX,|cx|reader.advance(&mut denied,cx))).unwrap(),None);assert_eq!(reader.position(),before);assert!(denied.iter().all(|byte|*byte==0xa5));
  let mut observed=Vec::new();for _ in 0..cut.as_u64().unwrap(){let mut part=[0;NATURAL_READ_CHUNK];let(demand,work)=reader.demand(part.len()).unwrap();assert!(work>1);let exact=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth,..grant()};let count=caller.turn(exact,|cx|cx.with_original_work_loan(work,u64::MAX,|cx|reader.advance(&mut part,cx))).unwrap().unwrap();assert!(count>0);observed.extend_from_slice(&part[..count]);}
  assert_eq!(&observed[..],&expected[..observed.len()]);assert_eq!(reader.position(),observed.len());
  caller.cancel().cancel_now();let mut part=[0xa5;NATURAL_READ_CHUNK];assert_eq!(caller.turn(grant(),|cx|reader.advance(&mut part,cx)).unwrap(),None);assert!(part.iter().all(|byte|*byte==0xa5));
  let mut returned=None;for _ in 0..32{if returned.is_some(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|reader.return_source(&mut returned,cx))).unwrap();}let mut owner=returned.expect("cancel returns the exact source");assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(),pointer);
  for _ in 0..10000{if owner.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;close_original_effect_step(cx,demand,|effect|owner.step(body,effect))?;Ok(())})).unwrap();}assert!(owner.terminal_is_empty());drop(owner);drop(reader);caller.retire(grant());
 }
}
