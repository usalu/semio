use super::*;
use semio_framework_value::{RetainedCloneGrant,RetainedWorkPoll};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use conversion::{CanvasRasterConversion,CanvasRasterConversionStep};
fn grant()->RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:1<<20, maximum_capacity_bytes:1<<20, maximum_release_bytes:1<<20, maximum_depth:32 } }
fn retire<T:RetireOwned>(owner:&mut ControlledRetirement<T>) { for _ in 0..100000 { if owner.terminal_is_empty(){return} let demand=owner.next_demand(1<<20).unwrap(); let g=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth }; let mut marker=None; match effect::with_effect(g,1<<40,&mut marker,|effect|owner.step(1<<20,effect)){RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending{..}=>{}} } panic!("retirement stalled") }
#[test]
fn canvas_url_becomes_private_producer_with_owned_cleanup() {
 let source="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
 let mut requests=CanvasRasterRequests::new(1,1024); requests.collect("surface","layer",source).unwrap(); assert!(requests.has_requests()); let request=requests.take_next_owned().unwrap(); assert!(!requests.has_requests());
 let mut marker=None; let (mut owner,_)=effect::with_effect(grant(),1<<40,&mut marker,|e|CanvasRasterConversion::new(request,42,e)).ok().unwrap();
 let mut allocation_turns=0;
 for _ in 0..10000 { let mut marker=None; match effect::with_effect(grant(),1<<40,&mut marker,|e|owner.step(e)) { CanvasRasterConversionStep::Pending(progress)=>{assert!(progress.fits(grant())); if progress.retained_capacity_bytes>0 {assert_eq!(marker,Some(progress.retained_capacity_bytes)); allocation_turns+=1}}, CanvasRasterConversionStep::Cleanup=>break, CanvasRasterConversionStep::Fault(f,_)=>panic!("conversion: {}",f), CanvasRasterConversionStep::Unreconciled(_,_)=>panic!("unreconciled conversion") } }
 assert!(allocation_turns>=5); retire(owner.decoder_retirement().unwrap()); retire(owner.request_retirement().unwrap()); if let Some(image)=owner.image_retirement(){retire(image)}
 assert!(owner.take_ready(41,grant()).is_none()); let (mut producer,_)=owner.take_ready(42,grant()).expect("private producer");
 let bytes:&[u8]=&[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,31,21,196,137,0,0,0,13,73,68,65,84,120,156,99,248,207,192,240,31,0,5,0,1,255,137,153,61,29,0,0,0,0,73,69,78,68,174,66,96,130]; let mut oracle=png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap(); let mut pixels=vec![0;oracle.output_buffer_size()]; let info=oracle.next_frame(&mut pixels).unwrap(); assert_eq!(producer.original_source(),&pixels[..info.buffer_size()]);
 assert!(producer.bind_frame_generation(42)); assert!(!producer.bind_frame_generation(43)); producer.begin_close(); for _ in 0..10000 { if producer.terminal_is_empty(){break} let g=producer.next_close_demands(1<<20).unwrap(); producer.close_step(g).unwrap(); } assert!(producer.terminal_is_empty()); assert!(owner.terminal_is_empty()); assert!(owner.reap(grant()).is_some());
}
#[test]
fn jpeg_is_refused_without_decoder_activation() {
 let mut requests=CanvasRasterRequests::new(1,1024);requests.collect("jpeg","layer","data:image/jpeg;base64,/9j/2Q==").unwrap();let mut marker=None;let (mut owner,_)=effect::with_effect(grant(),1<<40,&mut marker,|e|CanvasRasterConversion::new(requests.take_next_owned().unwrap(),44,e)).ok().unwrap();let mut marker=None;assert!(matches!(effect::with_effect(grant(),1<<40,&mut marker,|e|owner.step(e)),CanvasRasterConversionStep::Fault("raster decoder admission refused",_)));owner.begin_close();retire(owner.request_retirement().unwrap());let rejected=owner.rejected().unwrap();for _ in 0..10000 {if rejected.terminal_is_empty(){break} let g=rejected.next_close_demands(1<<20).unwrap();rejected.close_step(g).unwrap();}assert!(rejected.terminal_is_empty());assert!(owner.terminal_is_empty());
}
