//! 🧪 Test the exact frame-wide Canvas effect aggregate with bounded child doubles.

extern crate self as semio_framework_job;
extern crate self as semio_ui_wgpu_hosting;
extern crate self as semio_renderer_wgpu_contracts;
pub struct FrameworkWidgetContext<'a>(std::marker::PhantomData<&'a ()>);
pub mod scene_slots {
    use super::{RetainedCloneGrant, RetainedCloneProgress};
    pub trait SceneFrameEffects: std::any::Any + Send {
        fn next_prepare_demand(&self) -> RetainedCloneGrant;
        fn next_close_demand(&self) -> RetainedCloneGrant;
        fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress);
    }
    pub struct SceneSlot<'a>(pub &'a str);
    pub struct ScenePaintCursor;
    #[derive(Debug,PartialEq)] pub enum ScenePaintStep { Pending, Complete, Fault }
}
#[derive(Clone, Copy, Default)] pub struct RetainedCloneGrant { pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize, pub maximum_release_bytes:usize, pub maximum_depth:usize }
#[derive(Default)] pub struct RetainedCloneProgress { pub released_bytes:usize }
#[path = "canvas-mounted-frame-effects-dec13.rs"] mod mounted;
use mounted::{CanvasMountedFrameEffects, CanvasMountedPayload, CANVAS_FRAME_SLOTS};
use scene_slots::SceneFrameEffects;

struct Child { prepare: usize, close: usize, fail: bool }
impl CanvasMountedPayload for Child {
    fn matches_slot(&self, slot: &scene_slots::SceneSlot<'_>) -> bool { slot.0 == "scene" }
    fn paint_step(&mut self, _: &scene_slots::SceneSlot<'_>, _: &mut scene_slots::ScenePaintCursor, _: &mut FrameworkWidgetContext<'_>, _: RetainedCloneGrant, _: &mut RetainedCloneProgress) -> scene_slots::ScenePaintStep { scene_slots::ScenePaintStep::Pending }
    fn next_prepare_demand(&self) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, ..Default::default() } }
    fn prepare_step(&mut self, _: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        if self.fail { return (Err(()), RetainedCloneProgress::default()); }
        self.prepare += 1; (Ok(self.prepare == 2), RetainedCloneProgress::default())
    }
    fn next_close_demand(&self) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, ..Default::default() } }
    fn close_step(&mut self, _: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        self.close += 1; (self.close == 2, RetainedCloneProgress::default())
    }
}

#[test] fn route_requires_one_unique_owner() {
    let mut frame=CanvasMountedFrameEffects::new(); let mut cursor=scene_slots::ScenePaintCursor;
    let mut ctx=FrameworkWidgetContext(std::marker::PhantomData); let mut progress=RetainedCloneProgress::default();
    let slot=scene_slots::SceneSlot("scene");
    assert_eq!(frame.paint_slot(&slot,&mut cursor,&mut ctx,grant(),&mut progress),scene_slots::ScenePaintStep::Fault);
    frame.push(child()).ok().unwrap();
    assert_eq!(frame.paint_slot(&slot,&mut cursor,&mut ctx,grant(),&mut progress),scene_slots::ScenePaintStep::Pending);
    frame.push(child()).ok().unwrap();
    assert_eq!(frame.paint_slot(&slot,&mut cursor,&mut ctx,grant(),&mut progress),scene_slots::ScenePaintStep::Fault);
}
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, maximum_release_bytes:1024, maximum_depth:1, ..Default::default() } }
fn child() -> Box<Child> { Box::new(Child { prepare:0, close:0, fail:false }) }

#[test] fn prepares_every_scene_and_preserves_early_ownership() {
    let mut frame=CanvasMountedFrameEffects::new(); frame.push(child()).ok().unwrap(); frame.push(child()).ok().unwrap();
    assert!(frame.take_prepared(0).is_none());
    assert_eq!(frame.prepare_step(RetainedCloneGrant::default()).0, Ok(false));
    for _ in 0..4 { assert_eq!(frame.prepare_step(grant()).0, Ok(false)); }
    assert_eq!(frame.prepare_step(grant()).0, Ok(true));
    assert!(frame.take_prepared(0).is_some()); assert!(frame.take_prepared(1).is_some()); assert!(frame.take_prepared(1).is_none());
}

#[test] fn capacity_failure_and_incremental_close_do_not_release_early() {
    let mut frame=CanvasMountedFrameEffects::new();
    for _ in 0..CANVAS_FRAME_SLOTS { frame.push(child()).ok().unwrap(); }
    assert!(frame.push(child()).is_err());
    assert!(!frame.close_step(RetainedCloneGrant::default()).0); assert!(frame.take_prepared(0).is_none());
    for _ in 0..CANVAS_FRAME_SLOTS { assert!(!frame.close_step(grant()).0); assert!(!frame.close_step(grant()).0); assert!(!frame.close_step(grant()).0); }
    assert!(frame.close_step(grant()).0);
}

#[test] fn preparation_failure_blocks_handoff_and_retires() {
    let mut frame=CanvasMountedFrameEffects::new(); frame.push(Box::new(Child { fail:true, ..*child() })).ok().unwrap();
    assert_eq!(frame.prepare_step(grant()).0, Err(())); assert!(frame.take_prepared(0).is_none());
    for _ in 0..3 { assert!(!frame.close_step(grant()).0); } assert!(frame.close_step(grant()).0);
}
