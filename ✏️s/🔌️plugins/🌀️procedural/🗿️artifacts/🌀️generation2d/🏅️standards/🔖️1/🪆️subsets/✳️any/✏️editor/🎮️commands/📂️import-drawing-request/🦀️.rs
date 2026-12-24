//! 📂️ Generation2d editor command — `import-drawing-request`: opens the file picker for one drawing or document file.
//!
//! @see ../📥️import-drawing/🦀️.rs — the verb the shell dispatches with the picked file.
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfigMutation;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_os_flow::FlowEvalSession;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪪️ This editor's own file-open request id.
pub const GENERATION2D_IMPORT_REQUEST_ID: u64 = 132;
/// 📂️ The file types the picker offers.
pub const GENERATION2D_IMPORT_ACCEPT: &str = ".svg,.dxf,.dwg,.pdf,.json,.txt";

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-drawing-request")]
pub struct ImportDrawingRequest {}

pub fn handle(_payload: &ImportDrawingRequest, _doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>, _session: &mut FlowEvalSession) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::RequestFileOpen {
        req: semio_plugin::RequestId(GENERATION2D_IMPORT_REQUEST_ID),
        accept: GENERATION2D_IMPORT_ACCEPT.into(),
        read_as: Some("dataUrl".into()),
        import_action: "importDrawing".into(),
        multiple: false,
        max_file_bytes: None,
        args: None,
    }))
}
