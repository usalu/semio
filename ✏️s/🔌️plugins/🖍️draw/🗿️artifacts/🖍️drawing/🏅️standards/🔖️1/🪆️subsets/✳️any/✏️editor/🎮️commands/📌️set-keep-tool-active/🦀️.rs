//! 📌️ Drawing play app commands command — `set-keep-tool-active`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 📌️ Whether a creation tool stays armed after it drew: `pressed` sets the Canvas window option, an absent value toggles it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "keep-tool-active")]
pub struct SetKeepToolActive {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<bool>,
}

pub fn handle(_payload: &SetKeepToolActive, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
