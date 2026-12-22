//! 💡️ Raster inference schema — the fourth schema family alongside snapshot/diff/mutations
//! (ticket 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory
//! shape mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the
//! slug dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `🧭topology/`).

use crate::snapshot::RasterSnapshot;
use crate::SemioImageSnapshot;
use schema::ArtifactSchema;

use crate::inferences::topology::compute_raster_topology;
//#region 🔖️Inference
/// 💡️ Everything inferable from a raster snapshot. One field per named inference under
/// `💡️inferences/` (currently: `topology`, backed by the `🧭topology/` slug dir) — `layers` is a
/// real tree (`RasterLayerNode::Group.children: Vec<RasterLayerNode>` is a genuine tree, owned by
/// value), so `topology` here is a real pre-order traversal of that structural nesting:
/// `topoOrder`/`depth`/`nodeCount` plus `cycleFree`, which is always `true` — a Rust `Vec<Self>`
/// embedded by value cannot express a structural cycle.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.raster.raster.inference")]
pub struct RasterInference {
    #[derived]
    pub topology: RasterTopology,
}

impl protocol::Inference<RasterSnapshot> for RasterInference {
    fn infer(snapshot: &RasterSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        Ok({
        Self { topology: compute_raster_topology(snapshot) }
    
        })
    }
}

/// 🌱 Defined in terms of `infer` (not derived) — keeps the law correct regardless of whether
/// `RasterSnapshot::default()`'s `layers` field ever stops being empty.
impl Default for RasterInference {
    fn default() -> Self {
        let snapshot = &RasterSnapshot::default();

        Self { topology: compute_raster_topology(snapshot) }
    }
}

impl protocol::InferenceSpec<RasterSnapshot> for RasterInference {
    fn inference_schema_id() -> &'static str {
        "s.raster.raster.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn infer_composed(snapshot: &RasterSnapshot, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        for (_, handle) in snapshot.assets.iter() {
            if handle.local_owner::<SemioImageSnapshot>().is_none() {
                protocol::inference_child::<SemioImageSnapshot>(children, "assets", &handle.child_id)?;
            }
        }
        <Self as protocol::Inference<RasterSnapshot>>::infer_checkpointed(snapshot, checkpoint)
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.raster.raster.inference.topology", reads: &["layers"] }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.raster.raster.inference`'s facet leaves into the OS-wide inference catalog —
/// call once at plugin init, alongside `raster_artifact_schema_descriptor`'s registration.
pub fn raster_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.raster.raster.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor


//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use crate::inferences::topology::RasterTopology;
//#endregion 🔁️Re-exports

//#region 🪢️TaxonomyMounts
#[path = "🧭topology/🦀️.rs"]
pub mod topology;
//#endregion 🪢️TaxonomyMounts
