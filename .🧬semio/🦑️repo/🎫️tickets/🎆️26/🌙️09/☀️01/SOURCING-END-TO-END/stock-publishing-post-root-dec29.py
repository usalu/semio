from pathlib import Path

source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs")
test = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌌️bin-04/🔬️unit/🛤️history-lane-interaction-store-and-immutable-root-laws/🦀️.rs")
a = source.read_text()
b = test.read_text()
old = """        ArtifactStoreOneItemPublicationPhase::Publishing => {
            if publication.outbound"""
new = """        ArtifactStoreOneItemPublicationPhase::Publishing => {
            let stage = publication.stage.as_ref().ok_or_else(|| VcsError::ValidationFailed("batched publication lost its staged edit at atomic transfer".into()))?;
            if stage.post.is_none() { return Err(VcsError::ValidationFailed("batched publication lost its staged post root at atomic transfer".into())); }
            if publication.outbound"""
assert a.count(old) == 1
a = a.replace(old, new, 1)
old_test = """ let mut published=false;test_support::with_original_identity(|_|{for _ in 0..262_144{let advance=receiving_fixture.receive_with_work(|receiving|store.advance_apply_batch(&mut publication,g.maximum_copy_bytes,grant,receiving)).unwrap();if let ArtifactStoreOneItemAdvance::Published(_,p)=advance{assert!(p.fits(g));published=true;break;}}
 });
 assert!(published);assert_eq!(store.snapshot_ref().n,Some(7));assert_eq!(store.generation(),generation+1);"""
new_test = """  let mut published=false;test_support::with_original_identity(|_|{
   for _ in 0..262_144{if publication.phase==one_item_publication::ArtifactStoreOneItemPublicationPhase::Publishing{break;}receiving_fixture.receive_with_work(|receiving|store.advance_apply_batch(&mut publication,g.maximum_copy_bytes,grant,receiving)).unwrap();}
   assert_eq!(publication.phase,one_item_publication::ArtifactStoreOneItemPublicationPhase::Publishing);
   let law:serde_json::Value=serde_json::from_str(include_str!("stock-post-root-neutral.json")).unwrap();assert!(!law["cases"][0]["valid"].as_bool().unwrap());assert_eq!(store.snapshot_ref().n,Some(law["before"]["value"].as_i64().unwrap() as i32));
   let stage=publication.stage.as_mut().expect("publishing retains its stage");let post=stage.post.take().expect("publishing retains its post root");let edit=stage.edit.as_ref().map(|edit|&**edit as *const _);
   let before_root=store.snapshot_ref() as *const _;let before_revision=store.content_revision_now();let before_generation=store.generation();let before_edits=store.applied_edit_ids().len();let before_cursor=store.envelope().cursor.as_ref().map(|cursor|cursor.applied_edit_ids.len());
   let refused=receiving_fixture.receive_with_work(|receiving|store.advance_apply_batch(&mut publication,g.maximum_copy_bytes,grant,receiving));
   assert!(matches!(refused,Err(VcsError::ValidationFailed(ref message)) if message=="batched publication lost its staged post root at atomic transfer"));
   assert_eq!(store.snapshot_ref() as *const _,before_root);assert_eq!(store.content_revision_now(),before_revision);assert_eq!(store.generation(),before_generation);assert_eq!(store.applied_edit_ids().len(),before_edits);assert_eq!(store.envelope().cursor.as_ref().map(|cursor|cursor.applied_edit_ids.len()),before_cursor);
   let stage=publication.stage.as_mut().expect("refusal preserves its staged owner");assert_eq!(stage.edit.as_ref().map(|edit|&**edit as *const _),edit);stage.post=Some(post);
   for _ in 0..262_144{let advance=receiving_fixture.receive_with_work(|receiving|store.advance_apply_batch(&mut publication,g.maximum_copy_bytes,grant,receiving)).unwrap();if let ArtifactStoreOneItemAdvance::Published(_,p)=advance{assert!(p.fits(g));published=true;break;}}
  });
  let law:serde_json::Value=serde_json::from_str(include_str!("stock-post-root-neutral.json")).unwrap();assert!(law["cases"][1]["valid"].as_bool().unwrap());assert!(published);assert_eq!(store.snapshot_ref().n,Some(law["after"]["value"].as_i64().unwrap() as i32));assert_eq!(store.applied_edit_ids().len(),law["after"]["edits"].as_u64().unwrap() as usize);assert_eq!(store.generation(),generation+1);"""
assert b.count(old_test) == 1
b = b.replace(old_test, new_test, 1)
(test.parent / "stock-post-root-neutral.json").write_text(Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/stock-post-root-neutral.json").read_text())
test.write_text(b)
source.write_text(a)
