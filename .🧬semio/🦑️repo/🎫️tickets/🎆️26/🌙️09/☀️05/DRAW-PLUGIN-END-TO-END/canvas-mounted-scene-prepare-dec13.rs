//! 📷 Drives a camera and hit identity from one original mounted Canvas claim.
use super::handoff::original;
use crate::canvas_mounted_source_acquire::CanvasSourceAcquireStep;
use crate::canvas_mounted_source_acquire::pointer::{CanvasMountedPointerPrepare,close_canvas_pointer_parts_original};
use crate::canvas_mounted_source_acquire::pointer::camera::CanvasMountedCameraSource;
use semio_framework_job::{OriginalTurnFailure,RetainedCloneProgress,StepContext};
use semio_framework_value::{RetainedAllocationEffect,ValueError};
use semio_renderer_wgpu_contracts::ScenePointerTarget;
use semio_renderer_wgpu_scene_state::{CanvasSceneAdmission,CanvasScenePrepareBegin,CanvasScenePrepareStep,CanvasSceneUpdate,CanvasSceneUpdatePrepare};
use semio_ui_theme::geometry::Rect;
use std::mem::ManuallyDrop;

/// 🎯 Holds the original pointer and camera until their independently paid handoff.
#[derive(Default)]
pub struct CanvasMountedScenePrepare {
    pointer: ManuallyDrop<Option<CanvasMountedPointerPrepare>>,
    target: ManuallyDrop<Option<ScenePointerTarget>>,
    camera: ManuallyDrop<Option<CanvasSceneUpdatePrepare>>,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasMountedScenePrepareStep {Pending,Ready,Stale,Refused}

impl CanvasMountedScenePrepare {
    /// 📥 Admits one private pointer, hit identity or camera action under the mounted claim.
    pub fn advance_original_step(
        &mut self,
        source:CanvasMountedCameraSource<'_>,
        bounds:Rect,
        update:&mut Option<CanvasSceneUpdate>,
        hit:&mut Option<String>,
        cx:&mut StepContext<'_>,
    )->Result<(CanvasMountedScenePrepareStep,bool),OriginalTurnFailure>{
        use CanvasMountedScenePrepareStep::{Pending,Ready,Refused,Stale};
        original(cx,Pending,|effect|{
            if update.is_some() {
                return Ok((if self.terminal_is_empty()&&hit.is_some(){Ready}else{Refused},Default::default()));
            }
            if let Some(camera)=self.camera.as_mut() {
                if let Some((built,progress))=source.take_ready_original(camera,effect)? {
                    *update=Some(built);
                    *self.camera=None;
                    return Ok((Ready,progress));
                }
                let (step,progress)=source.step_original(camera,effect)?;
                return Ok((if step==CanvasScenePrepareStep::Stale{Stale}else{Pending},progress));
            }
            if self.target.is_some() {
                let (begin,progress)=source.begin_original(&mut self.target,bounds,effect)?;
                return Ok((match begin{
                    CanvasScenePrepareBegin::Pending=>Pending,
                    CanvasScenePrepareBegin::Refused(CanvasSceneAdmission::Stale)=>Stale,
                    CanvasScenePrepareBegin::Refused(_)=>Refused,
                    CanvasScenePrepareBegin::Preparing(camera)=>{*self.camera=Some(camera);Pending}
                },progress));
            }
            if hit.is_some(){return Ok((Refused,Default::default()));}
            if let Some(pointer)=self.pointer.as_mut(){
                if let Some(((owner,control),progress))=pointer.take_ready_original(
                    source.slot,source.window_id,source.window_generation,source.document_generation,effect,
                )?{
                    *self.target=Some(owner);
                    *hit=Some(control);
                    *self.pointer=None;
                    return Ok((Pending,progress));
                }
                let(step,progress)=pointer.step_original(
                    source.slot,source.window_id,source.window_generation,source.document_generation,effect,
                )?;
                return Ok((if step==CanvasSourceAcquireStep::Stale{Stale}else{Pending},progress));
            }
            let Some((owner,progress))=CanvasMountedPointerPrepare::begin_original(
                source.claim,source.slot,source.window_id,source.window_generation,source.document_generation,effect,
            )? else {return Ok((Pending,Default::default()));};
            *self.pointer=Some(owner);
            Ok((Pending,progress))
        })
    }

    /// 🧹 Checks whether the helper still owns an unfinished mounted pointer or camera.
    pub fn terminal_is_empty(&self)->bool {
        self.pointer.is_none()&&self.target.is_none()&&self.camera.is_none()
    }

    /// ♻️ Returns a partial camera, pointer or hit-control owner under its original effect.
    pub fn close_original_step(
        &mut self,
        hit:&mut Option<String>,
        cx:&mut StepContext<'_>,
    )->Result<(bool,bool),OriginalTurnFailure>{
        original(cx,false,|effect|self.close_original(hit,effect))
    }

    fn close_original(
        &mut self,
        hit:&mut Option<String>,
        effect:&mut RetainedAllocationEffect<'_>,
    )->Result<(bool,RetainedCloneProgress),ValueError>{
        if let Some(camera)=self.camera.as_mut() {
            let (done,progress)=camera.close_original(effect)?;
            if done { *self.camera=None; }
            return Ok((false,progress));
        }
        if let Some(pointer)=self.pointer.as_mut(){
            let (done,progress)=pointer.close_original(effect)?;
            if done { *self.pointer=None; }
            return Ok((false,progress));
        }
        close_canvas_pointer_parts_original(&mut self.target,hit,effect)
    }
}

impl Drop for CanvasMountedScenePrepare {
    fn drop(&mut self){
        assert!(self.terminal_is_empty()||std::thread::panicking(),"mounted Canvas scene requires original retirement");
    }
}
