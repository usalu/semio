//! 📥️ Generation2d editor command — `import-drawing`: receives the picked file, which the framework has reassembled from its
//! transfer chunks.
//!
//! @see ../../📥️drawing-import/🦀️.rs — the retained work that reads the file in steps.
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfigMutation;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_os_flow::FlowEvalSession;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-drawing")]
pub struct ImportDrawing {
    pub name: String,
    pub payload: String,
}

/// 🪪️ A direct synchronous dispatch has no steps to report or cancel.
pub fn handle(_payload: &ImportDrawing, _doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>, _session: &mut FlowEvalSession) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation>, Fault> {
    Err(Fault::from("generation2d import requires its retained command work"))
}
