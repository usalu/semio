//! 🔤️ Drawing play app commands — in-place text editing: open, type, commit, cancel.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

pub mod edit_text {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "edit-text")]
    pub struct EditText {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    }

    /// ✏️ Opens one text layer for in-place editing: the named one, else the single selected one.
    pub fn handle(payload: &EditText, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let layer_id = match (payload.layer_id.as_deref(), session.interaction.ids.as_slice()) {
            (Some(id), _) => id.to_string(),
            (None, [id]) => id.clone(),
            _ => return Err(Fault::from("drawing.text.one")),
        };
        if session.begin_text_edit(doc.snapshot, &layer_id, doc.operation()?)? {
            Ok(Emit::default())
        } else {
            Err(Fault::from("drawing.text.not-editable"))
        }
    }
}

pub mod text_edit_input {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "text-edit-input")]
    pub struct TextEditInput {
    pub id: String,
    pub value: String,
    pub refused: Option<bool>,
    }

    /// ⌨️ Keeps the typed value of the open draft in this window; the document does not change. `refused` tells that the field
    /// turned down text beyond its limit, which the person is told.
    pub fn handle(payload: &TextEditInput, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        session.input_text_edit(&payload.id, &payload.value)?;
        let mut emit = Emit::default();
        if payload.refused == Some(true) {
            emit.effects.push(Effect::Notify { message: session.labels.text_limit_reached.as_str().to_owned() });
        }
        Ok(emit)
    }
}

pub mod text_edit_commit {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "text-edit-commit")]
    pub struct TextEditCommit {
    pub id: String,
    pub value: String,
    }

    /// ✅️ Ends the draft as one undo step.
    pub fn handle(payload: &TextEditCommit, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let mut emit = session.commit_text_edit(doc.snapshot, doc.operation_optional(), &payload.id, &payload.value)?;
        semio_s_artifact_draw_drawing_editor_tool::place_in_entered_group(doc.snapshot, &session.interaction.ids, &mut emit);
        Ok(emit)
    }
}

pub mod text_edit_cancel {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "text-edit-cancel")]
    pub struct TextEditCancel {
    pub id: String,
    }

    /// 🚪️ Drops the draft without changing the document.
    pub fn handle(payload: &TextEditCancel, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        session.cancel_text_edit(&payload.id);
        Ok(Emit::default())
    }
}
