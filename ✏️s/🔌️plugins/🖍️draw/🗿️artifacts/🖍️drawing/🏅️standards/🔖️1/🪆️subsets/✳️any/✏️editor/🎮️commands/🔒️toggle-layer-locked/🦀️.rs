//! 🔒️ Drawing play app commands command — `toggle-layer-locked`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🔒️ Locks or unlocks the named layers, as the first one is unlocked or locked.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "toggle-layer-locked")]
pub struct ToggleLayerLocked {
    pub ids: Vec<String>,
}

pub fn handle(payload: &ToggleLayerLocked, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::mutations(super::layer_flags::toggle_layer_flag(doc.snapshot, &payload.ids, super::layer_flags::LayerFlag::Locked)))
}
