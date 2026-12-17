
extern crate self as semio_framework_job;
extern crate self as semio_renderer_wgpu_contracts;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_renderer_wgpu_scene_canvas2d;
extern crate self as semio_ui_declaration;
extern crate self as semio_ui_theme;
extern crate self as semio_ui_wgpu_hosting;
extern crate self as semio_ui_wgpu_input;

use std::collections::HashMap;
use geometry::Rect;
use canvas::*;
use scene_slots::*;

pub mod layout { pub type ActionDescriptor = u32; }
pub mod ui {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum SurfaceKind { Canvas2d }
}
#[derive(Clone, Copy, Debug)]
pub enum HitKind { Generic }
#[derive(Clone, Copy, Debug)]
pub enum DragAxis { Both }

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize,
    pub maximum_copy_bytes: usize,
    pub maximum_capacity_bytes: usize,
    pub maximum_release_bytes: usize,
    pub maximum_depth: usize,
}
#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress {
    pub copied_items: usize,
    pub copied_bytes: usize,
    pub released_bytes: usize,
}
const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096,
    maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 4 };

pub struct FrameworkWidgetContext<'a> {
    pub input: &'a mut InputDouble,
}
pub struct InputDouble { hits: HitRegistry<layout::ActionDescriptor> }
impl InputDouble {
    fn new() -> Self { Self { hits: HitRegistry::default() } }
    fn reserve_staged_hit(&mut self, hit: HitTarget<layout::ActionDescriptor>) -> Result<StagedHitReservation, HitTarget<layout::ActionDescriptor>> {
        self.hits.reserve(hit)
    }
}

pub struct SceneNode {
    pub component_kind: ui::SurfaceKind,
    pub host_id: String,
    pub surface_id: String,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport(f32);
pub struct SceneOwner {
    pub kind: ui::SurfaceKind,
    pub host_id: String,
    pub surface_id: String,
    pub window_id: String,
    pub window_generation: u64,
    pub document_id: u64,
    pub node: usize,
    pub key: String,
    pub component_generation: u64,
}
pub struct CanvasSceneUpdate {
    pub viewport: Viewport,
    pub owner: SceneOwner,
}
impl CanvasSceneUpdate {
    pub fn next_close_demand(&self) -> Option<RetainedCloneGrant> { None }
    pub fn close_step(&mut self, _: RetainedCloneGrant) -> Option<RetainedCloneProgress> { None }
}
#[derive(Clone, Copy, Debug)]
pub enum CanvasSceneAdmission { Invalid, Stale }
pub enum CanvasSceneAcceptance<E> { Pending, Refused(CanvasSceneAdmission), Surface(E), Accepted }
#[derive(Default)]
pub struct CanvasSceneUpdates<'a>(Option<&'a mut CanvasSceneUpdate>);
impl<'a> CanvasSceneUpdates<'a> {
    pub fn push(&mut self, update: &'a mut CanvasSceneUpdate) -> Result<(), CanvasSceneAdmission> {
        self.0 = Some(update);
        Ok(())
    }
}
pub fn accept_canvas_scene_frame<E>(_: &mut CanvasSceneUpdates<'_>, _: f64, present: impl FnOnce() -> Result<(),E>) -> CanvasSceneAcceptance<E> {
    present().map_or_else(CanvasSceneAcceptance::Surface, |_| CanvasSceneAcceptance::Accepted)
}

