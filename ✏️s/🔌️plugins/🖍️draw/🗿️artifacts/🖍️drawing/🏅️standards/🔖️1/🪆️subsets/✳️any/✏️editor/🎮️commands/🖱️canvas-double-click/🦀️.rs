//! 🖱️ 🖱️ Drawing play app commands command — `canvas-double-click`.

use crate::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-double-click")]
pub struct CanvasDoubleClick {
    /// 📍️ Where on the canvas, to enter the selected group at the layer under it.
    #[value(default)]
    pub x: f64,
    #[value(default)]
    pub y: f64,
    #[value(default)]
    pub width: f64,
    #[value(default)]
    pub height: f64,
}

/// ✅️ Commits the open pen or polygon draft as one canvas tool transaction.
pub fn handle(_payload: &CanvasDoubleClick, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let base = session.tool_base(doc);
    session.finish_draft_or_edit_text(base)
}
