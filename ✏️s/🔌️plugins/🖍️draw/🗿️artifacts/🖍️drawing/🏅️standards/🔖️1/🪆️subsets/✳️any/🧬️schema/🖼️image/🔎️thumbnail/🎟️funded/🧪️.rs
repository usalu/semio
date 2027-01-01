//! 🧪️ Funded thumbnail sampling follows the neutral pixel fixtures.
use super::*;
#[test]
fn incremental_samples_match_neutral_fixture(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["images"].as_array().unwrap().iter().chain(fixture["alpha"].as_array().unwrap()){
  let width=row["width"].as_u64().unwrap() as u32;let height=row["height"].as_u64().unwrap() as u32;let edge=row["edge"].as_u64().unwrap() as u32;
  let source:Vec<u8>=row["source"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
  let expected:Vec<u8>=row["pixels"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
  let image=semio_framework_pixels::PagedRaster{width,height,samples:source.chunks_exact(4).map(|p|[p[0],p[1],p[2],p[3]]).collect()};
  let mut work=ThumbnailWork::admit_edge(semio_framework_pixels::retirement::PagedRasterLease(std::sync::Arc::new(image)),edge,test_grant()).ok().unwrap().0;
  let denied=RetainedCloneGrant{maximum_copy_bytes:0,..test_grant()};assert_eq!(step(&mut work,denied),RetainedCloneProgress::default());assert_eq!(work.pixel,0);
  for _ in 0..100000{if work.output_ready(){break}step(&mut work,test_grant());}assert!(work.output_ready());
  let uri=work.take_output(test_grant()).result.unwrap().unwrap().0;let bytes:Vec<u8>=(0..uri.len()).map(|i|*uri.bytes().retained_bytes().get(i).unwrap()).collect();
  let png=base64_codec::base64_standard_decode(bytes.strip_prefix(b"data:image/png;base64,").unwrap()).unwrap();let mut decoder=png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();let mut decoded=vec![0;decoder.output_buffer_size()];let info=decoder.next_frame(&mut decoded).unwrap();assert_eq!(&decoded[..info.buffer_size()],expected);
  close(&mut work);retire_uri(uri);
 }
}
fn test_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}

fn close(work:&mut ThumbnailWork){
 work.cancel();for _ in 0..100000{if work.terminal_is_empty(){return}
  semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,ValueError>(test_grant(),1<<20,|result|result.as_ref().map_or_else(ValueError::retained_progress,|s|s.progress()),|effect,reply,recover|{assert!(!recover);let result=match work.close_step(32768,effect){RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error()),RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default()))};Ok(reply.complete(result))}).result.unwrap();
 }panic!("thumbnail close stalled")
}

fn step(work:&mut ThumbnailWork,grant:RetainedCloneGrant)->RetainedCloneProgress{step_with_units(work,grant,1<<20)}
fn step_with_units(work:&mut ThumbnailWork,grant:RetainedCloneGrant,units:u64)->RetainedCloneProgress{
 semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,ValueError>(grant,units,|result|result.as_ref().map_or_else(ValueError::retained_progress,|s|s.progress()),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(work.advance(32768,effect)))}).result.unwrap().progress()
}
fn retire_uri(uri:PagedPngDataUri){
 use semio_framework_value::retirement::controlled::ControlledRetirement;
 let mut owner=ControlledRetirement::new(uri).unwrap_or_else(|_|panic!("uri retirement"));for _ in 0..100000{if owner.terminal_is_empty(){return}semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,ValueError>(test_grant(),1<<20,|result|result.as_ref().map_or_else(ValueError::retained_progress,|s|s.progress()),|effect,reply,recover|{assert!(!recover);let result=match owner.step(32768,effect){RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error()),RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default()))};Ok(reply.complete(result))}).result.unwrap();}panic!("uri retirement stalled")
}

#[test]
fn thumbnail_fits_mounted_grant_and_cancels_mid_sample(){
 assert!(ThumbnailWork::admission_demand().copy_bytes<=32768);assert!(2*size_of::<ThumbnailPixels>()+size_of::<PagedRasterUriWork<ThumbnailPixels>>()<=32768);let image=semio_framework_pixels::PagedRaster{width:128,height:128,samples:std::iter::repeat_n([1,2,3,4],128*128).collect()};let mut work=ThumbnailWork::admit(semio_framework_pixels::retirement::PagedRasterLease(std::sync::Arc::new(image)),test_grant()).ok().unwrap().0;
 let one=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:128,..test_grant()};for _ in 0..3{assert!(step(&mut work,one).copied_items>0)}assert_eq!(work.pixel,0);assert_eq!(work.sample,0);assert_eq!(work.sample_stage,3);work.cancel();assert_eq!(step(&mut work,test_grant()),RetainedCloneProgress::default());close(&mut work);
}

#[test]
fn thumbnail_cancel_during_encoding_retires_source_and_output(){
 let image=semio_framework_pixels::PagedRaster{width:48,height:48,samples:std::iter::repeat_n([9,7,5,3],48*48).collect()};let mut work=ThumbnailWork::admit(semio_framework_pixels::retirement::PagedRasterLease(std::sync::Arc::new(image)),test_grant()).ok().unwrap().0;
 for _ in 0..10000{if matches!(&work.phase,Phase::Encoding(_)){break}step(&mut work,test_grant());}assert!(matches!(&work.phase,Phase::Encoding(_)));for _ in 0..3{step(&mut work,test_grant());}assert!(!work.output_ready());close(&mut work);
}

#[test]
fn denied_admission_returns_the_original_lease(){
 let image=std::sync::Arc::new(semio_framework_pixels::PagedRaster{width:1,height:1,samples:std::iter::once([1,2,3,4]).collect()});let original=std::sync::Arc::as_ptr(&image);let mut lease=semio_framework_pixels::retirement::PagedRasterLease(image);
 for axis in 0..3{let mut denied=test_grant();match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes=ThumbnailWork::admission_demand().copy_bytes-1,_=>denied.maximum_depth=0}lease=match ThumbnailWork::admit(lease,denied){Err((_,lease))=>lease,Ok(_)=>panic!("underfunded admission succeeded")};assert_eq!(std::sync::Arc::as_ptr(&lease.0),original);}
 let mut work=ThumbnailWork::admit(lease,test_grant()).ok().unwrap().0;close(&mut work);
}

#[test]
fn low_fuel_turns_progress_within_a_single_pixel(){
 let image=semio_framework_pixels::PagedRaster{width:128,height:128,samples:std::iter::repeat_n([9,7,5,3],128*128).collect()};let mut work=ThumbnailWork::admit(semio_framework_pixels::retirement::PagedRasterLease(std::sync::Arc::new(image)),test_grant()).ok().unwrap().0;
 for _ in 0..64{if work.pixel>0{break}assert!(step_with_units(&mut work,test_grant(),16).copied_items>0)}assert!(work.pixel>0);close(&mut work);
}