pub struct CanvasRasterRequests(Vec<u8>);
pub struct CanvasGroupPainter { painted: usize, raster: Option<CanvasRasterRequests> }
impl CanvasGroupPainter {
    pub fn matches_frame(&self, _: Rect, viewport: Viewport) -> bool { viewport == Viewport(1.0) }
    pub fn has_raster_requests(&self) -> bool { self.raster.as_ref().is_some_and(|r| !r.0.is_empty()) }
    pub fn take_requests(&mut self) -> Option<CanvasRasterRequests> { self.raster.take() }
    pub fn step(&mut self, _: &SceneNode, _: &mut FrameworkWidgetContext<'_>) -> Result<bool, ()> {
        self.painted += 1;
        Ok(self.painted == 2)
    }
    pub fn close_begin_demand() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, ..Default::default() } }
    pub fn begin_close(self, grant: RetainedCloneGrant) -> Result<(CanvasPainterClose, RetainedCloneProgress), Self> {
        if grant.maximum_items == 0 { return Err(self); }
        Ok((CanvasPainterClose(self.raster), RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }
}
pub struct CanvasPainterClose(Option<CanvasRasterRequests>);
pub enum CanvasPainterCloseStep { Pending, Complete }
impl CanvasPainterClose {
    pub fn next_demand(&self) -> Result<RetainedCloneGrant, ()> { Ok(Default::default()) }
    pub fn close_step(&mut self, _: RetainedCloneGrant) -> Result<(CanvasPainterCloseStep, RetainedCloneProgress), ()> {
        self.0 = None;
        Ok((CanvasPainterCloseStep::Complete, Default::default()))
    }
}

fn mount(input: &mut InputDouble, raster: bool) -> SceneFrameOutputBatch {
    let bounds=Rect::new(0.0,0.0,8.0,8.0);
    let node=SceneNode { component_kind: ui::SurfaceKind::Canvas2d, host_id: "host".into(), surface_id: "surface".into() };
    let key="key".to_owned();
    let slot=SceneSlot { node: 1, document_id: Some(5), key: &key, component_generation: 7, rect: bounds, content: SlotContent::Scene(&node) };
    let owner=SceneOwner { kind: ui::SurfaceKind::Canvas2d, host_id:"host".into(), surface_id:"surface".into(), window_id:"window".into(),
        window_generation: 3, document_id: 5, node: 1, key: key.clone(), component_generation: 7 };
    let mut effects=CanvasMountedFrameEffects::new();
    assert!(effects.push(Box::new(CanvasGroupedMountedScene::new(
        CanvasGroupPainter { painted: 0, raster: raster.then(|| CanvasRasterRequests(vec![7])) },
        CanvasSceneUpdate { viewport: Viewport(1.0), owner }, bounds, "host".into(),
    ))).is_ok());
    let mut ctx=FrameworkWidgetContext{input};
    let mut cursor=ScenePaintCursor::default();
    let mut progress=RetainedCloneProgress::default();
    assert!(matches!(effects.paint_slot("other",3,&slot,&mut cursor,&mut ctx,GRANT,&mut progress),ScenePaintStep::Fault));
    for _ in 0..2 {
        assert!(matches!(effects.paint_slot("window",3,&slot,&mut cursor,&mut ctx,GRANT,&mut progress),ScenePaintStep::Pending));
    }
    assert!(matches!(effects.paint_slot("window",3,&slot,&mut cursor, &mut ctx,Default::default(),&mut progress),ScenePaintStep::Pending));
    assert!(!ctx.input.hits.has_reservations());
    assert!(matches!(effects.paint_slot("window",3,&slot,&mut cursor,&mut ctx,GRANT,&mut progress),ScenePaintStep::Complete));
    assert!(ctx.input.hits.has_reservations());
    assert_eq!(ctx.input.hits.publish(),0);
    let mut output=SceneFrameOutput::default();
    assert!(output.install(Box::new(effects)).is_ok());
    assert_eq!(output.prepare_step(GRANT).0,Ok(false));
    assert_eq!(output.prepare_step(GRANT).0,Ok(true));
    assert!(output.seal());
    let reservations=output.prepared_mut::<CanvasMountedFrameEffects>().unwrap().prepared_hits().unwrap();
    assert!(ctx.input.hits.activate(&reservations));
    let mut outputs=SceneFrameOutputBatch::default();
    assert!(outputs.push_prepared(&mut output));
    outputs
}
fn finish(outputs: &mut SceneFrameOutputBatch) {
    for _ in 0..12 {
        if outputs.is_empty() { return; }
        outputs.close_step(GRANT).unwrap();
    }
    panic!("mounted owner did not retire");
}
#[test]
fn canvas_hit_preserves_paint_order_after_payload_handoff() {
    let mut input=InputDouble::new();
    let mut outputs=mount(&mut input,false);
    assert!(input.hits.register(HitTarget { rect:Rect::new(0.0,0.0,8.0,8.0),event:None,control_id:Some("overlay".into()),kind:HitKind::Generic,drag_axis:None,drag_data:None }));
    assert!(commit_prepared_canvas_frame(&mut outputs,1.0,|| Ok::<(),()>(())).is_ok());
    assert_eq!(input.hits.publish(),1);
    assert_eq!(input.hits.resolve(1.0,1.0).unwrap().control_id.as_deref(),Some("overlay"));
    finish(&mut outputs);
}
#[test]
fn transfer_and_exact_acknowledgement_gate_raster_presentation() {
    let mut input=InputDouble::new();
    let mut outputs=mount(&mut input,true);
    assert!(matches!(take_mounted_canvas_raster_requests(&mut outputs,11,Default::default()),Ok(CanvasMountedRasterTake::Pending)));
    let CanvasMountedRasterTake::Requests { owner, collector, progress } = take_mounted_canvas_raster_requests(&mut outputs,11,GRANT).unwrap() else { panic!("expected collector"); };
    assert_eq!(collector.0, &[7]);
    assert_eq!(progress.copied_items,1);
    assert!(commit_prepared_canvas_frame::<()>(&mut outputs,1.0,|| panic!("raster was not admitted")).is_err());
    assert!(matches!(acknowledge_mounted_canvas_rasters(&mut outputs,&owner,12,GRANT),Err(CanvasSceneAdmission::Stale)));
    assert!(acknowledge_mounted_canvas_rasters(&mut outputs,&owner,11,Default::default()).unwrap().is_none());
    assert!(acknowledge_mounted_canvas_rasters(&mut outputs,&owner,11,GRANT).unwrap().is_some());
    assert!(acknowledge_mounted_canvas_rasters(&mut outputs,&owner,11,GRANT).is_err());
    assert!(commit_prepared_canvas_frame(&mut outputs,1.0,|| Ok::<(),()>(())).is_ok());
    finish(&mut outputs);
    while input.hits.retire_step() {}
    let mut newer=mount(&mut input,true);
    assert!(matches!(acknowledge_mounted_canvas_rasters(&mut newer,&owner,11,GRANT),Err(CanvasSceneAdmission::Stale)));
    finish(&mut newer);
}
