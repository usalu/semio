fn fixture_retire_action(job:&mut OriginalJobFixtureCaller,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>)->bool{
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|handoff::original(cx,false,run).map(|result|result.0))).unwrap()
}
fn fixture_grant_covers(g:RetainedCloneGrant,d:RetainedCloneGrant)->bool{g.maximum_items>=d.maximum_items&&g.maximum_copy_bytes>=d.maximum_copy_bytes&&g.maximum_capacity_bytes>=d.maximum_capacity_bytes&&g.maximum_release_bytes>=d.maximum_release_bytes&&g.maximum_depth>=d.maximum_depth}
fn fixture_retire_painter(job:&mut OriginalJobFixtureCaller,mut painter:CanvasGroupPainter){
 println!("Sizes layer {} retire {} option {} progress {}",std::mem::size_of::<CanvasLayer>(),std::mem::size_of::<CanvasLayerRetirement>(),std::mem::size_of::<Option<CanvasLayerRetirement>>(),std::mem::size_of::<RetainedCloneProgress>());
 use std::mem::{size_of,take};
 let mut turns=0usize;let mut layer:Option<CanvasLayerRetirement>=None;
 while !painter.layers.is_empty()||layer.is_some(){
  turns+=1;assert!(turns<100000,"fixture painter layer close stalled: remaining {:?}, fuel {}",job.remaining_grant(),job.fuel_remaining());
  if let Some(owner)=layer.as_mut(){
   if owner.is_empty(){let _=fixture_retire_action(job,|effect|{let bytes=size_of::<Option<CanvasLayerRetirement>>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}layer=None;Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))});continue}
   let _=fixture_retire_action(job,|effect|{let d=owner.next_demand().map_err(|_|semio_framework_value::ValueError::invariant("fixture layer retirement blocked"))?;if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}let(done,progress)=owner.close_step(d).map_err(|_|semio_framework_value::ValueError::invariant("fixture layer retirement refused"))?;Ok((done,progress))});
  }else{
   let _=fixture_retire_action(job,|effect|{let bytes=size_of::<CanvasLayer>()+size_of::<CanvasLayerRetirement>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}layer=Some(CanvasLayerRetirement::new(painter.layers.pop().expect("fixture layer")));Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))});
  }
 }
 while painter.layers.capacity()!=0 {turns+=1;assert!(turns<100000);let _=fixture_retire_action(job,|effect|{let release=painter.layers.capacity().checked_mul(size_of::<CanvasLayer>()).ok_or_else(||semio_framework_value::ValueError::invariant("fixture layer backing overflow"))?;let d=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:release,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}drop(take(&mut painter.layers));Ok((true,RetainedCloneProgress{copied_items:1,released_bytes:release,..Default::default()}))});}
 let mut sources=None;
 while sources.is_none(){turns+=1;assert!(turns<100000);let _=fixture_retire_action(job,|effect|{let bytes=size_of::<Vec<(String,String)>>() + size_of::<fixture_source_retirement::CanvasSourceListRetirement>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}sources=Some(fixture_source_retirement::CanvasSourceListRetirement::new(take(&mut painter.rasters)));Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))});}
 while sources.as_ref().is_some_and(|owner|!owner.is_empty()) {turns+=1;assert!(turns<100000,"fixture source close stalled: remaining {:?}, fuel {}",job.remaining_grant(),job.fuel_remaining());let _=fixture_retire_action(job,|effect|{let owner=sources.as_mut().expect("fixture sources");let d=owner.next_demand().ok_or_else(||semio_framework_value::ValueError::invariant("fixture source retirement quote"))?;if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}owner.close_step(d).ok_or_else(||semio_framework_value::ValueError::invariant("fixture source retirement refused"))});}
 while sources.is_some(){turns+=1;assert!(turns<100000);let _=fixture_retire_action(job,|effect|{let bytes=size_of::<Option<fixture_source_retirement::CanvasSourceListRetirement>>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}sources=None;Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))});}
 while !fixture_retire_action(job,|effect|{let bytes=size_of::<CanvasGroupPainter>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}){turns+=1;assert!(turns<100000)}
 drop(painter);println!("Fixture painter paid retirement turns {}, source {:?}",turns,job.cumulative_receipt());
}

fn fixture_retire_handoff_port(job:&mut OriginalJobFixtureCaller,output:&mut SceneFrameOutput){
 use std::mem::{size_of,size_of_val};
 let mut turns=0usize;
 while output.container.as_ref().is_some_and(|container|container.0.is_some()){
  turns+=1;assert!(turns<100000,"fixture handoff payload close stalled");
  let done=fixture_retire_action(job,|effect|{let payload=output.container.as_mut().unwrap().0.as_mut().unwrap();let d=payload.next_close_demand();if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}Ok(payload.close_step(d))});
  if done {break}
 }
 while output.container.as_ref().is_some_and(|container|container.0.is_some()){
  turns+=1;assert!(turns<100000);let _=fixture_retire_action(job,|effect|{let container=output.container.as_mut().unwrap();let release=size_of_val(container.0.as_ref().unwrap().as_ref());let bytes=size_of::<Option<Box<dyn CanvasMountedPayload>>>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_release_bytes:release,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}drop(container.0.take());Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,released_bytes:release,..Default::default()}))});
 }
 while output.container.is_some(){turns+=1;assert!(turns<100000);let _=fixture_retire_action(job,|effect|{let release=size_of::<CanvasMountedFrameEffects>();let bytes=size_of::<Option<Box<CanvasMountedFrameEffects>>>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_release_bytes:release,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}drop(output.container.take());Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,released_bytes:release,..Default::default()}))});}
 println!("Fixture mock handoff port paid retirement turns {}",turns);
}

#[test]
fn mounted_producer_source_owner_survives_refusal_and_same_source_retires(){
 let mut job=caller();
 let mut owner=fixture_source_retirement::CanvasSourceListRetirement::new(vec![(String::from("asset"),String::from("data:image/x"))]);
 let demand=owner.next_demand().expect("source quote");
 let (done,receipt)=owner.close_step(RetainedCloneGrant::default()).expect("source refusal");
 assert!(!done && !owner.is_empty());
 assert_eq!(receipt.copied_items,0);
 assert_eq!(owner.next_demand().expect("preserved quote").maximum_release_bytes,demand.maximum_release_bytes);
 let mut turns=0;
 while !owner.is_empty(){
  turns+=1;assert!(turns<32);
  fixture_retire_action(&mut job,|effect|{
   let demand=owner.next_demand().ok_or_else(||semio_framework_value::ValueError::invariant("source quote"))?;
   if !fixture_grant_covers(effect.grant(),demand)||!effect.performed(1)?{return Ok((false,Default::default()))}
   owner.close_step(demand).ok_or_else(||semio_framework_value::ValueError::invariant("source close"))
  });
 }
 drop(owner);
 job.retire(STOCK);
 println!("Source list same-original retirement turns {turns}");
}
