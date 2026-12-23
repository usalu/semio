//! 💡️ Remodeling inference schema — the fourth schema family alongside snapshot/diff/mutations
//! (ticket 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory
//! shape mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the
//! slug dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (`📦bounds/`, `🔄relative-pose/`).
//!
//! `results.mesh.mesh` (`MeshData`) is the only field on this snapshot with real 3D geometry
//! (`positions`/`indices`), so the honest whole-snapshot derivation is the reconstructed mesh's
//! axis-aligned bounding box plus vertex/face counts — `bounds` stays a plain whole-snapshot
//! `protocol::Inference` leaf for that reason. `relative_camera_poses` is the other kind: a real
//! per-entity `store::InferredField<RemodelingSnapshot>` DAG over `results.trajectory.poses`, added
//! 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS wave M3d as this artifact's
//! first genuine `DepHash`-chained CQRS path (see `🔄relative-pose/🦀️.rs`).

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use framework_schema::ArtifactSchema;
use protocol::Inference as _;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::bounds::compute_remodeling_bounds;
use super::relative_pose::RemodelingRelativeCameraPose;

pub use super::bounds::{RemodelingBoundingBox, RemodelingBounds};
pub use super::relative_pose::RemodelingPoseDelta;

//#region 🔖️Inference
/// 💡️ Everything inferable from a remodeling snapshot. One field per named inference under
/// `💡️inferences/` (currently: `bounds`, a whole-snapshot `protocol::Inference` leaf backed by
/// `📦bounds/`; `relative_camera_poses`, a real per-entity `store::InferredField` DAG backed by
/// `🔄relative-pose/` — see that leaf's own docstring for why it, not `bounds`, is this artifact's
/// genuine `DepHash`-chained CQRS path).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[artifact_schema(id = "s.remodel.remodeling.inference")]
pub struct RemodelingInference {
    #[derived]
    pub bounds: RemodelingBounds,
    #[derived]
    pub relative_camera_poses: BTreeMap<String, RemodelingPoseDelta>,
}

impl protocol::Inference<RemodelingSnapshot> for RemodelingInference {
    fn infer(snapshot: &RemodelingSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &RemodelingSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        checkpoint()?;
        let bounds = compute_remodeling_bounds(snapshot);
        Ok(Self { bounds, relative_camera_poses: store::infer_field_checkpointed::<RemodelingSnapshot, RemodelingRelativeCameraPose>(snapshot, checkpoint)? })
    }
}

/// 📦️ The bounds of a mesh child the request carries.
fn bounds_of_child(child: &SemioMeshSnapshot) -> RemodelingBounds {
    let mut bounds = RemodelingBounds::default();
    let mut corners: Option<([f64; 3], [f64; 3])> = None;
    for primitive in child.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        for point in &primitive.positions {
            let at = [point.x, point.y, point.z];
            let (mut min, mut max) = corners.unwrap_or((at, at));
            for axis in 0..3 {
                min[axis] = min[axis].min(at[axis]);
                max[axis] = max[axis].max(at[axis]);
            }
            corners = Some((min, max));
        }
        bounds.vertex_count += primitive.positions.len() as u32;
        bounds.face_count += primitive.indices.len() as u32 / 3;
    }
    if let Some((min, max)) = corners {
        bounds.bounding_box = RemodelingBoundingBox { min, max };
    }
    bounds
}

/// 🌱 Defined in terms of `infer` (not derived) — keeps the law correct regardless of whether
/// `RemodelingSnapshot::default()`'s mesh ever stops being empty. Same "match `infer` of the real
/// default, don't derive structurally" trick `AddInference` uses in `📡️spr/🎮️command/🦀️.rs`.
impl Default for RemodelingInference {
    fn default() -> Self {
        let snapshot = &RemodelingSnapshot::default();

        Self { bounds: compute_remodeling_bounds(snapshot), relative_camera_poses: store::infer_field::<RemodelingSnapshot, RemodelingRelativeCameraPose>(snapshot, None) }
    }
}

impl protocol::InferenceSpec<RemodelingSnapshot> for RemodelingInference {
    fn inference_schema_id() -> &'static str {
        "s.remodel.remodeling.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn infer_composed(snapshot: &RemodelingSnapshot, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        for handle in snapshot.assets.values() {
            if !snapshot.durable_artifacts.contains_key(&handle.child_id) {
                protocol::inference_child::<SemioImageSnapshot>(children, "assets", &handle.child_id)?;
            }
        }
        let mesh = &snapshot.results.mesh.mesh;
        if resolve_bounded_remodeling_mesh(&snapshot.durable_artifacts, mesh).is_some() {
            return Self::infer_checkpointed(snapshot, checkpoint);
        }
        let child: SemioMeshSnapshot = protocol::inference_child(children, "mesh", &mesh.child_id)?;
        let mut inferred = Self::infer_checkpointed(snapshot, checkpoint)?;
        inferred.bounds = bounds_of_child(&child);
        Ok(inferred)
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.remodel.remodeling.inference.bounds", reads: &["results"] }, protocol::InferenceFieldSpec { id: "s.remodel.remodeling.inference.relative_camera_pose", reads: &["results"] }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.remodel.remodeling.inference`'s facet leaves into the OS-wide inference catalog —
/// call once at plugin init, alongside `remodeling_artifact_schema_descriptor`'s registration.
pub fn remodeling_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.remodel.remodeling.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
