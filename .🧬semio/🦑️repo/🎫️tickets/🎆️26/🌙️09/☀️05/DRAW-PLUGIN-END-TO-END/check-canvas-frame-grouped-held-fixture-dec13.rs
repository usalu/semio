fn fixture_retire_painter(job:&mut OriginalJobFixtureCaller,painter:CanvasGroupPainter,update:&mut Option<CanvasSceneUpdate>,producing_funding:&mut Option<semio_framework_job::OriginalSourceRetirementReserve>){
 use semio_framework_job::{InteractiveJobCloseStep,RetainedCloneStep};
 let camera=update.as_ref().unwrap();assert_eq!(camera.revision,Some(19));assert_eq!(camera.controller.as_deref(),Some("camera"));let v=camera.viewport;println!("Mounted camera {} {} {}",v.x,v.y,v.zoom);
 let scene=actual_grouped::CanvasGroupedMountedScene::fixture(actual_painter::from_fixture(painter),update.take().unwrap());
 let container=actual_frame_container::CanvasMountedFrameEffects::fixture(Box::new(scene));
 let mut output=actual_frame_output::SceneFrameOutput::default();assert!(output.install(Box::new(container)).is_ok());assert!(output.seal());let mut batch=actual_frame_output::SceneFrameOutputBatch::default();assert!(batch.push_prepared(&mut output));
 let mut mounted_funding=None;
 job.turn(STOCK,|cx|{assert!(cx.transfer_original_source_retirement(producing_funding,&mut mounted_funding)?);let free=cx.retained_grant().maximum_copy_bytes;println!("Fresh frame retirement copy before competing charge {}",free);let competing=free.saturating_sub(8192);if competing>0{assert!(cx.charge_retained_item(competing,0,0)?)}Ok(())}).unwrap();
 assert!(producing_funding.is_none()&&mounted_funding.is_some());
 let quote=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:1<<18,maximum_release_bytes:1<<20,maximum_depth:128,..Default::default()};let before=job.cumulative_receipt();let mut turns=0;
 loop{turns+=1;assert!(turns<8192,"held frame close stalled: remaining {:?}, fuel {}",job.remaining_grant(),job.fuel_remaining());let result=job.retirement_turn(STOCK,|cx|{if turns==1{assert!(cx.retained_grant().maximum_copy_bytes<quote.maximum_copy_bytes)}cx.retire_from_original_source_reserve(&mut mounted_funding,quote,512,|effect|{let progress=batch.close_original(effect)?.unwrap_or_default();Ok(if batch.is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})})}).unwrap();if matches!(result,InteractiveJobCloseStep::Complete{..}){break}}
 let after=job.cumulative_receipt();assert!(mounted_funding.is_none()&&!job.cancel().is_cancelled_now());println!("Held frame grouped retirement turns {}, copied {}, released {}",turns,after.copied_bytes-before.copied_bytes,after.released_bytes-before.released_bytes);
}
