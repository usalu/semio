//! 💡️ ObjInference — the fourth schema family alongside snapshot/diff/mutations (ticket
//! 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory shape
//! mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the slug
//! dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `📦bounds/`, honestly derivable from
//! `vertices`/`faces`/`groups` alone).

use crate::schema::snapshot::ObjSnapshot;
use framework_schema::ArtifactSchema;

use super::bounds::{compute_obj_bounds, compute_obj_bounds_checkpointed};
//#region 🔖️Inference
/// 💡️ Everything inferable from an obj snapshot. One field per named inference under
/// `💡️inferences/` (currently: `bounds`, backed by the `📦bounds/` slug dir).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.stdio.obj.inference")]
pub struct ObjInference {
    #[derived]
    pub bounds: ObjBounds,
}

impl protocol::Inference<ObjSnapshot> for ObjInference {
    fn infer(snapshot: &ObjSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &ObjSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        Ok(Self { bounds: compute_obj_bounds_checkpointed(snapshot, checkpoint)? })
    }
}

/// 🌱 Defined in terms of `infer` (not derived) — keeps the law correct regardless of whether
/// `ObjSnapshot::default()`'s `vertices`/`faces`/`groups` ever stop being empty.
impl Default for ObjInference {
    fn default() -> Self {
        let snapshot = &ObjSnapshot::default();

        Self { bounds: compute_obj_bounds(snapshot) }
    }
}

impl protocol::InferenceSpec<ObjSnapshot> for ObjInference {
    fn inference_schema_id() -> &'static str {
        "s.stdio.obj.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.stdio.obj.inference.bounds", reads: &["vertices", "faces", "groups"] }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.stdio.obj.inference`'s facet leaves into the OS-wide inference catalog — call
/// once at plugin init, alongside `obj_artifact_schema_descriptor`'s registration.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn obj_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.stdio.obj.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use super::bounds::ObjBounds;
//#endregion 🔁️Re-exports

//#region 🔖️SceneGeometry
/// 🧊️ What the mesh windows draw: vertex positions, fan-triangulated face indices and no point markers.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn scene_geometry(snapshot: &ObjSnapshot) -> (Vec<[f64; 3]>, Vec<u32>, Vec<[f64; 3]>) {
    let positions = snapshot.vertices.iter().map(|vertex| [vertex.x, vertex.y, vertex.z]).collect();
    let triangles = snapshot.faces.iter().flat_map(|face| (2..face.vertices.len()).flat_map(move |corner| [face.vertices[0].vertex, face.vertices[corner - 1].vertex, face.vertices[corner].vertex])).collect();
    (positions, triangles, Vec::new())
}
//#endregion 🔖️SceneGeometry
