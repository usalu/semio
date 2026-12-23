//! 🔙️ Drawing play app command — `canvas-draft-backspace`.

use crate::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-draft-backspace")]
pub struct CanvasDraftBackspace {}

/// 🔙️ Backspace: the open pen or polygon draft loses its last anchor. Without a draft the gesture owner deletes the
/// selection instead.
pub fn handle(_payload: &CanvasDraftBackspace, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    session.remove_draft_anchor()
}
