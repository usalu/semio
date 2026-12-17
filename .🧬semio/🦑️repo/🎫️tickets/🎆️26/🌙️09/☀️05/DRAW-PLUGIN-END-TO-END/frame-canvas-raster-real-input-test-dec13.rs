use super::*;
use conversion::{FrameCanvasRasterConversion,FrameCanvasRasterStep};
use semio_framework_value::RetainedCloneGrant;
fn grant()->RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:1<<20, maximum_capacity_bytes:1<<20, maximum_release_bytes:1<<20, maximum_depth:32 } }
const PNG:&str="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
fn requests()->CanvasRasterRequests {let mut r=CanvasRasterRequests::new(1,1024);r.collect("surface","layer",PNG).unwrap();r}
fn close_producer(mut producer:semio_ui_prepared::PreparedRasterProducer){producer.begin_close();for _ in 0..10000 {if producer.terminal_is_empty(){return} let g=producer.next_close_demands(1<<20).unwrap();producer.close_step(g).unwrap();}panic!("producer close stalled")}
fn drive(refuse:bool) {
 let mut child=FrameCanvasRasterConversion::new(requests(),42);let mut input=semio_ui_prepared::PreparedRenderInput{raster_producers:Default::default(),uploads:Vec::new(),limits:semio_ui_prepared::Limits{max_upload_items:if refuse {0}else{4}},preview_generation:42};let mut fault=false;
 for _ in 0..100000 {let mut marker=None; match effect::with_effect(grant(),1<<40,&mut marker,|e|child.step(&mut input,e)) {FrameCanvasRasterStep::Pending(progress)=>assert!(progress.fits(grant())),FrameCanvasRasterStep::Complete=>break,FrameCanvasRasterStep::Fault(f,_)=>{assert_eq!(f,"frame raster metadata admission refused");fault=true;break},FrameCanvasRasterStep::Unreconciled(_,_)=>panic!("unreconciled")}}
 assert_eq!(fault,refuse);if refuse {child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){break} let q=child.next_close_demand(1<<20).unwrap();let g=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:(1<<20).max(q.copy_bytes),maximum_capacity_bytes:q.capacity_bytes,maximum_release_bytes:q.release_bytes,maximum_depth:q.depth };let mut marker=None;match effect::with_effect(g,1<<40,&mut marker,|e|child.close_step(e)){FrameCanvasRasterStep::Pending(_)|FrameCanvasRasterStep::Complete=>{},_=>panic!("close fault")}}} assert!(child.terminal_is_empty());assert_eq!(input.raster_producers.len(),usize::from(!refuse));while let Some(producer)=input.raster_producers.pop(){close_producer(producer)} let release=input.raster_producers.next_close_release_byte_demand().unwrap(); if release>0 { let mut marker=None; effect::with_effect(grant(),1<<40,&mut marker,|e|{assert!(e.performed(1).unwrap());input.raster_producers.release_backing_step();}); }
}
#[test] fn converts_and_retires_collector(){drive(false)}
#[test] fn rejected_producer_remains_owned_until_close(){drive(true)}
#[test] fn cancellation_retires_unprocessed_request_and_deque(){let mut child=FrameCanvasRasterConversion::new(requests(),42);child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){return}let q=child.next_close_demand(1<<20).unwrap();let g=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:(1<<20).max(q.copy_bytes),maximum_capacity_bytes:q.capacity_bytes,maximum_release_bytes:q.release_bytes,maximum_depth:q.depth };let mut marker=None;match effect::with_effect(g,1<<40,&mut marker,|e|child.close_step(e)){FrameCanvasRasterStep::Pending(_)|FrameCanvasRasterStep::Complete=>{},_=>panic!("close fault")}}panic!("close stalled")}

#[test]
fn cancellation_after_decoder_turns_preserves_owners(){
 for turns in [1,2,4,8,16,32,64,128,256] {
  let mut child=FrameCanvasRasterConversion::new(requests(),42);let mut input=semio_ui_prepared::PreparedRenderInput{raster_producers:Default::default(),uploads:Vec::new(),limits:semio_ui_prepared::Limits{max_upload_items:4},preview_generation:42};
  for _ in 0..turns {let mut marker=None; match effect::with_effect(grant(),1<<40,&mut marker,|e|child.step(&mut input,e)) {FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Complete=>break,_=>panic!("conversion failed before cancel")}}
  child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){break}let q=child.next_close_demand(1<<20).unwrap();let g=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:(1<<20).max(q.copy_bytes),maximum_capacity_bytes:q.capacity_bytes,maximum_release_bytes:q.release_bytes,maximum_depth:q.depth };let mut marker=None;match effect::with_effect(g,1<<40,&mut marker,|e|child.close_step(e)){FrameCanvasRasterStep::Pending(_)|FrameCanvasRasterStep::Complete=>{},_=>panic!("cancel close failed")}}
  assert!(child.terminal_is_empty(),"cancel stalled after {turns} turns");while let Some(producer)=input.raster_producers.pop(){close_producer(producer)}let release=input.raster_producers.next_close_release_byte_demand().unwrap();if release>0 {let mut marker=None;effect::with_effect(grant(),1<<40,&mut marker,|e|{assert!(e.performed(1).unwrap());input.raster_producers.release_backing_step();});}
 }
}

