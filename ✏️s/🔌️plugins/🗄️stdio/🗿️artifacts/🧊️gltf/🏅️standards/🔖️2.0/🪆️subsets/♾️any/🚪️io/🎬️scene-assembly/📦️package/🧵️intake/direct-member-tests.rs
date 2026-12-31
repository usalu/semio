//! 🧪️ Direct package members preserve path and original payload custody through cancellation.
use super::*;
use super::super::PackageSnapshotInput;
use semio_framework_pack_json::JsonReadSource;
use semio_framework_job::{Generation,Operation,OperationId,RevisionId};
use semio_framework_value::{effect_fixture,RetainedCloneGrant};
use semio_s_artifact_stdio_contract::testing::{original_grant,registered_job::Session};
fn wide()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}
#[test]
fn direct_files_commit_normalized_original_pages_and_cancel(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("direct-member-cases.json")).unwrap();
 for row in cases["cases"].as_array().unwrap(){for cut in [Some(1),Some(9),Some(60),None]{
  let name=row["name"].as_str().unwrap();let bytes=row["body"].as_str().unwrap_or("x").repeat(row["repeat"].as_u64().unwrap_or(1) as usize).into_bytes();
  let mut session=Session::new(Operation::new(OperationId(103),RevisionId(1),Generation(1),5));session.caller.bind_source_epoch(7);session.caller.retain_dispatch().unwrap();let grant=original_grant();
  let mut input=Some(vec![(name.to_owned(),bytes.clone())]);let mut source=StableSource::default();for _ in 0..1024{if source.ready(){break}session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|source.admit(&mut input,cx)).unwrap();}assert!(source.ready());
  let mut collection=PackageCollection::default();let mut member=DirectMember::default();let mut failed=false;
  for turn in 0..100_000{if cut==Some(turn)||member.committed(){break}match session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|member.advance(&source,0,&mut collection,cx)){Ok(_)=>{},Err(_)=>{failed=true;break}}assert!(turn<99_999)}
  if cut.is_none(){assert_eq!(failed,row["unsafe"]==true||row["archive"]==true);assert_eq!(member.committed(),!failed)}else{session.caller.cancel().cancel_now()}
  let valid=member.committed();let dirty=member.collection_must_retire();if valid{assert!(!dirty);assert_eq!(collection.files(),1);assert_eq!(collection.bytes(),bytes.len())}
  for _ in 0..100_000{if member.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|member.close(cx)).unwrap();}assert!(member.empty());
  let mut snapshot=ControlledRetirement::<PackageSnapshotInput>::empty();
  assert!((0..100_000).any(|_|session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|{let slot=snapshot.original_slot_mut().unwrap();Ok(perform(cx,|e|collection.handoff(valid,slot,e).map_err(collection_error).map(|p|p.map(|p|(p,()))))?.is_some())}).unwrap()));
  if valid{let input=snapshot.original_mut().unwrap();let key=row["key"].as_str().unwrap().as_bytes();effect_fixture::with_effect(wide(),1<<20,&mut None,|e|input.begin_lookup(key,e)).unwrap().unwrap();while !input.lookup_done(){effect_fixture::with_effect(wide(),1<<20,&mut None,|e|input.advance_lookup(key,e)).unwrap();}let found=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|input.finish_lookup(e)).unwrap().unwrap().1;assert_eq!(found,Some(0));let(_,data)=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|input.member(0,e)).unwrap().unwrap();assert_eq!((0..data.len()).map(|i|data.retained_bytes().byte_at(i).unwrap()).collect::<Vec<_>>(),bytes);}
  for _ in 0..100_000{if snapshot.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|retirement_step(&mut snapshot,cx)).unwrap();}assert!(snapshot.terminal_is_empty());
  for _ in 0..4096{if source.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|source.close(cx)).unwrap();}assert!(source.empty());session.finish();
 }}
}

#[test]
fn duplicate_normalized_direct_name_refuses_without_publishing_a_second_member(){
 let mut session=Session::new(Operation::new(OperationId(103),RevisionId(1),Generation(1),5));session.caller.bind_source_epoch(7);session.caller.retain_dispatch().unwrap();let grant=original_grant();
 let mut files=Some(vec![("models/../scene.gltf".to_owned(),b"first".to_vec()),("scene.gltf".to_owned(),b"second".to_vec())]);let mut source=StableSource::default();for _ in 0..1024{if source.ready(){break}session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|source.admit(&mut files,cx)).unwrap();}assert!(source.ready());
 let mut collection=PackageCollection::default();let mut first=DirectMember::default();assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|first.advance(&source,0,&mut collection,cx)).unwrap()));assert!(first.committed()&&first.empty());
 let mut duplicate=DirectMember::default();let mut refused=false;for _ in 0..100_000{if session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|duplicate.advance(&source,1,&mut collection,cx)).is_err(){refused=true;break}}assert!(refused&&duplicate.collection_must_retire());assert_eq!(collection.files(),1);
 for _ in 0..100_000{if duplicate.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|duplicate.close(cx)).unwrap();}assert!(duplicate.empty());let mut snapshot=ControlledRetirement::<PackageSnapshotInput>::empty();
 assert!((0..100_000).any(|_|session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|{let slot=snapshot.original_slot_mut().unwrap();Ok(perform(cx,|e|collection.handoff(false,slot,e).map_err(collection_error).map(|p|p.map(|p|(p,()))))?.is_some())}).unwrap()));
 for _ in 0..100_000{if snapshot.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|retirement_step(&mut snapshot,cx)).unwrap();}assert!(snapshot.terminal_is_empty());for _ in 0..4096{if source.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|source.close(cx)).unwrap();}assert!(source.empty());session.finish();
}
