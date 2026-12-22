//! 🧪️ Paged PNG output follows neutral samples independently decoded by Sharp.
use super::*;
use semio_framework_value::{PagedList,RetireOwned,RetainedCloneProgress,paged::PagedBytes,retirement::controlled::ControlledRetirement};
#[path="../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"] mod effect;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn close<T:RetireOwned>(owner:T){let mut owner=ControlledRetirement::new(owner).ok().unwrap();let loan=RetainedCloneGrant{maximum_items:1,..grant()};for _ in 0..10000{if owner.terminal_is_empty(){return}let demand=owner.next_demand(loan.maximum_copy_bytes).unwrap();assert!(demand.release_bytes<=loan.maximum_release_bytes);effect::with_effect(loan,4096,&mut None,|effect|{let _=owner.step(loan.maximum_copy_bytes,effect);});assert!(owner.step_progress().fits(loan));}panic!("paged PNG retirement did not finish")}
fn decode(bytes:&[u8])->PngDecodeJob<PagedBytes<4096>>{
 let mut source=ControlledRetirement::new(PagedBytes::try_from_slice(bytes).unwrap()).ok().unwrap();
 let limits=PngDecodeLimits{max_pixels:16,max_bytes:4096,max_chunks:64};
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
 assert!(effect::with_effect(denied,4096,&mut None,|effect|PngDecodeJob::admit_paged_raster(&mut source,limits,effect)).unwrap().is_none());
 assert!(source.original_is_untouched());
 let (mut decoder,_)=effect::with_effect(grant(),64,&mut None,|effect|PngDecodeJob::admit_paged_raster(&mut source,limits,effect)).unwrap().unwrap();drop(source);
 let mut checked_pixel_funding=false;let mut checked_move=false;for _ in 0..10000{if decoder.progress().done{assert!(checked_pixel_funding&&checked_move);return decoder}if decoder.progress().phase=="chunks"&&decoder.next_work_unit_demand().unwrap()==PagedList::<(usize,usize),65536>::reservation_selection_work_demand()+1&&!checked_move{let mut moved=Box::new(decoder);let step=RetainedCloneGrant{maximum_items:1,..grant()};let (_,receipt)=effect::with_effect(step,64,&mut None,|e|moved.advance(e)).unwrap();assert!(receipt.fits(step));decoder=*moved;let before=decoder.progress();assert_eq!(decoder.next_work_unit_demand().unwrap(),17);let (_,receipt)=effect::with_effect(step,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(step));assert_eq!(decoder.progress().work-before.work,16);checked_move=true;}if decoder.progress().phase=="pixels"&&!checked_pixel_funding{let demand=decoder.next_work_unit_demand().unwrap();assert!(demand>1);let before=decoder.progress();let one=RetainedCloneGrant{maximum_items:1,..grant()};let (after,receipt)=effect::with_effect(one,demand-1,&mut None,|effect|decoder.advance(effect)).unwrap();assert_eq!(after,before);assert_eq!(receipt,RetainedCloneProgress::default());checked_pixel_funding=true;}let step=RetainedCloneGrant{maximum_items:1,..grant()};assert!(decoder.next_work_unit_demand().unwrap()<=64,"PNG action exceeds interactive work");let before=decoder.progress();let (after,receipt)=effect::with_effect(step,64,&mut None,|effect|decoder.advance(effect)).unwrap();assert_ne!(after,before,"funded PNG turn made no progress");assert!(receipt.fits(step));}
 panic!("PNG decode did not finish")
}
#[test] fn paged_png_matches_neutral_sharp_fixture_and_cancels(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️paged-neutral.json")).unwrap();
 for case in fixture["images"].as_array().unwrap(){
  let bytes:Vec<u8>=case["bytes"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
  let expected:Vec<u8>=case["rgba"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
  let mut cancelled=decode(&bytes);cancelled.cancel();assert!(matches!(cancelled.take_paged_result(grant()),Err(PngDecodeError::Cancelled)));close(cancelled);
  let mut decoder=decode(&bytes);let (image,receipt)=decoder.take_paged_result(grant()).unwrap().unwrap();assert!(receipt.fits(grant()));assert_eq!((image.width,image.height),(3,2));
  for (actual,expected) in image.samples.iter().zip(expected.chunks_exact(4)){assert_eq!(actual.as_slice(),expected);}assert_eq!(image.samples.len()*4,expected.len());close(decoder);close(image);
 }
}

#[test] fn fragmented_signature_refusal_preserves_original(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️paged-neutral.json")).unwrap();let bytes:Vec<u8>=fixture["images"][0]["bytes"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();let mut pages=PagedList::<u8,4096>::with_page_items(1);for b in bytes{pages.try_push(b).unwrap()}let mut source=ControlledRetirement::new(PagedBytes::from_retained_bytes(pages)).ok().unwrap();let limits=PngDecodeLimits{max_pixels:16,max_bytes:4096,max_chunks:64};assert!(effect::with_effect(grant(),64,&mut None,|e|PngDecodeJob::admit_paged_raster(&mut source,limits,e)).unwrap().is_none());assert!(source.original_is_untouched());close(source.take_original().unwrap());
}