#[test]
fn exact_quoted_turns_cover_real_canvas_png_conversion() {
 let mut child=FrameCanvasRasterConversion::new(requests(),42);let mut input=semio_ui_prepared::PreparedRenderInput{raster_producers:Default::default(),uploads:Vec::new(),limits:semio_ui_prepared::Limits{max_upload_items:4},preview_generation:42};let mut turns=0;let mut max_work=0;let mut max_capacity=0;let mut max_release=0;
 for _ in 0..100000 {
  if child.terminal_is_empty(){break}
  let demand=child.next_demand(&input,1<<20).unwrap().expect("every live turn quoted");let work=child.next_turn_work(1<<20).unwrap();max_work=max_work.max(work);max_capacity=max_capacity.max(demand.capacity_bytes);max_release=max_release.max(demand.release_bytes);
  let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  if work>0 {let mut marker=None;let denied=effect::with_effect(g,work-1,&mut marker,|e|child.step(&mut input,e));assert!(matches!(denied,FrameCanvasRasterStep::Pending(_)));assert_eq!(marker,None);}
  let mut marker=None;let (step,spent)=effect::with_effect(g,work,&mut marker,|e|{let step=child.step(&mut input,e);(step,e.performed_work())});assert!(spent<=work as u128);match step{FrameCanvasRasterStep::Pending(progress)=>assert!(progress.fits(g)),FrameCanvasRasterStep::Complete=>break,_=>panic!("quoted turn failed")};turns+=1;
 }
 assert!(turns>20);println!("quoted turns={turns} max_work={max_work} max_capacity={max_capacity} max_release={max_release}");assert!(child.terminal_is_empty());let producer=input.raster_producers.pop().unwrap();close_producer(producer);let mut marker=None;effect::with_effect(grant(),1<<40,&mut marker,|e|{assert!(e.performed(1).unwrap());input.raster_producers.release_backing_step();});
}

#[test]
fn independent_encoder_multiple_pixels_match_quoted_output() {
 let pixels:Vec<u8>=(0..256).map(|i|((i*37+11)%256) as u8).collect();let mut encoded=Vec::new();{let mut encoder=png::Encoder::new(&mut encoded,8,8);encoder.set_color(png::ColorType::Rgba);encoder.set_depth(png::BitDepth::Eight);let mut writer=encoder.write_header().unwrap();writer.write_image_data(&pixels).unwrap();}
 let alphabet=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let mut source=String::from("data:image/png;base64,");for chunk in encoded.chunks(3){let n=((chunk[0] as u32)<<16)|((chunk.get(1).copied().unwrap_or(0) as u32)<<8)|(chunk.get(2).copied().unwrap_or(0) as u32);source.push(alphabet[((n>>18)&63)as usize] as char);source.push(alphabet[((n>>12)&63)as usize] as char);source.push(if chunk.len()>1{alphabet[((n>>6)&63)as usize] as char}else{'='});source.push(if chunk.len()>2{alphabet[(n&63)as usize] as char}else{'='});}
 let mut requests=CanvasRasterRequests::new(1,4096);requests.collect("bigger","png",&source).unwrap();let mut child=FrameCanvasRasterConversion::new(requests,42);let mut input=semio_ui_prepared::PreparedRenderInput{raster_producers:Default::default(),uploads:Vec::new(),limits:semio_ui_prepared::Limits{max_upload_items:4},preview_generation:42};
 for _ in 0..100000 {if child.terminal_is_empty(){break}let d=child.next_demand(&input,1<<20).unwrap().unwrap();let w=child.next_turn_work(1<<20).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut marker=None;let (step,spent)=effect::with_effect(g,w,&mut marker,|e|{let v=child.step(&mut input,e);(v,e.performed_work())});assert!(spent<=w as u128);match step{FrameCanvasRasterStep::Pending(progress)=>assert!(progress.fits(g)),FrameCanvasRasterStep::Complete=>break,_=>panic!("encoded PNG quote failed")}}
 assert!(child.terminal_is_empty());let producer=input.raster_producers.pop().unwrap();assert_eq!(producer.original_source(),pixels);close_producer(producer);let mut marker=None;effect::with_effect(grant(),1<<40,&mut marker,|e|{assert!(e.performed(1).unwrap());input.raster_producers.release_backing_step();});
}
