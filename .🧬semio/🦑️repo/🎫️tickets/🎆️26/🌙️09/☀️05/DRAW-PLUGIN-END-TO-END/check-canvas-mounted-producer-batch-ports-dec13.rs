extern crate self as semio_ui_arena;
extern crate self as ui_contract;
extern crate self as semio_ui_declaration;
extern crate self as semio_ui_wgpu_hosting;
extern crate self as semio_renderer_wgpu_scene_canvas2d;

pub type NodeId=u64;
pub type UiNodeId=u64;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Rect {pub size:u32}
pub mod ui {
    #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SurfaceKind {Canvas2d,Other}
    pub struct Canvas {pub layers_json:String,pub overlay_layers_json:Option<String>,pub raster_sources_json:Option<String>}
    pub struct UiComponentSceneNode {pub component_kind:SurfaceKind,pub canvas_2d:Option<Canvas>}
}
pub mod scene_slots {
    use super::*;
    pub enum SlotContent<'a>{Scene(&'a ui::UiComponentSceneNode),Image}
    pub struct SceneSlot<'a>{pub node:NodeId,pub document_id:Option<UiNodeId>,pub component_generation:u64,pub content_revision:u64,pub rect:Rect,pub content:SlotContent<'a>}
    #[derive(Default)] pub struct SceneFrameOutput {pub layers:usize,pub rasters:usize}
}
pub mod retained_document_consumer {
    use super::scene_slots::{SceneFrameOutput,SceneSlot};
    use semio_framework_job::{InteractiveJobCloseStep,OriginalTurnFailure,StepContext};
    #[derive(Debug,PartialEq,Eq)]pub enum UiDocumentProducerStep{Pending,Installed,Stale}
    #[derive(Debug,PartialEq,Eq)]pub enum UiDocumentProducerScope{Unmanaged,Managed,Stale}
    pub trait UiDocumentProducerRetirement:Send {
        fn scope(&self,slot:&SceneSlot<'_>,window_id:&str,window_generation:u64)->UiDocumentProducerScope;
        fn progress_witness(&self)->u64;
        fn prepare_original_step(&mut self,slot:&SceneSlot<'_>,output:&mut SceneFrameOutput,window_id:&str,window_generation:u64,candidate_document_generation:u64,cx:&mut StepContext<'_>)->Result<UiDocumentProducerStep,OriginalTurnFailure>;
        fn terminal_is_empty(&self)->bool;
        fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>;
    }
}
pub struct CanvasSceneUpdate;
impl CanvasSceneUpdate {
    pub fn next_close_demand(&self)->Option<semio_framework_job::RetainedCloneGrant>{None}
    pub fn close_step(&mut self,_:semio_framework_job::RetainedCloneGrant)->Option<semio_framework_job::RetainedCloneProgress>{None}
}
pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>}
pub enum CanvasPainterCloseError { Capacity, Layer(()) }
/// 🧯 Preserves the exact close or effect failure and any completed original units.
pub enum CanvasPainterBatchError { Close(CanvasPainterCloseError), Effect(semio_framework_value::ValueError) }
/// 🧾 Keeps the partial receipt with its original close failure.
pub struct CanvasPainterBatchFailure { pub error:CanvasPainterBatchError, pub progress:semio_framework_job::RetainedCloneProgress }
impl CanvasPainterBatchFailure {
    /// 📤 Transfers the original effect failure or a typed-close classification with its receipt.
    pub fn into_value_error(self)->semio_framework_value::ValueError { match self.error {CanvasPainterBatchError::Effect(error)=>error.with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity)=>semio_framework_value::ValueError::invariant("Canvas painter retirement capacity").with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Layer(_))=>semio_framework_value::ValueError::invariant("Canvas layer retirement capacity").with_retained_progress(self.progress)} }
}

