//! 🖨️ Drawing play app commands command — `paste-style`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "paste-style")]
pub struct PasteStyle {}

/// 🖨️ Applies the remembered style to the selection in one undo step.
pub fn handle(_payload: &PasteStyle, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    if session.window_transient.style_clipboard.is_empty() {
        return Err(Fault::from("drawing.style.copy-first"));
    }
    let style: crate::style_transfer::DrawingStyle = semio_framework_pack_json::from_json_str(&session.window_transient.style_clipboard, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    let operations = crate::style_transfer::style_operations(doc.snapshot, &session.interaction.ids, &style)?;
    Ok(if operations.is_empty() { Emit::default() } else { Emit::mutations(operations) })
}
