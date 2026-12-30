use semio_framework_image_decoding::{ImageDecodeInput, ImageDecodeJob};
use semio_framework_value::{RetainedAllocationEffect, retained_clone::RetainedCloneGrant};
fn main() {
 let args:Vec<_>=std::env::args_os().collect();let source=std::fs::read_to_string(&args[1]).unwrap();
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/jpeg",data:&source,max_source_bytes:268439552,max_bytes:67108864,max_pixels:2097152,max_chunks:65536}).unwrap();
 let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1048576,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:64};
 let mut turns=0;let mut largest=0;
 loop {
  let before=job.progress();let capacity=job.next_capacity_byte_demand().unwrap();let demand=job.next_work_unit_demand().unwrap();
  assert!(capacity<=grant.maximum_capacity_bytes&&demand<=4096);
  if capacity>0 {
   println!("allocation phase {} bytes {}",before.phase,capacity);
   let mut fuel=4096;let mut actual=None;
   let mut denied=RetainedAllocationEffect{remaining:&mut fuel,actual_bytes:&mut actual,grant:RetainedCloneGrant{maximum_capacity_bytes:capacity-1,..grant},start:4096};
   assert_eq!(job.advance(&source,&mut denied).unwrap(),(before,Default::default()));assert_eq!(denied.performed_work(),0);
  }
  let mut fuel=4096;let mut actual=None;
  let mut effect=RetainedAllocationEffect{remaining:&mut fuel,actual_bytes:&mut actual,grant:RetainedCloneGrant{maximum_capacity_bytes:capacity,..grant},start:4096};
  let (progress,receipt)=job.advance(&source,&mut effect).unwrap();assert!(receipt.copied_items>0&&receipt.fits(grant));assert_eq!(actual.unwrap_or(0),receipt.retained_capacity_bytes);assert!(progress.work-before.work<=4096);
  largest=largest.max(capacity);turns+=1;assert!(turns<100000);if progress.done{break}
 }
 let result=job.result().unwrap();assert_eq!((result.width,result.height),(257,193));std::fs::write(&args[2],&result.pixels).unwrap();
 println!("{turns} turns, largest allocation {largest}, max grant {}",grant.maximum_capacity_bytes);
}
