//! 🧪️ Exact original picker owners stay readable until their funded transfer.
use super::*;
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
use semio_framework_pixels::{PagedRaster,png_encoding::PagedPngUriWork};
use semio_framework_value::{RetainedWorkPoll,paged::PagedBytes};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn caller()->OriginalJobFixtureCaller{let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128};let mut c=OriginalJobFixtureCaller::admit(OperationId(9417),Generation(1),stock,||Some(1),u64::MAX,1<<28);c.retain_dispatch().unwrap();c}
fn uri(c:&mut OriginalJobFixtureCaller)->PagedPngDataUri{
 let bytes=PagedBytes::try_from_slice(b"fixture").unwrap();let mut work=PagedPngUriWork::new(bytes,1024).ok().unwrap();
 for _ in 0..10000{if work.output_ready(){break}c.with_source_effect(grant(),|effect|work.advance(128,effect)).unwrap_or_else(|_|panic!("fixture effect")).unwrap();}assert!(work.output_ready());let output=work.take_output(grant()).result.unwrap().unwrap().0;work.cancel();
 for _ in 0..10000{if work.terminal_is_empty(){break}let poll=c.with_source_effect(grant(),|effect|work.close_step(32768,effect)).unwrap_or_else(|_|panic!("fixture close effect"));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}assert!(work.terminal_is_empty());output
}
fn close(c:&mut OriginalJobFixtureCaller,owner:&mut PickerPreviews){for _ in 0..100000{if owner.terminal_is_empty(){return}c.with_source_effect(grant(),|effect|owner.close_step(32768,effect)).unwrap_or_else(|_|panic!("catalogue close effect")).unwrap();}panic!("catalogue close stalled")}
fn raster(image:Arc<PagedRaster>)->RasterSceneAsset{RasterSceneAsset{id:String::new(),image,picture:None}}

#[test]
fn neutral_cases_preserve_owners_until_funded_handoff(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️.json")).unwrap();let mut c=caller();
 for row in law["cases"].as_array().unwrap(){
  let same=row["same"].as_array().unwrap();let mut old_assets=Vec::new();let mut new_assets=Vec::new();for (ordinal,flag) in same.iter().enumerate(){let image=Arc::new(PagedRaster::default());let mut before=raster(Arc::clone(&image));before.id=format!("old-{ordinal}");old_assets.push(before);let mut after=raster(if flag.as_bool().unwrap(){image}else{Arc::new(PagedRaster::default())});after.id=format!("renamed-{ordinal}");new_assets.push(after);}
  let mut old=PickerPreviews::default();old.entries=Vec::with_capacity(row["capacity"].as_u64().map_or_else(||same.len().max(row["entries"].as_array().unwrap().len()),|value|value as usize));for ordinal in row["entries"].as_array().unwrap(){let index=ordinal.as_u64().unwrap() as usize;old.entries.push((index,uri(&mut c)));old.settle(index)}old.pending[0]|=1<<8;old.settled[0]|=1<<9;old.job=Some(41);
  let mut new=PickerPreviews::default();let mut proof=PickerReuse::default();let before=old.entries.as_ptr();let old_len=old.entries.len();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};let status=c.turn(denied,|cx|Ok(proof.advance(42,&old,&old_assets,&new_assets,cx)?)).unwrap();assert_eq!(status,PickerReuseStatus::Pending);assert_eq!(old.entries.as_ptr(),before);assert_eq!(old.entries.len(),old_len);
  let mut status=PickerReuseStatus::Pending;for _ in 0..10000{if status!=PickerReuseStatus::Pending{break}status=c.turn(grant(),|cx|Ok(proof.advance(42,&old,&old_assets,&new_assets,cx)?)).unwrap();assert_eq!(old.entries.as_ptr(),before);assert_eq!(old.entries.len(),old_len);}
  let expected=row["reuse"].as_bool().unwrap();assert_eq!(status==PickerReuseStatus::Ready,expected,"{}",row["name"]);
  if expected{assert!(!c.turn(denied,|cx|Ok(proof.transfer(42,&mut old,&mut new,cx)?)).unwrap());assert_eq!(old.entries.as_ptr(),before);assert!(c.turn(grant(),|cx|Ok(proof.transfer(42,&mut old,&mut new,cx)?)).unwrap());assert_eq!(new.entries.as_ptr(),before);assert_eq!(new.entries.len(),old_len);assert_eq!(new.pending,[0;WORDS]);assert_eq!(new.job,None);assert!(!new.is_settled(9));assert_eq!(old.job,Some(41));assert_ne!(old.pending[0]&(1<<8),0);for index in row["ready"].as_array().unwrap(){assert!(new.is_settled(index.as_u64().unwrap() as usize));}}
  close(&mut c,&mut old);close(&mut c,&mut new);
 }c.retire(grant());
}
#[test]
fn changed_build_invalidates_a_partially_proven_catalogue(){
 let mut c=caller();let image=Arc::new(PagedRaster::default());let old_assets=vec![raster(Arc::clone(&image)),raster(Arc::clone(&image))];let new_assets=vec![raster(Arc::clone(&image)),raster(image)];let mut old=PickerPreviews::default();old.entries=Vec::with_capacity(2);old.entries.push((0,uri(&mut c)));old.entries.push((1,uri(&mut c)));let mut proof=PickerReuse::default();assert_eq!(c.turn(grant(),|cx|Ok(proof.advance(1,&old,&old_assets,&new_assets,cx)?)).unwrap(),PickerReuseStatus::Pending);assert_eq!(c.turn(grant(),|cx|Ok(proof.advance(2,&old,&old_assets,&new_assets,cx)?)).unwrap(),PickerReuseStatus::Unavailable);let mut new=PickerPreviews::default();assert!(!c.turn(grant(),|cx|Ok(proof.transfer(1,&mut old,&mut new,cx)?)).unwrap());close(&mut c,&mut old);close(&mut c,&mut new);c.retire(grant());
}

