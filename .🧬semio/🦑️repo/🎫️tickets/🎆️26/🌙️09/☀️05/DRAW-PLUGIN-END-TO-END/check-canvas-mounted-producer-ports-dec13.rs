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
pub struct CanvasPainterClose;
pub enum CanvasPainterCloseStep{Complete}
impl CanvasPainterClose {
    pub fn next_demand(&self)->Result<semio_framework_job::RetainedCloneGrant,()>{Ok(Default::default())}
    pub fn close_step(&mut self,_:semio_framework_job::RetainedCloneGrant)->Result<(CanvasPainterCloseStep,semio_framework_job::RetainedCloneProgress),()>{Ok((CanvasPainterCloseStep::Complete,Default::default()))}
}
impl CanvasGroupPainter {
    pub fn close_begin_demand()->semio_framework_job::RetainedCloneGrant{Default::default()}
    pub fn begin_close(self,_:semio_framework_job::RetainedCloneGrant)->Result<(CanvasPainterClose,semio_framework_job::RetainedCloneProgress),Self>{
        Ok((CanvasPainterClose,Default::default()))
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
