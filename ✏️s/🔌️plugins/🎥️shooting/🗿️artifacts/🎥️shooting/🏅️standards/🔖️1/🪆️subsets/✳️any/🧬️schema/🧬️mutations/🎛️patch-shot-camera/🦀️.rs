//! 🎛️ Edits one control on a durable, per-shot camera.

use crate::diff::ShootingDiff;
use crate::{ShootingCamera, ShootingSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct PatchShotCamera {
    pub shot_id: String,
    pub field: String,
    pub camera: ShootingCamera,
    pub fallback: ShootingCamera,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<ShotCameraSlot>,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ShotCameraSlot {
    pub seed: ShootingCamera,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub camera_id: Option<String>,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for PatchShotCamera
where
    Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<PatchShotCamera>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "edit", entity: "shot-camera", kind: "patch-shot-camera", record: "PatchedShotCamera" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Edit camera of shot \"{}\"", self.shot_id), &format!("Kamera von Aufnahme \"{}\" bearbeiten", self.shot_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.shot_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for PatchShotCamera
where
    Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<PatchShotCamera>,
{
    fn diff(&self, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}

pub(super) fn slot_id(shot_id: &str) -> String {
    format!("shot-camera:{shot_id}")
}

pub(super) fn apply_field(camera: &mut ShootingCamera, field: &str, source: &ShootingCamera) -> bool {
    match field {
        "projection" => camera.projection = source.projection.clone(),
        "zoom" => camera.zoom = source.zoom,
        "fov" => camera.fov = source.fov,
        "eyeX" => camera.position[0] = source.position[0],
        "eyeY" => camera.position[1] = source.position[1],
        "eyeZ" => camera.position[2] = source.position[2],
        "targetX" => camera.target[0] = source.target[0],
        "targetY" => camera.target[1] = source.target[1],
        "targetZ" => camera.target[2] = source.target[2],
        "upX" | "upY" | "upZ" => {
            let defaults = PatchShotCamera::implicit_up(camera);
            let axis = match field { "upX" => 0, "upY" => 1, _ => 2 };
            let mut up = camera.up.unwrap_or(defaults);
            up[axis] = source.up.unwrap_or(defaults)[axis];
            camera.up = (source.up.is_some() || up != defaults).then_some(up);
        }
        _ => return false,
    }
    true
}

fn normalized(vector: [f64; 3]) -> Option<[f64; 3]> {
    let scale = vector.into_iter().map(f64::abs).fold(0.0, f64::max);
    if scale == 0.0 || !vector.into_iter().all(f64::is_finite) { return None; }
    Some(vector.map(|component| component / scale))
}

fn direction(camera: &ShootingCamera) -> Option<[f64; 3]> {
    normalized(std::array::from_fn(|i| camera.position[i] - camera.target[i]))
}

fn near_parallel(eye: [f64; 3], up: [f64; 3]) -> bool {
    let square = |vector: [f64; 3]| vector.into_iter().map(|value| value * value).sum::<f64>();
    let cross = std::array::from_fn(|axis| {
        let a = (axis + 1) % 3;
        let b = (axis + 2) % 3;
        eye[a] * up[b] - eye[b] * up[a]
    });
    square(cross) <= 1.0e-8 * square(eye) * square(up)
}

impl PatchShotCamera {
    fn implicit_up(camera: &ShootingCamera) -> [f64; 3] {
        let vertical = [0.0, 0.0, 1.0];
        if direction(camera).is_some_and(|eye| near_parallel(eye, vertical)) { [0.0, 1.0, 0.0] } else { vertical }
    }

    /// 🧭 Returns the authored coordinates or the automatic axis used in the preview.
    pub fn editable_up(camera: &ShootingCamera) -> [f64; 3] {
        camera.up.unwrap_or_else(|| Self::implicit_up(camera))
    }

    /// 📐️ Checks the complete pose for finite scalars and nondegenerate view vectors.
    pub fn valid_camera(camera: &ShootingCamera) -> bool {
        let Some(eye) = direction(camera) else { return false; };
        if !camera.zoom.is_finite() || camera.zoom <= 0.0 || !(0.0 < camera.fov && camera.fov < 180.0) {
            return false;
        }
        if !matches!(camera.projection.as_deref(), None | Some("orthographic" | "perspective")) { return false; }
        camera.up.is_none_or(|up| normalized(up).is_some_and(|up| !near_parallel(eye, up)))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
