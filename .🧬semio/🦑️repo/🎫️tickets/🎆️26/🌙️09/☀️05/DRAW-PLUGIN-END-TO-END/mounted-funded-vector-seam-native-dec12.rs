
/// 🧪 Keeps the exact mounted producer until the funded retirement admission succeeds.
#[semio_framework_async_macros::async_test]
async fn mounted_activation_hydration_vector_retirement_requires_funding() {
 for (index,outcome) in [SceneTransfer::Publish,SceneTransfer::Patch,SceneTransfer::Discard].into_iter().enumerate() {
  let row=rows().remove(0);let mut source=source(&row).await;let render=render(&source,799700+index as u32,70+index as u64);let generation=source.generation();let revision=source.content_revision();let read=source.snapshot_read().unwrap();let address=read.get() as *const DrawingSnapshot;
  let mut state=State::new(identity(render),1,SceneProjection::Geometry,read,None);state.transfer(outcome);
  assert!(state.retire_producer&&state.producer.is_some()&&state.cleanup.is_none()&&state.retirement_output.is_none());
  let demand=DocumentVectorJob::retirement_transfer_demand();assert_eq!(state.demands(1<<20).unwrap(),[demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth]);
  for axis in 0..3 {
   let mut grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   match axis{0=>grant.maximum_items=0,1=>grant.maximum_copy_bytes-=1,_=>grant.maximum_depth=0}
   let step=effect_turn(grant,|effect|state.close_step(1<<20,effect)).unwrap();assert_eq!(step.progress(),RetainedCloneProgress::default());
   assert!(state.retire_producer&&state.producer.is_some()&&state.cleanup.is_none()&&state.retirement_output.is_none());
   assert_eq!(state.producer.as_ref().unwrap().document().unwrap() as *const DrawingSnapshot,address);assert!(state.producer.as_ref().unwrap().snapshot_authority_matches(generation,revision));
  }
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  let step=effect_turn(grant,|effect|state.close_step(1<<20,effect)).unwrap();assert_eq!(step.progress().copied_bytes,demand.copy_bytes);
  assert!(!state.retire_producer&&state.producer.is_none()&&state.cleanup.is_some());assert!(state.cleanup.as_ref().unwrap().snapshot_authority_matches(generation,revision));
  assert_eq!(semio_s_artifact_draw_drawing_scene::preparation::testkit::vector_retirement_source_address(state.cleanup.as_ref().unwrap()),Some(address));
  for _ in 0..100000 {if !state.cleanup_pending(){break}let [copy,capacity,release,depth]=state.demands(1<<20).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};effect_turn(grant,|effect|state.close_step(1<<20,effect)).unwrap();return_reads(&mut source);}
  assert!(!state.cleanup_pending());drop(state);return_reads(&mut source);finish(render.app_instance_id,&mut source);
 }
}

/// 🧪 Retains an unpublished completed plan until its own funded close.
#[semio_framework_async_macros::async_test]
async fn mounted_activation_hydration_unclaimed_plan_is_closed() {
 for (index,outcome) in [SceneTransfer::Publish,SceneTransfer::Patch,SceneTransfer::Discard].into_iter().enumerate() {
  let row=rows().remove(0);let mut source=source(&row).await;let render=render(&source,799710+index as u32,80+index as u64);let read=source.snapshot_read().unwrap();let mut state=State::new(identity(render),1,SceneProjection::Geometry,read,None);
  let mut done=false;for _ in 0..200000{let p=painted_turn(7,|work,effect|state.producer.as_mut().unwrap().advance(7,work,effect)).unwrap();if p.done{done=true;break}}assert!(done);
  state.transfer(outcome);assert!(state.retire_producer&&state.producer.is_some());let d=DocumentVectorJob::retirement_transfer_demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};effect_turn(grant,|e|state.close_step(1<<20,e)).unwrap();assert!(state.retirement_output.is_some());
  for _ in 0..100000 {if !state.cleanup_pending(){break}let [copy,capacity,release,depth]=state.demands(1<<20).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};effect_turn(grant,|e|state.close_step(1<<20,e)).unwrap();return_reads(&mut source);}
  assert!(!state.cleanup_pending()&&state.retirement_output.is_none()&&state.raw_discard.is_none());drop(state);return_reads(&mut source);finish(render.app_instance_id,&mut source);
 }
}
