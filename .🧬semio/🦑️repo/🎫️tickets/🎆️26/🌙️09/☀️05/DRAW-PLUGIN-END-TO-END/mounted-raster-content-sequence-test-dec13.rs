extern crate self as semio_renderer_wgpu_scene_canvas2d;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_renderer_wgpu_ui_engine;
extern crate self as semio_ui_draw_contract;
use std::mem::size_of;
use semio_framework_job::{Generation,InteractiveJobCloseStep,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure,RetainedCloneGrant,RetainedCloneProgress,StepContext};
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError};
pub use conversion::{FrameCanvasRasterConversion,FrameCanvasRasterStep};
use mounted::{MountedCanvasRasters,MountedCanvasRasterStep};
type UiInstance=();
#[derive(Default)] pub struct Layer{raster_instances:Vec<(String,())>,overlay_raster_instances:Vec<(String,())>}
#[derive(Default)] pub struct DrawList{layers:Vec<Layer>}
#[derive(Debug)] pub enum CanvasSceneAdmission{Invalid,Stale}
#[derive(Clone,Copy)] struct InputCandidate(u64);
struct FrameEffects{raster:Option<CanvasRasterRequests>,awaiting:bool,accepted:bool}
impl FrameEffects{fn is_empty(&self)->bool{self.raster.is_none()&&!self.awaiting&&!self.accepted}}
struct AppFrameAfterChrome{input_candidate:Option<InputCandidate>,resource_input:Option<semio_ui_prepared::PreparedRenderInput>,frame_effects:FrameEffects}
mod scene_interaction{use super::*;
 pub struct CanvasMountedRasterLease(pub u64);
 pub enum CanvasMountedRasterTake{Pending,Complete,Requests{owner:CanvasMountedRasterLease,collector:CanvasRasterRequests,progress:RetainedCloneProgress}}
 pub fn take_mounted_canvas_raster_requests(e:&mut FrameEffects,w:u64,g:RetainedCloneGrant)->Result<CanvasMountedRasterTake,CanvasSceneAdmission>{if e.raster.is_none(){return Ok(CanvasMountedRasterTake::Complete)}if g.maximum_items==0||g.maximum_copy_bytes<16||g.maximum_depth==0{return Ok(CanvasMountedRasterTake::Pending)}e.awaiting=true;Ok(CanvasMountedRasterTake::Requests{owner:CanvasMountedRasterLease(w),collector:e.raster.take().unwrap(),progress:RetainedCloneProgress{copied_items:1,copied_bytes:16,..Default::default()}})}
 pub fn acknowledge_mounted_canvas_rasters(e:&mut FrameEffects,o:&CanvasMountedRasterLease,w:u64,g:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,CanvasSceneAdmission>{if o.0!=w{return Err(CanvasSceneAdmission::Stale)}if !e.awaiting{return Err(CanvasSceneAdmission::Invalid)}if g.maximum_items==0||g.maximum_depth==0{return Ok(None)}e.awaiting=false;e.accepted=true;Ok(Some(RetainedCloneProgress{copied_items:1,..Default::default()}))}
}
fn frame_inline_gate(g:RetainedCloneGrant,_:usize)->Result<Option<InteractiveJobCloseStep>,ValueError>{Ok((g.maximum_items==0||g.maximum_depth==0).then_some(InteractiveJobCloseStep::Pending{progress:Default::default()}))}
fn frame_inline_progress(_:usize)->Result<InteractiveJobCloseStep,ValueError>{Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,..Default::default()}})}
fn frame_receive_close(step:Result<InteractiveJobCloseStep,ValueError>,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let step=step?;cx.consume_retained(step.progress())?;if step.progress().copied_items!=0{cx.consume_fuel(1)}Ok(step)}
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<32,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1024};
const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
#[test] fn mounted_preserves_valid_before_and_after_content_discard(){
 let mut requests=CanvasRasterRequests::new(3,4096);let before=requests.collect("surface","before","{{SMALL}}").unwrap();let bad=requests.collect("surface","bad","data:image/webp;base64,AAAA").unwrap();let after=requests.collect("surface","after","{{SMALL}}").unwrap();let draw=|keys:&[&str]|DrawList{layers:vec![Layer{raster_instances:keys.iter().map(|k|(k.to_string(),())).collect(),overlay_raster_instances:vec![]}]};
 let mut f=AppFrameAfterChrome{input_candidate:Some(InputCandidate(17)),resource_input:Some(semio_ui_prepared::PreparedRenderInput{raster_producers:Default::default(),uploads:Vec::new(),limits:semio_ui_prepared::Limits{max_upload_items:4},preview_generation:11,draw:draw(&[&before,&bad,&after,&bad]),overlay:Some(draw(&[&bad,&after]))}),frame_effects:FrameEffects{raster:Some(requests),awaiting:false,accepted:false}};let mut m=MountedCanvasRasters::default();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<30);let mut saw_discard=false;let mut saw_ready=false;
 for _ in 0..100_000 {let step=caller.turn(GRANT,|cx|m.step(&mut f,cx)).unwrap();if m.test_discarding(){let i=f.resource_input.as_ref().unwrap();assert!(i.draw.layers[0].raster_instances.iter().all(|v|v.0!=bad));assert!(i.overlay.as_ref().unwrap().layers[0].raster_instances.iter().all(|v|v.0!=bad));assert_eq!(i.raster_producers.len(),1);saw_discard=true;}if matches!(step,MountedCanvasRasterStep::Ready){saw_ready=true;break}}
 assert!(saw_discard&&saw_ready);assert!(f.frame_effects.accepted);let i=f.resource_input.as_mut().unwrap();assert_eq!(i.raster_producers.len(),2);assert_eq!(i.draw.layers[0].raster_instances.iter().map(|v|v.0.as_str()).collect::<Vec<_>>(),vec![before.as_str(),after.as_str()]);assert_eq!(i.overlay.as_ref().unwrap().layers[0].raster_instances.iter().map(|v|v.0.as_str()).collect::<Vec<_>>(),vec![after.as_str()]);while let Some(mut p)=i.raster_producers.pop(){assert_eq!(p.original_source().len(),24);p.begin_close();for _ in 0..10000{if p.terminal_is_empty(){break}let q=p.next_close_demands(1<<20).unwrap();p.close_step(q).unwrap();}assert!(p.terminal_is_empty())}i.raster_producers.release_backing_step();caller.retire(STOCK);
}