#[test]
fn paid_eviction_keeps_visible_and_previous_windows_and_retires_the_uri() {
 let mut c=caller();let mut previews=PickerPreviews::default();
 for ordinal in 0..=RETAINED_PREVIEWS {previews.entries.push((ordinal,uri(&mut c)));previews.settle(ordinal);previews.ready[ordinal/64]|=1u64<<(ordinal%64);}
 let previous=PickerInterest::default();previous.see(1);previews.set_interest(previous);
 let visible=PickerInterest::default();visible.see(RETAINED_PREVIEWS);previews.set_interest(visible);
 assert!(previews.needs_job());let mut run=PreviewRun::default();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
 c.turn(denied,|cx|run.advance(&mut previews,&[],cx)).unwrap();assert_eq!(previews.entries.len(),RETAINED_PREVIEWS+1);assert!(previews.evicting.is_none());
 for _ in 0..100_000 {if previews.entries.len()==RETAINED_PREVIEWS&&previews.evicting.is_none(){break}c.turn(grant(),|cx|run.advance(&mut previews,&[],cx)).unwrap();}
 assert_eq!(previews.entries.len(),RETAINED_PREVIEWS);assert!(previews.evicting.is_none());assert!(previews.get(0).is_none());assert!(!previews.is_settled(0));assert!(previews.get(1).is_some());assert!(previews.get(RETAINED_PREVIEWS).is_some());
 let back=PickerInterest::default();back.insert(0);previews.set_interest(back);assert_eq!(previews.next(),Some(0));
 close(&mut c,&mut previews);c.retire(grant());
}

#[test]
fn reuse_proof_refuses_a_catalogue_changed_between_turns(){
 let mut c=caller();let image=Arc::new(PagedRaster::default());let old_assets=vec![raster(Arc::clone(&image)),raster(Arc::clone(&image))];let new_assets=vec![raster(Arc::clone(&image)),raster(image)];let mut old=PickerPreviews::default();old.entries=Vec::with_capacity(2);old.entries.push((0,uri(&mut c)));old.entries.push((1,uri(&mut c)));
 let mut proof=PickerReuse::default();assert_eq!(c.turn(grant(),|cx|Ok(proof.advance(1,&old,&old_assets,&new_assets,cx)?)).unwrap(),PickerReuseStatus::Pending);old.epoch+=1;assert_eq!(c.turn(grant(),|cx|Ok(proof.advance(1,&old,&old_assets,&new_assets,cx)?)).unwrap(),PickerReuseStatus::Unavailable);close(&mut c,&mut old);c.retire(grant());
}

#[test]
fn visual_close_drains_an_interrupted_eviction(){
 let mut c=caller();let mut previews=PickerPreviews::default();for ordinal in 0..=RETAINED_PREVIEWS{previews.entries.push((ordinal,uri(&mut c)));previews.settle(ordinal);previews.ready[ordinal/64]|=1u64<<(ordinal%64);}
 let visible=PickerInterest::default();visible.see(RETAINED_PREVIEWS);previews.set_interest(visible);let mut run=PreviewRun::default();c.turn(grant(),|cx|run.advance(&mut previews,&[],cx)).unwrap();assert!(previews.evicting.is_some());run.cancel();assert!(run.terminal_is_empty());close(&mut c,&mut previews);assert!(previews.terminal_is_empty());c.retire(grant());
}

#[test]
fn eviction_failure_never_marks_a_pending_image_unavailable(){
 let mut c=caller();let mut previews=PickerPreviews::default();previews.evicting=Some(ControlledRetirement::retain(uri(&mut c)));let visible=PickerInterest::default();visible.insert(7);previews.set_interest(visible);let run=PreviewRun::default();assert!(!run.refuse_current(&mut previews));assert_eq!(previews.next(),Some(7));assert!(!previews.is_settled(7));close(&mut c,&mut previews);c.retire(grant());
}

#[test]
fn thousand_row_scroll_keeps_the_current_and_previous_windows_bounded(){
 let mut c=caller();let mut previews=PickerPreviews::default();previews.entries=Vec::with_capacity(ASSETS);let mut run=PreviewRun::default();
 for start in (0..ASSETS).step_by(8){
  for ordinal in start..start+8{previews.entries.push((ordinal,uri(&mut c)));previews.settle(ordinal);previews.ready[ordinal/64]|=1u64<<(ordinal%64);previews.epoch+=1;}
  let visible=PickerInterest::default();for ordinal in start..start+8{visible.see(ordinal)}previews.set_interest(visible);
  for _ in 0..100_000{if !previews.eviction_needed()&&previews.evicting.is_none(){break}c.turn(grant(),|cx|run.advance(&mut previews,&[],cx)).unwrap();}
  assert!(!previews.eviction_needed());assert!(previews.evicting.is_none());assert!(previews.entries.len()<=RETAINED_PREVIEWS);for ordinal in start.saturating_sub(8)..start+8{assert!(previews.get(ordinal).is_some(),"missing visible or recent {ordinal}");}
 }
 close(&mut c,&mut previews);c.retire(grant());
}
