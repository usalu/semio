//! 🫧️ Ephemeral local interaction state of one exact BIM window: the line an author is typing into its entry field (`engagement_input`), how many pointer gestures the window has seen, how far the gesture of the armed tool has come (`gesture`, changed by presses, releases, keys and typed lines, never by a move) the group the author is editing inside (`entered_group`, empty outside every group) and the marks of the gesture in progress (`preview`, the typed marks of a tool `Preview`, none when no gesture shows anything, compared and read structurally and never encoded per move). One record serves the plan, world and
//! section windows; each window instance holds its own copy, and nothing of it is shared or persisted.
//!
//! 🔀️ Operations publish in any order, so the record is three parts that merge, each ordered by the execution that wrote it: the gesture's steps (`gesture`, `entered_group`, the edited text; `step_generation`), the entry line (`engagement_input`; `entry_generation`) and the pointer preview (marks and whether a gesture runs; `pointer_generation`). A publication replaces only the parts that are not older than the window's.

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
    pub step_generation: u64,
    pub entry_generation: u64,
    pub outline_anchor: String,
    pub outline_offset: u64,
    pub outline_generation: u64,
}

impl BimWindowTransient {
    /// 🔢️ The newest execution any part of this root was written by.
    pub fn generation(&self) -> u64 {
        self.pointer_generation.max(self.step_generation).max(self.entry_generation).max(self.outline_generation)
    }

    /// 🌳️ The cursor applies only to the exact surface, view and revision that authored it.
    pub fn outline_offset(&self, anchor: &str) -> usize {
        if self.outline_anchor == anchor { usize::try_from(self.outline_offset).unwrap_or(0) } else { 0 }
    }

    /// 🏷️ Marks the parts one execution wrote with its `tick`: a part it only carried over from `before` keeps the order it had there. `stepped` says the execution was a press, release, key or typed line of the gesture, which owns the step and the preview even when both look unchanged; `ended` that it closed the entry line, which it then owns too.
    pub fn stamped(mut self, before: &Self, stepped: bool, ended: bool, tick: u64) -> Self {
        let step = stepped || self.gesture != before.gesture || self.entered_group != before.entered_group || self.preview.edit != before.preview.edit;
        let preview = stepped || self.preview.marks != before.preview.marks || self.preview.running != before.preview.running || self.preview.surface != before.preview.surface;
        self.step_generation = if step { tick } else { before.step_generation };
        self.entry_generation = if ended || self.engagement_input != before.engagement_input { tick } else { before.entry_generation };
        self.pointer_generation = if preview { tick } else { before.pointer_generation };
        self.outline_generation = if self.outline_generation != before.outline_generation || self.outline_anchor != before.outline_anchor || self.outline_offset != before.outline_offset { tick } else { before.outline_generation };
        self
    }

    /// 👻️ The preview this window shows: no marks where they were published before the last tool change, in whichever window that was.
    pub fn shown(mut self, ghosts_before: u64) -> Preview {
        if self.pointer_generation < ghosts_before {
            self.preview.marks.clear();
            self.preview.running = false;
            self.preview.surface = false;
        }
        self.preview
    }

    /// 🔀️ The root `base` becomes when this publication lands on it: every part `base` holds from a later execution stays.
    pub fn over(mut self, base: &Self) -> Self {
        if base.step_generation > self.step_generation {
            self.step_generation = base.step_generation;
            self.gesture.clone_from(&base.gesture);
            self.entered_group.clone_from(&base.entered_group);
            self.preview.edit.clone_from(&base.preview.edit);
        }
        if base.entry_generation > self.entry_generation {
            self.entry_generation = base.entry_generation;
            self.engagement_input.clone_from(&base.engagement_input);
        }
        if base.pointer_generation > self.pointer_generation {
            self.pointer_generation = base.pointer_generation;
            self.preview.marks.clone_from(&base.preview.marks);
            self.preview.running = base.preview.running;
            self.preview.surface = base.preview.surface;
        }
        if base.outline_generation > self.outline_generation {
            self.outline_generation = base.outline_generation;
            self.outline_anchor.clone_from(&base.outline_anchor);
            self.outline_offset = base.outline_offset;
        }
        self
    }
}

semio_framework_value::artifact_retire_struct!(BimWindowTransient { engagement_input, pointer_generation, preview, gesture, entered_group, step_generation, entry_generation, outline_anchor, outline_offset, outline_generation });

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
    fields: { engagement_input: String, pointer_generation: u64, preview: Preview, gesture: GestureStage, entered_group: String, step_generation: u64, entry_generation: u64, outline_anchor: String, outline_offset: u64, outline_generation: u64 },
}

#[path = "📢️publication/🦀️.rs"]
mod publication;
pub use publication::*;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
