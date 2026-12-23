//! 🫧️ Ephemeral local interaction state of one exact BIM window: the line an author is typing into its entry field (`engagement_input`), how many pointer gestures the window has seen, how far the gesture of the armed tool has come (`gesture`, changed by presses, releases, keys and typed lines, never by a move) the group the author is editing inside (`entered_group`, empty outside every group) and the marks of the gesture in progress (`preview`, the typed marks of a tool `Preview`, none when no gesture shows anything, compared and read structurally and never encoded per move). One record serves the plan, world and
//! section windows; each window instance holds its own copy, and nothing of it is shared or persisted.

use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview;

/// 🪜️ The step the gesture of one tool has reached: 0 nothing placed, 1 the first point placed, 2 the next. It counts only for the tool it names, so a stale step of a tool put down says nothing.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct GestureStage {
    pub utility: String,
    pub stage: u8,
}

impl GestureStage {
    /// 🪜️ The step of `utility`: the recorded one when it is that tool's, else the first.
    pub fn of(&self, utility: &str) -> u8 {
        if self.utility == utility { self.stage } else { 0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct BimWindowTransient {
    pub engagement_input: String,
    pub pointer_generation: u64,
    pub preview: Preview,
    pub gesture: GestureStage,
    pub entered_group: String,
}

semio_framework_value::artifact_retire_struct!(BimWindowTransient { engagement_input, pointer_generation, preview, gesture, entered_group });

semio_plugin::transient_root! {
    state: BimWindowTransient,
    mutation: BimWindowTransientMutation,
    diff: BimWindowTransientDiff,
    owner: "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set BIM Window Transient",
    payload_schema: "bim.window.transient",
    envelope: "s.bim.model.window.transient",
    extension: "bimwindowtransient",
    fields: { engagement_input: String, pointer_generation: u64, preview: Preview, gesture: GestureStage, entered_group: String },
}

semio_plugin::window_transient_owners! {
    state: BimWindowTransient,
    mutation: BimWindowTransientMutation,
    windows: {
        BimPlanTransientOwner => plan::WINDOW_KIND_ID,
        BimWorldTransientOwner => world::WINDOW_KIND_ID,
        BimSectionTransientOwner => section::WINDOW_KIND_ID,
        BimSheetTransientOwner => sheet::WINDOW_KIND_ID,
    },
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
