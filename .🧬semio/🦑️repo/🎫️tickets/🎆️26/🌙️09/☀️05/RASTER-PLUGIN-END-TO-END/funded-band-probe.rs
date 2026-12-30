//! 🧪️ Funded band demand, cancellation and retirement witness.
#[path="funded-band-candidate.rs"] mod band;
#[path="/Users/ueli/.l/raster/o/3f08/c/p/.cache/w/6fae2defda/🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"] mod effect;
use band::*;
use semio_framework_value::{RetainedCloneGrant,retirement::controlled::ControlledRetirement};
fn jpeg_bands(){
 let path=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/jpeg-band-draft/0.jpeg";
 let input=jpeg_band_offline::JpegDecodeInput{data:std::fs::read(path).unwrap(),max_pixels:16777216,max_bytes:67108864,max_segments:65536,max_working_bytes:536870912};
 let mut decoder=jpeg_band_offline::JpegDecodeJob::new(input).unwrap();decoder.banded().unwrap();let mut count=0;
 for _ in 0..1000000 {
  let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:decoder.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:64};
  let(progress,receipt)=effect::with_effect(grant,1<<40,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(grant));
  if let Some((_,pixels))=decoder.band(){let mut band=FundedBand::new(23,pixels.len()/4/23).unwrap();let mut at=0;while at<pixels.len(){let(copy,capacity,work)=band.demand(&pixels[at..]);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:0,maximum_depth:1};let(n,receipt)=effect::with_effect(grant,work,&mut None,|e|band.advance(&pixels[at..],e)).unwrap();assert!(receipt.fits(grant));at+=n;}assert_eq!(band.bytes().unwrap(),pixels);retire(band);count+=1;decoder.resume().unwrap();}else if progress.done{break}
 }
 assert!(decoder.progress().done);assert!(count>0);retire(decoder);
}
fn retire<T:semio_framework_value::retirement::RetireOwned>(item:T){
 let mut owner=ControlledRetirement::new(item).ok().unwrap();for _ in 0..100000{if owner.terminal_is_empty(){break}let d=owner.next_demand(1<<20).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let step=effect::with_effect(g,1<<20,&mut None,|e|owner.step(g.maximum_copy_bytes,e));assert!(effect::settled(step).result.unwrap().progress().fits(g));}assert!(owner.terminal_is_empty());
}
fn main(){
 for cancel_at in [None,Some(0),Some(1),Some(3)] {
  let input:Vec<u8>=(0..4*257*17).map(|i|(i%251) as u8).collect();let mut job=FundedBand::new(257,17).unwrap();let mut at=0;let mut turn=0;
  loop {
   if cancel_at==Some(turn){job.cancel();let zero=RetainedCloneGrant::default();assert_eq!(effect::with_effect(zero,100,&mut None,|e|job.advance(&input[at..],e)),Err(BandError::Cancelled));assert!(job.bytes().is_none());break}
   let(copy,capacity,work)=job.demand(&input[at..]);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:0,maximum_depth:1};
   for axis in 0..4 {let mut denied=grant;match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes=0,2=>denied.maximum_capacity_bytes=capacity.saturating_sub(1),_=>denied.maximum_depth=0};if (axis==1&&copy==0)||(axis==2&&capacity==0){continue}let (n,receipt)=effect::with_effect(denied,work,&mut None,|e|job.advance(&input[at..],e)).unwrap();assert_eq!(n,0);assert_eq!(receipt,Default::default());}
   let mut actual=None;let(n,receipt)=effect::with_effect(grant,work,&mut actual,|e|job.advance(&input[at..],e)).unwrap();assert!(receipt.fits(grant));if capacity>0{assert_eq!(actual,Some(receipt.retained_capacity_bytes));}at+=n;turn+=1;if at==input.len(){assert_eq!(job.bytes().unwrap(),input);break}
  }
  let mut owner=ControlledRetirement::new(job).ok().unwrap();for _ in 0..100000 {if owner.terminal_is_empty(){break}let d=owner.next_demand(1<<20).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let step=effect::with_effect(g,1<<20,&mut None,|e|owner.step(g.maximum_copy_bytes,e));let step=effect::settled(step).result.unwrap();assert!(step.progress().fits(g));}assert!(owner.terminal_is_empty());
 }
 jpeg_bands();println!("Funded band denial, bytes, JPEG integration, cancellation and retirement passed");
}
