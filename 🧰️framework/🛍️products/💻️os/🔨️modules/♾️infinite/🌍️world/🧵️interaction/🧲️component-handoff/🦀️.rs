//! 🧲️ Keeps a published local component transform visible across authoritative geometry replacement.

use super::{component_preview_motion, live_world3d_mesh_version, Mesh3dLease, Vec3, WorldGumballGesture, WorldGumballState, WorldInteractionState, WorldSceneState};
use semio_os_infinite_world_bridge::WorldComponentPreviewMotion;

const HANDOFF_MICROSECONDS: u64 = 1_000_000;

pub(super) struct ReleasedComponentPreview {
    selection_revision: u64,
    mesh: Mesh3dLease,
    mesh_version: u64,
    model: [[f32; 4]; 4],
    pivot: Vec3,
    translation: Vec3,
    axis: Vec3,
    angle: f32,
    scale: Vec3,
    scale_frame: [f32; 4],
    expires: u64,
    clock: fn() -> Option<u64>,
}

impl ReleasedComponentPreview {
    pub(super) fn capture(gesture: &WorldGumballGesture, gumball: &WorldGumballState, interaction: &WorldInteractionState, scene: &WorldSceneState, clock: fn() -> Option<u64>) -> Option<Self> {
        let motion = component_preview_motion(gesture, gumball, interaction, scene)?;
        let (mesh, mesh_version, model) = Self::source(scene, &motion.target.instance_id)?;
        Some(Self { selection_revision: gumball.component_transform_revision, mesh, mesh_version, model, pivot: motion.pivot, translation: motion.translation, axis: motion.axis, angle: motion.angle, scale: motion.scale, scale_frame: motion.scale_frame, expires: clock()?.saturating_add(HANDOFF_MICROSECONDS), clock })
    }

    fn source(scene: &WorldSceneState, target: &str) -> Option<(Mesh3dLease, u64, [[f32; 4]; 4])> {
        let (draw, instance) = scene.draws.iter().find_map(|draw| draw.instances.iter().find(|instance| instance.id == target).map(|instance| (draw, instance)))?;
        let mesh = *scene.meshes.get(&draw.mesh_key)?;
        Some((mesh, live_world3d_mesh_version(scene, &draw.mesh_key), instance.model.cols))
    }

    fn is_current(&self, now: Option<u64>, selection_revision: u64, mesh: Mesh3dLease, mesh_version: u64, model: [[f32; 4]; 4]) -> bool {
        now.is_some_and(|now| now < self.expires) && self.selection_revision == selection_revision && self.mesh == mesh && self.mesh_version == mesh_version && self.model == model
    }

    pub(super) fn motion<'a>(&self, gumball: &'a WorldGumballState, scene: &WorldSceneState) -> Option<WorldComponentPreviewMotion<'a>> {
        let target = gumball.component_transform.as_ref()?;
        let (mesh, mesh_version, model) = Self::source(scene, &target.instance_id)?;
        self.is_current((self.clock)(), gumball.component_transform_revision, mesh, mesh_version, model).then_some(WorldComponentPreviewMotion { target, pivot: self.pivot, translation: self.translation, axis: self.axis, angle: self.angle, scale: self.scale, scale_frame: self.scale_frame })
    }
}
