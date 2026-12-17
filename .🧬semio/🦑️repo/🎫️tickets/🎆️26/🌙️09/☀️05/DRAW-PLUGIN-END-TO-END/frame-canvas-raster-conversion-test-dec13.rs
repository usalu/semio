use super::*;
use conversion::{FrameCanvasRasterConversion,FrameCanvasRasterStep};
use semio_framework_value::RetainedCloneGrant;
fn grant()->RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:1<<20, maximum_capacity_bytes:1<<20, maximum_release_bytes:1<<20, maximum_depth:32 } }
const PNG:&str="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";
fn requests()->CanvasRasterRequests {let mut r=CanvasRasterRequests::new(1,1024);r.collect("surface","layer",PNG).unwrap();r}
fn close_producer(mut producer:semio_ui_prepared::PreparedRasterProducer){producer.begin_close();for _ in 0..10000 {if producer.terminal_is_empty(){return} let g=producer.next_close_demands(1<<20).unwrap();producer.close_step(g).unwrap();}panic!("producer close stalled")}
fn drive(refuse:bool) {
 let mut child=FrameCanvasRasterConversion::new(requests(),42);let mut input=semio_ui_prepared::PreparedRenderInput{producers:Vec::new(),refuse,generation:42};let mut fault=false;
 for _ in 0..100000 {let mut marker=None; match effect::with_effect(grant(),1<<40,&mut marker,|e|child.step(&mut input,e)) {FrameCanvasRasterStep::Pending(progress)=>assert!(progress.fits(grant())),FrameCanvasRasterStep::Complete=>break,FrameCanvasRasterStep::Fault(f,_)=>{assert_eq!(f,"refused");fault=true;break},FrameCanvasRasterStep::Unreconciled(_,_)=>panic!("unreconciled")}}
 assert_eq!(fault,refuse);if refuse {child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){break} let q=child.next_close_demand(1<<20).unwrap();let g=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:(1<<20).max(q.copy_bytes),maximum_capacity_bytes:q.capacity_bytes,maximum_release_bytes:q.release_bytes,maximum_depth:q.depth };let mut marker=None;match effect::with_effect(g,1<<40,&mut marker,|e|child.close_step(e)){FrameCanvasRasterStep::Pending(_)|FrameCanvasRasterStep::Complete=>{},_=>panic!("close fault")}}} assert!(child.terminal_is_empty());assert_eq!(input.producers.len(),usize::from(!refuse));for producer in input.producers {close_producer(producer)}
}
#[test] fn converts_and_retires_collector(){drive(false)}
#[test] fn rejected_producer_remains_owned_until_close(){drive(true)}
#[test] fn cancellation_retires_unprocessed_request_and_deque(){let mut child=FrameCanvasRasterConversion::new(requests(),42);child.begin_close();for _ in 0..100000 {if child.terminal_is_empty(){return}let q=child.next_close_demand(1<<20).unwrap();let g=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:(1<<20).max(q.copy_bytes),maximum_capacity_bytes:q.capacity_bytes,maximum_release_bytes:q.release_bytes,maximum_depth:q.depth };let mut marker=None;match effect::with_effect(g,1<<40,&mut marker,|e|child.close_step(e)){FrameCanvasRasterStep::Pending(_)|FrameCanvasRasterStep::Complete=>{},_=>panic!("close fault")}}panic!("close stalled")}
