//! 🧪️ Paged and contiguous GIF owners match the independent PNG reference.
use super::*;
use base64::Engine;
use semio_framework_value::{paged::PagedBytes,retained_clone::RetainedCloneGrant,retirement::controlled::ControlledRetirement};
#[path="../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}}
fn run<S:ByteReadSource+RetireOwned>(mut job:GifDecodeJob<S>,expected:&[u8]){
 for _ in 0..100_000{
  let before=job.progress();
  let (progress,receipt)=effect::with_effect(grant(),64,&mut None,|effect|job.advance(effect).unwrap());
  assert!(receipt.fits(grant()));assert!(progress.work-before.work<=64);
  if progress.done{break}
 }
 assert!(job.progress().done);assert_eq!(job.result().unwrap().pixels,expected);
 crate::retirement::tests::drain(job);
}
fn run_paged(mut job:GifDecodeJob<PagedBytes<65536>>,expected:&[u8]){
 for _ in 0..100_000{let before=job.progress();let(progress,receipt)=effect::with_effect(grant(),64,&mut None,|effect|job.advance(effect).unwrap());assert!(receipt.fits(grant()));assert!(progress.work-before.work<=64);if progress.done{break}}
 assert!(job.progress().done);let(image,receipt)=effect::with_effect(grant(),64,&mut None,|effect|job.take_paged_result(effect).unwrap().unwrap());assert!(receipt.fits(grant()));assert_eq!(image.pixels.iter().collect::<Vec<_>>(),expected);
 crate::retirement::tests::drain(job);crate::retirement::tests::drain(image);
}
#[test]
fn gif_paged_original_crosses_source_page_and_preserves_oracle(){
 let law:serde_json::Value=serde_json::from_str(include_str!("cross-page.json")).unwrap();
 let source=base64::engine::general_purpose::STANDARD.decode(law["base64"].as_str().unwrap()).unwrap();
 assert_eq!(source.len(),law["length"].as_u64().unwrap()as usize);
 let expected:Vec<u8>=serde_json::from_value(law["expected"]["pixels"].clone()).unwrap();
 let reference=base64::engine::general_purpose::STANDARD.decode(law["referencePng"].as_str().unwrap()).unwrap();
 let decoder=png::Decoder::new(std::io::Cursor::new(reference));let mut reader=decoder.read_info().unwrap();let mut reference_pixels=vec![0;reader.output_buffer_size()];let info=reader.next_frame(&mut reference_pixels).unwrap();assert_eq!(&reference_pixels[..info.buffer_size()],expected);
 let pages=PagedBytes::<65536>::try_from_slice(&source).unwrap();assert!(pages.contiguous_at(0).unwrap().len()<source.len());let pointer=pages.contiguous_at(0).unwrap().as_ptr();let mut donor=ControlledRetirement::retain(pages);
 let mut denied=grant();denied.maximum_items=0;assert!(effect::with_effect(denied,64,&mut None,|effect|GifDecodeJob::admit_paged(&mut donor,1024,65536,4096,effect).unwrap()).is_none());
 assert_eq!(donor.original().unwrap().contiguous_at(0).unwrap().as_ptr(),pointer);
 let (paged,receipt)=effect::with_effect(grant(),64,&mut None,|effect|GifDecodeJob::admit_paged(&mut donor,1024,65536,4096,effect).unwrap().unwrap());assert!(receipt.fits(grant()));assert!(donor.original().is_none());
 let contiguous=GifDecodeJob::new(GifDecodeInput{data:source,max_pixels:1024,max_bytes:65536,max_chunks:4096}).ok().unwrap();
 run_paged(paged,&expected);run(contiguous,&expected);
}

