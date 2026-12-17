
#[test]
fn png_allocations_defer_underfunding_and_occupied_marker(){
 let source="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();let mut checked=0;
 for _ in 0..10000 {
  let phase=job.progress().phase;let needed=job.next_capacity_byte_demand().unwrap();
  if phase=="png" && needed>0 {
   let before=job.progress();let mut marker=Some(99);let turn=effect::with_effect(grant(32),1000,&mut marker,|effect|job.advance_one(source,effect));assert!(turn.result.is_ok());assert_eq!(turn.progress,Default::default());assert_eq!(turn.work,0);assert_eq!(marker,Some(99));assert_eq!(job.progress(),before);
   let mut small=grant(32);small.maximum_capacity_bytes=needed-1;let mut marker=None;let turn=effect::with_effect(small,1000,&mut marker,|effect|job.advance_one(source,effect));assert!(turn.result.is_ok());assert_eq!(turn.progress,Default::default());assert_eq!(turn.work,0);assert!(marker.is_none());assert_eq!(job.progress(),before);checked+=1;
  }
  let mut marker=None;let turn=effect::with_effect(grant(32),1000,&mut marker,|effect|job.advance_one(source,effect));assert!(turn.reconciled);let progress=turn.result.unwrap();if progress.done{assert!(checked>=4);retire(job);return}
 }
 panic!("PNG did not finish");
}

#[test]
fn png_allocation_receipts_match_observed_physical_allocations(){
 use std::sync::atomic::Ordering;
 let source="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();let mut allocations=0;
 for _ in 0..10000 {let mut marker=None;let (turn,born,freed)=effect::with_effect(grant(32),1000,&mut marker,|effect|{crate::ALLOCATED.store(0,Ordering::Relaxed);crate::RELEASED.store(0,Ordering::Relaxed);crate::MEASURE.store(true,Ordering::Relaxed);let turn=job.advance_one(source,effect);crate::MEASURE.store(false,Ordering::Relaxed);(turn,crate::ALLOCATED.load(Ordering::Relaxed),crate::RELEASED.load(Ordering::Relaxed))});
  assert_eq!(turn.progress.retained_capacity_bytes,born);assert_eq!(turn.progress.released_bytes,freed);if born>0{assert_eq!(marker,Some(born));allocations+=1;}assert!(turn.reconciled);if turn.result.unwrap().done{assert!(allocations>=5);retire(job);return}
 }
 panic!("PNG did not finish");
}
