//! 🎚️ Drawing play app commands command — `set-tool-option`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🎚️ One parameter of the shape tools, kept in the Canvas window option of the person who set it; it never touches the document.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-tool-option")]
pub struct SetToolOption {
    pub option: String,
    #[value(default)]
    pub value: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<bool>,
}

pub fn handle(_payload: &SetToolOption, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
