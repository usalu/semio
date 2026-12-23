//! 🫧️ Which rows one Design window has asked for.

use semio_framework_value_derive::{FromValue, ToValue};

/// 🪟️ The most rows one request is answered with.
pub const MAXIMUM_ROWS: u64 = 240;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsBuilderWindowTransient {
    pub first: u32,
    pub count: u32,
}

impl FormsBuilderWindowTransient {
    /// 📥️ Admits a requested range, bounded in length.
    pub fn showing(first: u64, count: u64) -> Self { Self { first: u32::try_from(first).unwrap_or(u32::MAX), count: count.min(MAXIMUM_ROWS) as u32 } }

    /// 📤️ The rows to deliver; before the first request the host's default window.
    pub fn range(&self) -> (usize, usize) {
        if self.count == 0 { (0, semio_plugin::BLOCK_LIST_WINDOW_ROWS as usize) } else { (self.first as usize, self.count as usize) }
    }
}

semio_framework_value::artifact_retire_struct!(FormsBuilderWindowTransient { first, count });

semio_plugin::transient_root! {
    state: FormsBuilderWindowTransient,
    mutation: FormsBuilderWindowTransientMutation,
    diff: FormsBuilderWindowTransientDiff,
    owner: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📝️blueprint/🪟️windows/🧱️builder/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Forms Design Window Transient",
    payload_schema: "forms.builder-window-transient",
    envelope: "s.forms.forms.builder-window-transient",
    extension: "formsbuilderwindowtransient",
    fields: { first: u32, count: u32 },
}

semio_plugin::window_transient_owners! {
    state: FormsBuilderWindowTransient,
    mutation: FormsBuilderWindowTransientMutation,
    windows: {
        FormsBuilderWindowTransientOwner => super::FORMS_PLAY_WINDOW_BLUEPRINT,
    },
}
