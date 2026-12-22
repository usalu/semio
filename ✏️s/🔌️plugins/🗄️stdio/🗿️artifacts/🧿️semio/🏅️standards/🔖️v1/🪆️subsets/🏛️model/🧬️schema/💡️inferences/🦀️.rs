//! 💡️ SemioModelInference — the fourth schema family alongside snapshot/diff/mutations (ticket
//! 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory shape
//! mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the slug
//! dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `📦bounds/` — a REAL POSITION
//! envelope over every `SpatialNode`/`SemioModelElement` PLACEMENT this subset owns outright.
//! `GeometryRef` only resolves BY ID into the sibling `brep`/`mesh` subsets' own snapshots — never
//! inlined here (this file's own module doc comment) — so a true geometry bounding box is not
//! honestly derivable from `model` alone; the placement translations ARE owned data).

use crate::schema::snapshot::SemioModelSnapshot;
use framework_schema::ArtifactSchema;

use super::bounds::{compute_semio_model_bounds, compute_semio_model_bounds_checkpointed};
//#region 🔖️Inference
/// 💡️ Everything inferable from a semio model snapshot. One field per named inference under
/// `💡️inferences/` (currently: `bounds`, backed by the `📦bounds/` slug dir).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "stdio.semio.model.inference")]
pub struct SemioModelInference {
    #[derived]
    pub bounds: SemioModelBounds,
}

impl protocol::Inference<SemioModelSnapshot> for SemioModelInference {
    fn infer(snapshot: &SemioModelSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &SemioModelSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        Ok(Self { bounds: compute_semio_model_bounds_checkpointed(snapshot, checkpoint)? })
    }
}

/// 🌱 Defined in terms of `infer` (not derived) — `SemioModelSnapshot::default()` happens to be
/// all-empty today (no spatial nodes, no elements), so a naive derive would happen to agree, but
/// tying `Default` to `infer` keeps the law correct even if that default ever stops being
/// all-empty (the same defensive pattern raster's `RasterInference` documents).
impl Default for SemioModelInference {
    fn default() -> Self {
        let snapshot = &SemioModelSnapshot::default();

        Self { bounds: compute_semio_model_bounds(snapshot) }
    }
}

impl protocol::InferenceSpec<SemioModelSnapshot> for SemioModelInference {
    fn inference_schema_id() -> &'static str {
        "stdio.semio.model.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "stdio.semio.model.inference.bounds", reads: &["spatial", "elements"] }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `stdio.semio.model.inference`'s facet leaves into the OS-wide inference catalog
/// — call once at plugin init, alongside `semio_model_artifact_schema_descriptor`'s registration.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn semio_model_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "stdio.semio.model.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor


//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use super::bounds::SemioModelBounds;
//#endregion 🔁️Re-exports
