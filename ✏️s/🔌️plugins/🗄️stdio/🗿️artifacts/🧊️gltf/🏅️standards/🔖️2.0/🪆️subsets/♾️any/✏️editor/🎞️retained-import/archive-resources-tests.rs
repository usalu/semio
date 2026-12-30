//! 🧪️ One original archive resolves buffer and image resources into the typed document.
use super::*;
use super::super::wire_receive::WireReceive;
use semio_framework_job::{Generation,Operation,OperationId,RevisionId};
use semio_framework_pack_json::JsonReadLimits;
use semio_s_artifact_stdio_contract::testing::{original_grant,registered_job::Session};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::import_package;
const LIMITS:JsonReadLimits=JsonReadLimits{maximum_bytes:4096,maximum_allocation_bytes:1<<20,maximum_depth:64,maximum_items:4096};
#[test]
fn mixed_archive_resources_match_synchronous_package_and_cancel(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("archive-resources.json")).unwrap();
 let archive:Vec<u8>=fixture["archive"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
 let oracle=import_package(vec![("mixed.zip".to_owned(),archive.clone())]).unwrap();
 for cut in [Some(10),Some(100),Some(500),None]{
  let mut session=Session::new(Operation::new(OperationId(103),RevisionId(1),Generation(1),5));session.caller.bind_source_epoch(7);session.caller.retain_dispatch().unwrap();let grant=original_grant();
  let mut original=Some(vec![("mixed.zip".to_owned(),archive.clone())]);let mut source=StableSource::default();
  for _ in 0..1024{if source.ready(){break}session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|source.admit(&mut original,cx)).unwrap()}assert!(source.ready());
  let mut package=SourceArchive::default();assert_eq!((0..100_000).find_map(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.select(&source,0,cx)).unwrap()),Some(0));
  let length=(0..1024).find_map(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.member_len(&source,0,cx)).unwrap()).unwrap();
  assert!((0..1024).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_wire(&source,0,0..length,cx)).unwrap()));
  assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.advance_wire(&source,0,cx)).unwrap()));
  let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);
  assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|{let bytes=package.wire(&source,0,cx)?.unwrap();receiver.advance(bytes,cx)}).unwrap()));
  assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|receiver.finish_wire(cx)).unwrap()));
  let mut actor=ArchiveResources::new(false);let mut complete=false;
  for turn in 0..100_000{if cut==Some(turn){break}complete=session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|actor.advance(&source,&mut package,0,receiver.released_slot(cx).unwrap(),cx)).unwrap();if complete{break}}
  if cut.is_none(){assert!(complete);assert_eq!(receiver.output().unwrap(),&oracle.document);session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|{let rows=actor.settled_slot(cx).unwrap().as_ref().unwrap();assert_eq!(rows,&oracle.buffers);assert_eq!(rows[0],fixture["sidecar"].as_str().unwrap().as_bytes());assert_eq!(rows[1],vec![1,2,3]);assert!(rows[2].is_empty());Ok(())}).unwrap();assert_eq!(receiver.output().unwrap().images[0].uri.as_deref(),fixture["imageUri"].as_str());}else{session.caller.cancel().cancel_now();}
  for _ in 0..100_000{if actor.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|actor.close(cx)).unwrap()}assert!(actor.empty());
  for _ in 0..100_000{if package.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|package.close(&source,0,cx)).unwrap()}assert!(package.empty());
  for _ in 0..100_000{if receiver.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|receiver.close(cx)).unwrap()}assert!(receiver.terminal_is_empty());
  for _ in 0..4096{if source.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|source.close(cx)).unwrap()}assert!(source.empty());session.finish();
 }
}
