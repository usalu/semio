//! 👁️ The evaluated program of a generation2d document, through the same evaluation the editor exports its drawing with.

use semio_framework_value::{DslValue, ValueError, ValueRefusalKind};
use semio_s_artifact_procedural_2d_io_text::snapshot::{evaluate_generation, generation_output_layers};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;

/// 🪪️ The inference id.
pub const GENERATION2D_EVALUATION_INFERENCE_ID: &str = "s.procedural.generation2d.evaluation";

/// 👁️ Widget outputs by widget id (null when the program evaluates to nothing) and the output drawing layers.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Generation2dEvaluationInference {
    pub evaluation: DslValue,
    pub layers: DslValue,
}

impl Default for Generation2dEvaluationInference {
    fn default() -> Self {
        Self { evaluation: DslValue::Null, layers: DslValue::Array(Vec::new()) }
    }
}

fn value_of(json: &str) -> Result<DslValue, ValueError> {
    semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).map_err(|error| ValueError::new(ValueRefusalKind::InvalidValue, format!("{error:?}")))
}

impl semio_os_kernel::Inference<Generation2dSnapshot> for Generation2dEvaluationInference {
    fn infer(snapshot: &Generation2dSnapshot) -> Result<Self, ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &Generation2dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        checkpoint()?;
        let evaluated = evaluate_generation(&snapshot.host_snapshot, &Default::default()).map_err(|error| ValueError::new(ValueRefusalKind::InvalidValue, error.to_string()))?;
        if evaluated.is_empty() {
            return Ok(Self::default());
        }
        checkpoint()?;
        Ok(Self { evaluation: value_of(&evaluated)?, layers: value_of(&generation_output_layers(&snapshot.host_snapshot, &evaluated))? })
    }
}

impl semio_os_kernel::InferenceSpec<Generation2dSnapshot> for Generation2dEvaluationInference {
    fn inference_schema_id() -> &'static str {
        GENERATION2D_EVALUATION_INFERENCE_ID
    }

    fn schema_version() -> u32 {
        1
    }

    fn fields() -> &'static [semio_os_kernel::InferenceFieldSpec] {
        &[]
    }
}

/// 💡️ The catalog row of the evaluation inference.
pub fn generation2d_evaluation_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: GENERATION2D_EVALUATION_INFERENCE_ID,
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
