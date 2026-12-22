//! 🎫️ (ticket 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory
//! 💡️ Fem3d inference schema — the fourth schema family alongside snapshot/diff/mutations
//! shape mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the
//! slug dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `📦bounds/`).

use super::bounds::compute_fem3d_bounds_checkpointed;
use crate::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
//#region 🔖️Inference
/// 💡️ Everything inferable from a fem3d snapshot. One field per named inference under
/// `💡️inferences/` (currently: `bounds`, backed by the `📦bounds/` slug dir).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.fem.fem3d.inference")]
pub struct Fem3dInference {
    #[derived]
    pub bounds: Fem3dBounds,
}

impl protocol::Inference<Fem3dSnapshot> for Fem3dInference {
    fn infer(snapshot: &Fem3dSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &Fem3dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Self, semio_framework_value::ValueError> {
        Ok(Self { bounds: compute_fem3d_bounds_checkpointed(snapshot, checkpoint)? })
    }
}

impl protocol::InferenceSpec<Fem3dSnapshot> for Fem3dInference {
    fn inference_schema_id() -> &'static str {
        "s.fem.fem3d.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.fem.fem3d.inference.bounds", reads: &["nodes", "elements"] }]
    }
}
//#endregion 🔖️Inference


#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use super::bounds::Fem3dBounds;
//#endregion 🔁️Re-exports
