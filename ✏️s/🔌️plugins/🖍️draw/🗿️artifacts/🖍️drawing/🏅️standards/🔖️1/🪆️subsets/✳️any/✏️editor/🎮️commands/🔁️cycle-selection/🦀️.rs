//! 🔁️ Tab and Shift+Tab: the selection steps through the editable siblings of the first selected layer, without editing.
use crate::edit_selection::panel::stepped;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_editor_tool::{interaction_select_effect, DrawingSession};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

fn cycle(doc: &ArtifactView<'_, DrawingSnapshot>, session: &DrawingSession, backwards: bool) -> Emit<DrawingMutation, NoConfigMutation> {
    let mut emit = Emit::default();
    if let Some(next) = stepped(doc.snapshot, &session.interaction.ids, backwards) { emit.effects.push(interaction_select_effect(&[next], "replace")); }
    emit
}

macro_rules! cycle_command {
    ($module:ident, $name:ident, $keyword:literal, $backwards:literal) => {
        pub mod $module {
            use super::*;
            #[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name {}
            pub fn handle(_payload: &$name, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
                Ok(cycle(doc, session, $backwards))
            }
        }
    };
}

cycle_command!(gesture_next, GestureNext, "gesture-next", false);
cycle_command!(gesture_previous, GesturePrevious, "gesture-previous", true);
