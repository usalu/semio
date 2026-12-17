//! 🧪️ Funded large PNG page custody and independent RGBA oracle.
use super::*;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_testing_allocator::observe_retirement_allocations as observed;
#[path="../../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"] mod effect;

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1024*1024,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:1024*1024,maximum_depth:4096}}
fn close<T:RetireOwned>(value:T){
 let mut owner=ControlledRetirement::new(value).ok().unwrap();
 let loan=RetainedCloneGrant{maximum_items:1,..grant()};
 for _ in 0..30_000{
  if owner.terminal_is_empty(){return}
  let demand=owner.next_demand(loan.maximum_copy_bytes).unwrap();
  assert!(demand.release_bytes<=loan.maximum_release_bytes,"unfundable release {}",demand.release_bytes);
  let (_,heap)=effect::with_effect(loan,4096,&mut None,|effect|observed(||owner.step(loan.maximum_copy_bytes,effect)));
  let receipt=owner.step_progress();assert!(receipt.fits(loan));
  assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));
 }
 panic!("retirement did not finish");
}
fn prove_png(name:&str,ordinary:bool,cancel_at_result:bool){
 let dir=std::env::var_os("SEMIO_PNG_PROOF_DIR").expect("run the ticket Sharp oracle first");
 let bytes=std::fs::read(std::path::Path::new(&dir).join(name)).unwrap();
 let expected=std::fs::read(std::path::Path::new(&dir).join("paged-png-proof.rgba")).unwrap();
 if ordinary{assert_eq!(bytes.len(),3_549_557);}else{assert_eq!(bytes[28],1);}assert_eq!(expected.len(),960*960*4);
 let pages=PagedBytes::<8_388_608>::try_from_slice(&bytes).unwrap();
 let mut cancelled_source=ControlledRetirement::new(pages).ok().unwrap();
 let limits=PngDecodeLimits{max_pixels:16_777_216,max_bytes:8_388_608,max_chunks:65_536};
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
 assert!(effect::with_effect(denied,4096,&mut None,|effect|PngDecodeJob::admit_paged_raster(&mut cancelled_source,limits,effect)).unwrap().is_none());
 assert!(cancelled_source.original_is_untouched());
 let (mut cancelled,_)=effect::with_effect(grant(),4096,&mut None,|effect|PngDecodeJob::admit_paged_raster(&mut cancelled_source,limits,effect)).unwrap().unwrap();
 cancelled.cancel();
 assert!(matches!(effect::with_effect(grant(),4096,&mut None,|effect|cancelled.advance(effect)),Err(PngDecodeError::Cancelled)));
 drop(cancelled_source);close(cancelled);
 let pages=PagedBytes::<8_388_608>::try_from_slice(&bytes).unwrap();
 let mut source=ControlledRetirement::new(pages).ok().unwrap();
 let limits=PngDecodeLimits{max_pixels:16_777_216,max_bytes:8_388_608,max_chunks:65_536};
 let (mut decoder,_)=effect::with_effect(grant(),4096,&mut None,|effect|PngDecodeJob::admit_paged_raster(&mut source,limits,effect)).unwrap().unwrap();
 drop(source);
 for _ in 0..10_000_000{
  if decoder.progress().done{break}
  let (progress,receipt)=effect::with_effect(grant(),4096,&mut None,|effect|decoder.advance(effect)).unwrap();
  assert!(receipt.fits(grant()));
  if progress.done{break}
 }
 assert!(decoder.progress().done);
 if cancel_at_result{decoder.cancel();assert!(matches!(decoder.take_paged_result(grant()),Err(PngDecodeError::Cancelled)));close(decoder);return;}
 let (image,_)=decoder.take_paged_result(grant()).unwrap().unwrap();
 assert_eq!((image.width,image.height),(960,960));
 assert_eq!(image.samples.len()*4,expected.len());
 for (sample,reference) in image.samples.iter().zip(expected.chunks_exact(4)){assert_eq!(sample.as_slice(),reference);}
 close(decoder);close(image);
}

#[test] fn paged_png_matches_sharp_and_retires_under_original_loan(){prove_png("paged-png-proof.png",true,false);prove_png("paged-png-adam7.png",false,false);}
#[test] fn completed_png_cancel_retains_samples_for_page_retirement(){prove_png("paged-png-proof.png",true,true);prove_png("paged-png-adam7.png",false,true);}