#[test]
fn raster_capacity_refusal_keeps_the_physical_owner_and_receipt(){
 let law:serde_json::Value=serde_json::from_str(include_str!("cross-page.json")).unwrap();
 let source=base64::engine::general_purpose::STANDARD.decode(law["base64"].as_str().unwrap()).unwrap();
 let limits=|data|GifDecodeInput{data,max_pixels:1024,max_bytes:65536,max_chunks:4096};
 let mut job=GifDecodeJob::new(limits(source.clone())).ok().unwrap();
 job.width=law["rasterCapacity"]["width"].as_u64().unwrap()as usize;job.height=law["rasterCapacity"]["height"].as_u64().unwrap()as usize;job.phase="allocate";
 let required=law["rasterCapacity"]["bytes"].as_u64().unwrap()as usize;
 let mut denied=grant();denied.maximum_capacity_bytes=required-1;let mut actual=None;
 let (progress,receipt)=effect::with_effect(denied,64,&mut actual,|effect|job.advance(effect).unwrap());
 assert_eq!(receipt,Default::default());assert_eq!(actual,None);assert_eq!(progress.work,0);assert_eq!(job.image.pixels.capacity(),0);
 let mut actual=None;let (_,receipt)=effect::with_effect(grant(),64,&mut actual,|effect|job.advance(effect).unwrap());
 assert_eq!(actual,Some(job.image.pixels.capacity()));assert_eq!(receipt.retained_capacity_bytes,job.image.pixels.capacity());assert!(receipt.fits(grant()));
 crate::retirement::tests::drain(job);
 let mut rejected=GifDecodeJob::new(limits(source)).ok().unwrap();
 rejected.image.pixels=Vec::with_capacity(law["rasterCapacity"]["oversizedCapacity"].as_u64().unwrap()as usize);
 let allocated=rejected.image.pixels.capacity();let pointer=rejected.image.pixels.as_ptr();let available=law["rasterCapacity"]["refusalAvailable"].as_u64().unwrap()as usize;
 let receipt=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:allocated,..Default::default()};
 assert_eq!(rejected.account_raster_capacity(receipt,allocated,available),Err(GifDecodeError::CapacityExceeded{allocated,available}));
 assert_eq!(rejected.last_turn_progress(),receipt);assert_eq!(rejected.image.pixels.as_ptr(),pointer);assert_eq!(rejected.image.pixels.capacity(),allocated);
 crate::retirement::tests::drain(rejected);
}

#[test]
fn paged_gif_initializes_multiple_background_bytes_under_64_work(){
 let law:serde_json::Value=serde_json::from_str(include_str!("cross-page.json")).unwrap();let canvas=&law["largeCanvas"];
 let mut bytes=base64::engine::general_purpose::STANDARD.decode(law["base64"].as_str().unwrap()).unwrap();bytes[6]=canvas["width"].as_u64().unwrap()as u8;bytes[8]=canvas["height"].as_u64().unwrap()as u8;
 let pages=PagedBytes::<65536>::try_from_slice(&bytes).unwrap();let mut donor=ControlledRetirement::retain(pages);
 let (mut owner,_)=effect::with_effect(grant(),64,&mut None,|effect|GifDecodeJob::admit_paged(&mut donor,1024,65536,4096,effect).unwrap().unwrap());
 let mut batch=false;
 for _ in 0..100_000{let before=owner.paged_image.as_ref().map_or(0,|image|image.pixels.len());let before_work=owner.progress().work;let (progress,receipt)=effect::with_effect(grant(),64,&mut None,|effect|owner.advance(effect).unwrap());let after=owner.paged_image.as_ref().map_or(0,|image|image.pixels.len());assert!(receipt.fits(grant()));assert!(progress.work-before_work<=64);if after>before+1{assert!(after-before<=canvas["maxBatch"].as_u64().unwrap()as usize);batch=true;break}if progress.done{break}}
 assert!(batch);let width=canvas["width"].as_u64().unwrap()as usize;let height=canvas["height"].as_u64().unwrap()as usize;let mut expected=Vec::new();for _ in 0..width*height{expected.extend_from_slice(&[0,0,0,255])}let white=canvas["whitePixel"].as_u64().unwrap()as usize;expected[white*4..white*4+4].copy_from_slice(&[255,255,255,255]);run_paged(owner,&expected);
}

#[test]
fn paged_gif_raster_retires_with_bounded_release(){
 let pixels=semio_framework_value::paged::PagedBytes::<67108864>::try_from_slice(&vec![0;16384]).unwrap();
 let mut owner=ControlledRetirement::retain(PagedGifRaster{width:64,height:64,pixels});
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:8192,maximum_depth:64};
 for _ in 0..100_000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(grant.maximum_copy_bytes).unwrap();assert!(demand.release_bytes<=grant.maximum_release_bytes);effect::with_effect(grant,64,&mut None,|effect|{let _=owner.step(grant.maximum_copy_bytes,effect);});}
 assert!(owner.terminal_is_empty());
}
