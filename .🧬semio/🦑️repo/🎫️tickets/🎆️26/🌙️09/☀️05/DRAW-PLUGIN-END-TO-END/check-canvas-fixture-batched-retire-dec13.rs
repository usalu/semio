mod fixture_layer_batch {use super::*; use crate::layer_retirement::CanvasLayerRetirementBlocker;
 pub enum CanvasPainterCloseError { Capacity, Layer(CanvasLayerRetirementBlocker) }
/// 🧯 Preserves the exact close or effect failure and any completed original units.
pub enum CanvasPainterBatchError { Close(CanvasPainterCloseError), Effect(semio_framework_value::ValueError) }
/// 🧾 Keeps the partial receipt with its original close failure.
pub struct CanvasPainterBatchFailure { pub error:CanvasPainterBatchError, pub progress:semio_framework_job::RetainedCloneProgress }
impl CanvasPainterBatchFailure {
    /// 📤 Transfers the original effect failure or a typed-close classification with its receipt.
    pub fn into_value_error(self)->semio_framework_value::ValueError { match self.error {CanvasPainterBatchError::Effect(error)=>error.with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity)=>semio_framework_value::ValueError::invariant("Canvas painter retirement capacity").with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Layer(_))=>semio_framework_value::ValueError::invariant("Canvas layer retirement capacity").with_retained_progress(self.progress)} }
}

 pub enum CanvasPainterCloseStep { Pending, Complete }
 pub struct Parts; impl Parts {fn is_empty(&self)->bool{true}}
 pub struct CanvasPainterClose<'a> {pub parts:Parts,pub terminal:bool,pub owner:&'a mut CanvasLayerRetirement}
 impl CanvasPainterClose<'_> {
  fn next_demand(&self)->Result<RetainedCloneGrant,CanvasPainterCloseError>{self.owner.next_demand().map_err(CanvasPainterCloseError::Layer)}
  fn close_step(&mut self,grant:RetainedCloneGrant)->Result<(CanvasPainterCloseStep,RetainedCloneProgress),CanvasPainterCloseError>{let(done,progress)=self.owner.close_step(grant).map_err(CanvasPainterCloseError::Layer)?;self.terminal=done;Ok((if done{CanvasPainterCloseStep::Complete}else{CanvasPainterCloseStep::Pending},progress))}
    /// 🔂 Retires a bounded run on one original effect with exact partial receipts.
    pub fn close_batch(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,maximum_steps:usize)->Result<(CanvasPainterCloseStep,semio_framework_job::RetainedCloneProgress),CanvasPainterBatchFailure>{
        use semio_framework_job::RetainedCloneProgress;
        let mut left=effect.grant();let mut total=RetainedCloneProgress::default();
        let overhead=std::mem::size_of::<semio_framework_job::RetainedCloneGrant>()+std::mem::size_of::<RetainedCloneProgress>()+std::mem::size_of::<CanvasPainterCloseStep>()+std::mem::size_of::<usize>();
        let limit=if self.parts.is_empty(){maximum_steps.min(16)}else{maximum_steps.min(1)};
        for _ in 0..limit {
            let demand=self.next_demand().map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            if self.terminal{return Ok((CanvasPainterCloseStep::Complete,total))}
            let Some(copy)=demand.maximum_copy_bytes.checked_add(overhead) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            let Some(items)=demand.maximum_items.checked_add(1) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            if left.maximum_items<items||left.maximum_copy_bytes<copy||left.maximum_capacity_bytes<demand.maximum_capacity_bytes||left.maximum_release_bytes<demand.maximum_release_bytes||left.maximum_depth<demand.maximum_depth{return Ok((CanvasPainterCloseStep::Pending,total))}
            match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok((CanvasPainterCloseStep::Pending,total)),Err(error)=>return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})}
            let (step,mut progress)=self.close_step(demand).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            let header=RetainedCloneProgress{copied_items:1,copied_bytes:overhead,..Default::default()};
            progress=progress.checked_add(header).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            total=total.checked_add(progress).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            if progress.copied_items>left.maximum_items||progress.copied_bytes>left.maximum_copy_bytes||progress.retained_capacity_bytes>left.maximum_capacity_bytes||progress.released_bytes>left.maximum_release_bytes{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})}
            left.maximum_items-=progress.copied_items;left.maximum_copy_bytes-=progress.copied_bytes;left.maximum_capacity_bytes-=progress.retained_capacity_bytes;left.maximum_release_bytes-=progress.released_bytes;
            if matches!(step,CanvasPainterCloseStep::Complete){return Ok((step,total))}
        }
        Ok((CanvasPainterCloseStep::Pending,total))
    }

 }
}
fn fixture_retire_action(job:&mut OriginalJobFixtureCaller,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>)->bool{
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|handoff::original(cx,false,run).map(|result|result.0))).unwrap()
}
fn fixture_grant_covers(g:RetainedCloneGrant,d:RetainedCloneGrant)->bool{g.maximum_items>=d.maximum_items&&g.maximum_copy_bytes>=d.maximum_copy_bytes&&g.maximum_capacity_bytes>=d.maximum_capacity_bytes&&g.maximum_release_bytes>=d.maximum_release_bytes&&g.maximum_depth>=d.maximum_depth}
fn fixture_retire_painter(job:&mut OriginalJobFixtureCaller,mut painter:CanvasGroupPainter){
 use std::mem::{size_of,take};
 let mut turns=0usize;let mut layer:Option<CanvasLayerRetirement>=None;
 while !painter.layers.is_empty()||layer.is_some(){
  turns+=1;assert!(turns<100000,"fixture painter layer close stalled: remaining {:?}, fuel {}",job.remaining_grant(),job.fuel_remaining());
  if let Some(owner)=layer.as_mut(){
   if owner.is_empty(){let _=fixture_retire_action(job,|effect|{let bytes=size_of::<Option<CanvasLayerRetirement>>();let d=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};if !fixture_grant_covers(effect.grant(),d)||!effect.performed(1)?{return Ok((false,Default::default()))}layer=None;Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))});continue}
   let _=fixture_retire_action(job,|effect|{let mut close=fixture_layer_batch::CanvasPainterClose{parts:fixture_layer_batch::Parts,terminal:false,owner};let (state,progress)=close.close_batch(effect,16).map_err(|failure|failure.into_value_error())?;Ok((matches!(state,fixture_layer_batch::CanvasPainterCloseStep::Complete),progress))});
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
