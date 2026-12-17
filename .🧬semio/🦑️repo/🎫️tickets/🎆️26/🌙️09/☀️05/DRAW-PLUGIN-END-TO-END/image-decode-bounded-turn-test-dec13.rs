use crate::effect;
use semio_framework_value::RetainedCloneGrant;
use crate::decode::{ImageDecodeInput,ImageDecodeJob,ImageDecodeError};
fn retire<T:semio_framework_value::retirement::RetireOwned>(value:T){
 let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);
 for _ in 0..2_000_000 {if owner.terminal_is_empty(){return} let body=1<<20;let demand=owner.next_demand(body).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let mut actual=None;let turn=effect::with_effect(g,1<<40,&mut actual,|effect|owner.step(body,effect));match turn{semio_framework_value::RetainedWorkPoll::Complete(outcome)=>{outcome.result.unwrap();},semio_framework_value::RetainedWorkPoll::Pending{..}=>{}} }
 panic!("retirement stalled");
}
fn grant(items:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:1048576,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:32}}
#[test]
fn malformed_source_returns_failed_turn_receipt(){
 let source="data:image/png;base64,@@@@";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();
 let mut successful=0;
 loop {let mut actual=None;let turn=effect::with_effect(grant(32),1000,&mut actual,|effect|job.advance_one(source,effect));
  match turn.result {Ok(_) => {if turn.progress.copied_items>0{successful+=1} assert!(turn.progress.copied_items<=1);}, Err(_) => {assert!(successful>0);assert!(turn.reconciled);assert_eq!(turn.progress.copied_items,1);assert!(turn.work>0);break} }
 }
 retire(job);
}
#[test]
fn cancellation_returns_zero_new_receipt(){
 let source="data:image/png;base64,AAAA";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();
 let mut actual=None;let first=effect::with_effect(grant(1),1000,&mut actual,|effect|job.advance_one(source,effect));assert!(first.result.is_ok());assert!(first.work>0);let before=job.progress();job.cancel();let mut actual=None;
 let cancelled=effect::with_effect(grant(8),1000,&mut actual,|effect|job.advance_one(source,effect));assert!(matches!(cancelled.result,Err(ImageDecodeError::Cancelled)));assert!(cancelled.reconciled);assert_eq!(cancelled.progress,Default::default());assert_eq!(cancelled.work,0);assert_eq!(job.progress(),before);retire(job);
}

#[test]
fn malformed_png_returns_child_failure_receipt(){
 let source="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAAAAAAAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();let mut png_turns=0;
 for _ in 0..10000 {let phase=job.progress().phase;let mut actual=None;let turn=effect::with_effect(grant(32),1000,&mut actual,|effect|job.advance_one(source,effect));
  if phase=="png" && turn.result.is_ok(){png_turns+=1;}
  if turn.result.is_err(){assert_eq!(phase,"png");assert!(png_turns>0);assert!(turn.reconciled);assert!(turn.progress.copied_items>0);assert!(turn.work>0);retire(job);return}
 }
 panic!("malformed PNG was not rejected");
}

#[test]
fn malformed_jpeg_refuses_unproven_child_receipt(){
 let source="data:image/jpeg;base64,/9j/2wAEAAD/2Q==";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/jpeg",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();
 for _ in 0..10000 {let phase=job.progress().phase;let mut actual=None;let turn=effect::with_effect(grant(32),100000,&mut actual,|effect|job.advance_one(source,effect));
  if turn.result.is_err(){assert_eq!(phase,"jpeg");assert!(!turn.reconciled);assert!(turn.work>0);retire(job);return}
 }
 panic!("malformed JPEG was not rejected");
}

#[test]
fn independent_png_library_rejects_same_bad_crc(){
 let bytes: &[u8]=&[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,0,0,0,0,0,0,0,13,73,68,65,84,120,156,99,248,207,192,240,31,0,5,0,1,255,137,153,61,29,0,0,0,0,73,69,78,68,174,66,96,130];
 let decoder=png::Decoder::new(std::io::Cursor::new(bytes));assert!(decoder.read_info().is_err());
}

#[test]
fn binary_allocation_carries_original_marker(){
 let source="data:image/png;base64,AAAAAAAAAAA=";
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();
 for _ in 0..1000 {let mut actual=None;let turn=effect::with_effect(grant(32),1000,&mut actual,|effect|job.advance_one(source,effect));
  if turn.progress.retained_capacity_bytes>0{assert_eq!(actual,Some(turn.progress.retained_capacity_bytes));assert!(turn.reconciled);retire(job);return}
  if turn.result.is_err(){panic!("failed before source allocation")}
 }
 panic!("source allocation did not occur");
}

#[test]
fn occupied_allocation_marker_defers_source_without_mutation(){
 let source="data:image/png;base64,AAAAAAAAAAA=";let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();
 while job.next_capacity_byte_demand().unwrap()==0{let mut marker=None;let turn=effect::with_effect(grant(1),1000,&mut marker,|effect|job.advance_one(source,effect));assert!(turn.result.is_ok());}
 let before=job.progress();let mut marker=Some(99);let turn=effect::with_effect(grant(32),1000,&mut marker,|effect|job.advance_one(source,effect));assert!(turn.result.is_ok());assert_eq!(turn.progress,Default::default());assert_eq!(turn.work,0);assert_eq!(marker,Some(99));assert_eq!(job.progress(),before);retire(job);
}
#[test]
fn multi_item_driver_yields_after_first_physical_allocation(){
 let source="data:image/png;base64,AAAAAAAAAAA=";let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();
 for _ in 0..1000{let mut marker=None;let result=effect::with_effect(grant(128),100000,&mut marker,|effect|job.advance(source,effect)).unwrap();if result.1.retained_capacity_bytes>0{assert_eq!(marker,Some(result.1.retained_capacity_bytes));retire(job);return}}
 panic!("source allocation did not occur");
}

#[test]
fn valid_png_matches_independent_decoder(){
 let source="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
 let bytes:&[u8]=&[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,31,21,196,137,0,0,0,13,73,68,65,84,120,156,99,248,207,192,240,31,0,5,0,1,255,137,153,61,29,0,0,0,0,73,69,78,68,174,66,96,130];
 let mut oracle=png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();let mut out=vec![0;oracle.output_buffer_size()];let info=oracle.next_frame(&mut out).unwrap();
 let mut job=ImageDecodeJob::new(ImageDecodeInput{mime:"image/png",data:source,max_source_bytes:1024,max_bytes:1024,max_pixels:64,max_chunks:16}).unwrap();let mut unknown=0;
 for _ in 0..10000 {let phase=job.progress().phase;let mut actual=None;let turn=effect::with_effect(grant(32),1000,&mut actual,|effect|job.advance_one(source,effect));assert!(turn.progress.fits(grant(32)));if !turn.reconciled{unknown+=1;println!("unreconciled phase={phase} capacity={} marker={actual:?}",turn.progress.retained_capacity_bytes)} let progress=turn.result.unwrap();if progress.done{assert_eq!(job.result().unwrap().pixels,&out[..info.buffer_size()]);println!("valid PNG unreconciled turns={unknown}");retire(job);return}}
 panic!("valid PNG did not finish");
}
