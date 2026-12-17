use super::*;

const JPEG: &str = "data:image/jpeg;base64,{{JPEG}}";
const JPEG_TRUNCATED: &str = "data:image/jpeg;base64,{{JPEG_TRUNCATED}}";
const PNG_CORRUPT: &str = "{{CORRUPT}}";
const JPEG_RGBA: &[u8] = &[{{RGBA}}];

fn frame_turn(c:&mut FrameCanvasRasterConversion, i:&mut semio_ui_prepared::PreparedRenderInput)->FrameCanvasRasterStep {
 let mut marker=None;let work=c.next_turn_work(1<<20).unwrap();effect::with_effect(grant(),work,&mut marker,|e|c.step(i,e))
}

#[test]
fn managed_jpeg_enters_private_input_with_oracle_pixels() {
 let mut c=child(JPEG);let mut i=input();let mut complete=false;
 for _ in 0..100_000 {match frame_turn(&mut c,&mut i){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Complete=>{complete=true;break},FrameCanvasRasterStep::Fault(f,_)=>panic!("JPEG frame fault: {f}"),FrameCanvasRasterStep::Unreconciled(_,_)=>panic!("JPEG receipt")}}
 assert!(complete&&c.terminal_is_empty());assert_eq!(i.raster_producers.len(),1);let actual=i.raster_producers.last_mut().unwrap().original_source();assert_eq!(actual.len(),JPEG_RGBA.len());assert_eq!(actual,JPEG_RGBA);close_input(&mut i);
}

#[test]
fn malformed_png_and_jpeg_never_publish() {
 for (source,is_jpeg) in [(PNG_CORRUPT,false),(JPEG_TRUNCATED,true)] {let mut c=child(source);let mut i=input();let mut failed=false;let mut locked=false;let mut admitted=false;
  for _ in 0..100_000 {let step=frame_turn(&mut c,&mut i);admitted|=c.conversion.as_ref().is_some_and(|o|o.decoder.is_some());assert_eq!(i.raster_producers.len(),0);match step{FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Fault(_,_)=>{failed=true;break},FrameCanvasRasterStep::Unreconciled(_,_)=>{locked=true;break},FrameCanvasRasterStep::Complete=>panic!("malformed accepted")}}
  assert!(failed||locked,"malformed input stalled");assert!(!is_jpeg||admitted,"JPEG was rejected before decoder admission");if locked {assert!(!cfg!(jpeg_receipts));assert!(c.next_demand(&i,1<<20).is_err());std::mem::forget(c)}else{close(&mut c)}close_input(&mut i);
 }
}

#[test]
fn cancel_jpeg_after_decoder_retirement_before_workspace_credit_release() {
 let mut c=child(JPEG);let mut i=input();let mut reached=false;
 for _ in 0..100_000 {
  if c.conversion.as_ref().is_some_and(|o|o.workspace_release_demand().is_some()&&o.decoder.as_ref().is_none_or(|d|d.terminal_is_empty())) {reached=true;break}
  match frame_turn(&mut c,&mut i){FrameCanvasRasterStep::Pending(_)=>{},_=>panic!("workspace boundary not reached")}
 }
 assert!(reached,"workspace release boundary not reached");assert_eq!(i.raster_producers.len(),0);close(&mut c);assert_eq!(i.raster_producers.len(),0);close_input(&mut i);
}
