fn fixture_retire_painter(job:&mut OriginalJobFixtureCaller,painter:CanvasGroupPainter,
 update:&mut Option<CanvasSceneUpdate>, producing_funding:&mut Option<semio_framework_job::OriginalSourceRetirementReserve>){
 use semio_framework_job::{InteractiveJobCloseStep,RetainedCloneStep};
 let mut scene=actual_grouped::CanvasGroupedMountedScene::fixture(actual_painter::from_fixture(painter),update.take().unwrap());
 let mut mounted_funding=None;
 job.turn(STOCK,|cx|{
     assert!(cx.transfer_original_source_retirement(producing_funding,&mut mounted_funding)?);
     let free_copy=cx.retained_grant().maximum_copy_bytes;
     println!("Fresh grouped retirement copy before competing charge {}",free_copy);
     let competing_copy=free_copy.saturating_sub(8192);
     if competing_copy>0 {
         assert!(cx.charge_retained_item(competing_copy,0,0)?);
     }
     Ok(())
 }).unwrap();
 assert!(producing_funding.is_none()&&mounted_funding.is_some());
 let quote=RetainedCloneGrant { maximum_items:128,maximum_copy_bytes:1<<18,
     maximum_release_bytes:1<<20,maximum_depth:128,..Default::default() };
 let before=job.cumulative_receipt();
 let mut turns=0;
 loop{
     turns+=1;
     assert!(turns<8192,"held grouped close stalled: remaining {:?}, fuel {}",job.remaining_grant(),job.fuel_remaining());
     let result=job.retirement_turn(STOCK,|cx|{
         if turns==1 { assert!(cx.retained_grant().maximum_copy_bytes<quote.maximum_copy_bytes); }
         cx.retire_from_original_source_reserve(&mut mounted_funding,quote,512,|effect|{
             let (done,progress)=scene.fixture_original(effect)?;
             Ok(if done{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
         })
     }).unwrap();
     if matches!(result,InteractiveJobCloseStep::Complete{..}){break}
 }
 let after=job.cumulative_receipt();
 assert!(mounted_funding.is_none()&&!job.cancel().is_cancelled_now());
 *update=Some(scene.fixture_update());
 println!("Held grouped retirement turns {}, copied {}, released {}",turns,
     after.copied_bytes-before.copied_bytes, after.released_bytes-before.released_bytes);
}