pub struct FixturePainterParts; impl FixturePainterParts { fn is_empty(&self)->bool { true } }
pub struct CanvasPainterClose { parts:FixturePainterParts, terminal:bool }
pub enum CanvasPainterCloseStep { Pending, Complete }
impl CanvasPainterClose {
    pub fn next_demand(&self)->Result<semio_framework_job::RetainedCloneGrant,CanvasPainterCloseError>{Ok(Default::default())}
    pub fn close_step(&mut self,_:semio_framework_job::RetainedCloneGrant)->Result<(CanvasPainterCloseStep,semio_framework_job::RetainedCloneProgress),CanvasPainterCloseError>{self.terminal=true;Ok((CanvasPainterCloseStep::Complete,Default::default()))}
    /// 🔂 Retires a bounded run on one original effect with exact partial receipts.
    pub fn close_batch(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,maximum_steps:usize)->Result<(CanvasPainterCloseStep,semio_framework_job::RetainedCloneProgress),CanvasPainterBatchFailure>{
        use semio_framework_job::RetainedCloneProgress;
        let mut left=effect.grant();let mut total=RetainedCloneProgress::default();
        let overhead=std::mem::size_of::<semio_framework_job::RetainedCloneGrant>()+std::mem::size_of::<RetainedCloneProgress>()+std::mem::size_of::<CanvasPainterCloseStep>()+std::mem::size_of::<usize>();
        let limit=if self.parts.is_empty(){maximum_steps.min(16)}else{maximum_steps.min(1)};
        for _ in 0..limit {
            let demand=self.next_demand().map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            if self.terminal{return Ok((CanvasPainterCloseStep::Complete,total))}
            let Some(copy)=demand.maximum_copy_bytes.checked_add(overhead) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            let Some(items)=demand.maximum_items.checked_add(1) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            if left.maximum_items<items||left.maximum_copy_bytes<copy||left.maximum_capacity_bytes<demand.maximum_capacity_bytes||left.maximum_release_bytes<demand.maximum_release_bytes||left.maximum_depth<demand.maximum_depth{return Ok((CanvasPainterCloseStep::Pending,total))}
            match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok((CanvasPainterCloseStep::Pending,total)),Err(error)=>return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})}
            let (step,mut progress)=self.close_step(demand).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            let header=RetainedCloneProgress{copied_items:1,copied_bytes:overhead,..Default::default()};
            progress=progress.checked_add(header).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            total=total.checked_add(progress).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            if progress.copied_items>left.maximum_items||progress.copied_bytes>left.maximum_copy_bytes||progress.retained_capacity_bytes>left.maximum_capacity_bytes||progress.released_bytes>left.maximum_release_bytes{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})}
            left.maximum_items-=progress.copied_items;left.maximum_copy_bytes-=progress.copied_bytes;left.maximum_capacity_bytes-=progress.retained_capacity_bytes;left.maximum_release_bytes-=progress.released_bytes;
            if matches!(step,CanvasPainterCloseStep::Complete){return Ok((step,total))}
        }
        Ok((CanvasPainterCloseStep::Pending,total))
    }

}
impl CanvasGroupPainter {
    pub fn close_begin_demand()->semio_framework_job::RetainedCloneGrant{Default::default()}
    pub fn begin_close(self,_:semio_framework_job::RetainedCloneGrant)->Result<(CanvasPainterClose,semio_framework_job::RetainedCloneProgress),Self>{
        Ok((CanvasPainterClose{parts:FixturePainterParts,terminal:false},Default::default()))
    }
}

use scene_slots::{SceneSlot,SceneFrameOutput};
use semio_framework_job::{OriginalTurnFailure,StepContext,RetainedCloneProgress};
use canvas_mounted_source_acquire::CanvasMountedSourceClaim;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasMountedInstallStep{Pending,Installed,Stale,Refused}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasMountedPainterStep{Pending,Ready,Refused}
pub struct CanvasMountedHandoffTarget<'a>{pub slot:&'a SceneSlot<'a>,pub window_id:&'a str,pub window_generation:u64,pub document_generation:u64,pub bounds:Rect}
pub struct CanvasMountedPainterSettings{
    pub bounds:Rect,pub group_depth:usize,pub item_limit:usize,pub byte_limit:usize,
    pub raster_request_limit:usize,pub raster_source_byte_limit:usize,pub overlay:bool,pub checkerboard:bool,pub empty:bool,
}
#[derive(Default)]pub struct CanvasMountedPainterPrepare;
impl CanvasMountedPainterPrepare {
    pub fn advance_original_step(&mut self,layers:&mut Option<Vec<CanvasLayer>>,rasters:&mut Option<Vec<(String,String)>>,
        output:&mut Option<CanvasGroupPainter>,_:&CanvasSceneUpdate,_:&CanvasMountedPainterSettings,_:&mut StepContext<'_>,
    )->Result<(CanvasMountedPainterStep,bool),OriginalTurnFailure>{
        *output=Some(CanvasGroupPainter{layers:layers.take().unwrap(),rasters:rasters.take().unwrap()});
        Ok((CanvasMountedPainterStep::Ready,true))
    }
    pub fn terminal_is_empty(&self)->bool{true}
    pub fn close_original_step(&mut self,_:&mut Option<Vec<CanvasLayer>>,_:&mut StepContext<'_>)->Result<(bool,bool),OriginalTurnFailure>{Ok((true,false))}
}
#[derive(Default)]pub struct CanvasMountedHandoff;
impl CanvasMountedHandoff {
    pub fn advance_original_step(&mut self,_:CanvasMountedHandoffTarget<'_>,output:&mut SceneFrameOutput,
        painter:&mut Option<CanvasGroupPainter>,update:&mut Option<CanvasSceneUpdate>,hit:&mut Option<String>,
        claim:&mut Option<CanvasMountedSourceClaim>,_:&mut StepContext<'_>,
    )->Result<(CanvasMountedInstallStep,bool),OriginalTurnFailure>{
        let painter=painter.take().unwrap();
        output.layers=painter.layers.len();
        output.rasters=painter.rasters.len();
        update.take().unwrap();
        hit.take().unwrap();
        claim.take().unwrap();
        Ok((CanvasMountedInstallStep::Installed,true))
    }
    pub fn terminal_is_empty(&self)->bool{true}
    pub fn close_original_step(&mut self,_:&mut StepContext<'_>)->Result<(bool,bool),OriginalTurnFailure>{Ok((true,false))}
}
