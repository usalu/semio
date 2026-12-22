//! 🏃️ The run of a procedure document: its composed `flow` program over its composed `text` seed, on the executor the editor's run command uses.

use crate::editor::procedure::engine::ImperativeHost;
use crate::{ProcedureScene, ProcedureSnapshot};
use semio_framework_value::{DslValue, ToValue, ValueError};

/// 🪪️ The inference id.
pub const PROCEDURE_RUN_INFERENCE_ID: &str = "s.imperative.procedure.run";

/// 🏃️ The final scope, one effect per executed step, and whether no step halted the run with an error.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcedureRunInference {
    pub scope: DslValue,
    pub effects: DslValue,
    pub succeeded: bool,
}

impl Default for ProcedureRunInference {
    fn default() -> Self {
        Self { scope: DslValue::object([]), effects: DslValue::Array(Vec::new()), succeeded: true }
    }
}

/// ▶️ Runs `scene` and retires the run at this cold boundary.
fn run_scene(scene: &ProcedureScene) -> ProcedureRunInference {
    let result = ImperativeHost::from_scene(scene).run();
    let inferred = ProcedureRunInference { scope: result.scope.to_value(), effects: result.effects.to_value(), succeeded: result.effects.iter().all(|effect| effect.error.is_none()) };
    neural_engine::ColdRetire::retire_cold(result);
    inferred
}

impl protocol::Inference<ProcedureSnapshot> for ProcedureRunInference {
    fn infer(snapshot: &ProcedureSnapshot) -> Result<Self, ValueError> {
        Ok(run_scene(&crate::procedure_derivable_scene(snapshot).unwrap_or_default()))
    }
}

impl protocol::InferenceSpec<ProcedureSnapshot> for ProcedureRunInference {
    fn inference_schema_id() -> &'static str {
        PROCEDURE_RUN_INFERENCE_ID
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.imperative.procedure.run.scope", reads: &["flow", "text"] }]
    }
    fn infer_composed(snapshot: &ProcedureSnapshot, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        let flow: semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot = protocol::inference_child(children, "flow", &snapshot.flow.child_id)?;
        let text: semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot = protocol::inference_child(children, "text", &snapshot.text.child_id)?;
        checkpoint()?;
        let scene = ProcedureScene { path: semio_s_artifact_imperative_procedure_snapshot::path_from_flow_content_snapshot(&flow), seed: semio_s_artifact_imperative_procedure_snapshot::seed_from_text_content_snapshot(&text) };
        Ok(run_scene(&scene))
    }
}

/// 💡️ The facet leaves of the run inference.
pub fn procedure_run_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: PROCEDURE_RUN_INFERENCE_ID,
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
