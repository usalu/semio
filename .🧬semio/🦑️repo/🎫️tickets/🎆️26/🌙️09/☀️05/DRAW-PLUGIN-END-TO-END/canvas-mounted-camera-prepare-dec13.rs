//! 📷 Prepares a private Canvas camera against the exact currently mounted source.
use super::validated_scene;
use crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim;
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_renderer_wgpu_contracts::ScenePointerTarget;
use semio_renderer_wgpu_scene_state::{CanvasSceneAdmission, CanvasScenePrepareBegin, CanvasScenePrepareStamp, CanvasScenePrepareStep, CanvasSceneUpdate, CanvasSceneUpdatePrepare};
use semio_ui_declaration::ui::UiComponentSceneNode;
use semio_ui_theme::geometry::Rect;
use semio_ui_wgpu_hosting::scene_slots::SceneSlot;

/// 🪪 Borrows one frame's current mounted identity for a single camera action.
pub struct CanvasMountedCameraSource<'a> {
    pub claim: CanvasMountedSourceClaim,
    pub slot: &'a SceneSlot<'a>,
    pub window_id: &'a str,
    pub window_generation: u64,
    pub document_generation: u64,
}

impl CanvasMountedCameraSource<'_> {
    fn stamp(&self) -> CanvasScenePrepareStamp {
        CanvasScenePrepareStamp { document_generation: self.claim.document_generation, content_revision: self.claim.content_revision }
    }

    fn scene(&self, owner: &ScenePointerTarget) -> Option<&UiComponentSceneNode> {
        let scene = validated_scene(self.claim, self.slot, self.window_generation, self.document_generation)?;
        (owner.document_id == self.claim.document && owner.node == self.claim.node
            && owner.window_generation == self.claim.window_generation
            && owner.component_generation == self.claim.component_generation
            && owner.host_id == scene.host_id && owner.window_id == self.window_id
            && owner.surface_id == scene.surface_id && owner.kind == scene.component_kind
            && owner.key == *self.slot.key).then_some(scene)
    }

    /// 📥 Admits the already funded pointer into a private camera and mount preparation.
    pub fn begin_original(&self, owner: &mut Option<ScenePointerTarget>, bounds: Rect, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(CanvasScenePrepareBegin, RetainedCloneProgress), ValueError>
    {
        let Some(scene) = owner.as_ref().and_then(|owner| self.scene(owner)) else {
            return Ok((CanvasScenePrepareBegin::Refused(CanvasSceneAdmission::Stale), Default::default()));
        };
        CanvasSceneUpdatePrepare::begin_with_source_original(owner, scene, bounds, Some(self.stamp()), effect)
    }

    /// 🧵 Copies the next mount field only while its source still belongs to this candidate.
    pub fn step_original(&self, camera: &mut CanvasSceneUpdatePrepare, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(CanvasScenePrepareStep, RetainedCloneProgress), ValueError>
    {
        if camera.source_stamp() != Some(self.stamp()) {
            return Ok((CanvasScenePrepareStep::Stale, Default::default()));
        }
        let Some(scene) = camera.owner().and_then(|owner| self.scene(owner)) else {
            return Ok((CanvasScenePrepareStep::Stale, Default::default()));
        };
        camera.step_original(scene, effect)
    }

    /// 📤 Transfers the completed update after rechecking the candidate revision and pointer identity.
    pub fn take_ready_original(&self, camera: &mut CanvasSceneUpdatePrepare, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<Option<(CanvasSceneUpdate, RetainedCloneProgress)>, ValueError>
    {
        let Some(owner) = camera.owner() else { return Ok(None); };
        if camera.source_stamp() != Some(self.stamp()) || self.scene(owner).is_none() {
            return Err(ValueError::invariant("mounted Canvas camera source changed before takeover"));
        }
        camera.take_ready_original(effect)
    }
}
