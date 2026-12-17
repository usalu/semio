#![allow(dead_code,private_interfaces)]
mod semio_ui_prepared {
    #[derive(Debug)] pub struct PreparedRasterProducer { pub key: &'static str, pub generation: Option<u64>, pub closing: bool }
    impl PreparedRasterProducer { pub fn key(&self)->&str {self.key} pub fn begin_close(&mut self){self.closing=true;} }
}
#[derive(Debug,PartialEq,Eq)] enum InteractiveJobCloseStep { Complete{progress:usize}, Pending{progress:usize}, Blocked }
mod semio_framework_job { pub struct StepContext<'a>{pub credits:usize,pub _l:std::marker::PhantomData<&'a ()>} pub type OriginalTurnFailure=(); }
mod semio_renderer_wgpu_scene_state {
    use super::*;
    pub fn close_pending_raster_producer(slot:&mut Option<semio_ui_prepared::PreparedRasterProducer>, cx:&mut semio_framework_job::StepContext<'_>)->Result<InteractiveJobCloseStep,()> {
        if cx.credits==0 {return Ok(InteractiveJobCloseStep::Blocked)}
        cx.credits-=1; *slot=None; Ok(InteractiveJobCloseStep::Complete{progress:1})
    }
}
include!("frame-canvas-raster-batch-dec13.rs");
fn producer(key:&'static str)->semio_ui_prepared::PreparedRasterProducer {semio_ui_prepared::PreparedRasterProducer{key,generation:None,closing:false}}
struct Input { slots: Vec<semio_ui_prepared::PreparedRasterProducer>, capacity:usize, generation:u64 }
impl Input { fn admit(&mut self,mut p:semio_ui_prepared::PreparedRasterProducer)->Result<(),semio_ui_prepared::PreparedRasterProducer> { if self.slots.len()==self.capacity || p.generation.is_some() {return Err(p)} p.generation=Some(self.generation); self.slots.push(p); Ok(()) } }
fn step(batch:&mut FrameCanvasRasterBatch,input:&mut Input)->Result<bool,()> {
 if batch.remaining()==0{return Ok(false)}
 let p=batch.take_next().unwrap();
 match input.admit(p) { Ok(())=>Ok(true), Err(p)=>{batch.restore_last(p).unwrap(); Err(())} }
}
#[test] fn ordered_private_input_and_refusal_ownership() {
 let mut b=FrameCanvasRasterBatch::new(); b.push(producer("a")).unwrap(); b.push(producer("b")).unwrap(); assert!(b.push(producer("a")).is_err());
 let mut input=Input{slots:Vec::new(),capacity:1,generation:42}; assert_eq!(step(&mut b,&mut input),Ok(true)); assert_eq!(step(&mut b,&mut input),Err(()));
 assert_eq!(b.remaining(),1); assert_eq!(input.slots.len(),1); assert_eq!(input.slots[0].generation,Some(42));
 let mut no=semio_framework_job::StepContext{credits:0,_l:std::marker::PhantomData}; assert_eq!(b.close_step(&mut no).unwrap(),InteractiveJobCloseStep::Blocked); assert!(!b.terminal_is_empty()); assert!(b.push(producer("c")).is_err());
 no.credits=1; b.close_step(&mut no).unwrap(); assert!(b.terminal_is_empty());
}
#[test] fn cancellation_at_each_boundary() {
 for stop in 0..=2 { let mut b=FrameCanvasRasterBatch::new(); b.push(producer("a")).unwrap(); b.push(producer("b")).unwrap(); let mut input=Input{slots:Vec::new(),capacity:2,generation:7};
 for _ in 0..stop {step(&mut b,&mut input).unwrap();} let mut cx=semio_framework_job::StepContext{credits:1,_l:std::marker::PhantomData}; while !b.terminal_is_empty() {cx.credits=1; b.close_step(&mut cx).unwrap();} assert_eq!(input.slots.len(),stop);
 }
}
#[test] fn success_keeps_order() {let mut b=FrameCanvasRasterBatch::new(); for k in ["a","b","c"] {b.push(producer(k)).unwrap();} let mut input=Input{slots:Vec::new(),capacity:3,generation:9}; while step(&mut b,&mut input).unwrap() {} assert_eq!(input.slots.iter().map(|p|p.key).collect::<Vec<_>>(),["a","b","c"]); assert!(b.terminal_is_empty());}
