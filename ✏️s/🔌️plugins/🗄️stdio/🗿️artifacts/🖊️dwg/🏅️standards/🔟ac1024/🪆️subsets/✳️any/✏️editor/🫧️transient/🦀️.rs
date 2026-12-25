//! 🫧️ Window transient of the DWG canvas: the encoded [`DwgSession`](super::session::DwgSession).

use semio_framework_value_derive::{FromValue, ToValue};

/// 🫧️ One canvas window's stored session.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DwgCanvasTransient {
    pub session: String,
}

semio_framework_value::artifact_retire_struct!(DwgCanvasTransient { session });

semio_plugin::transient_root! {
    state: DwgCanvasTransient,
    mutation: DwgCanvasTransientMutation,
    diff: DwgCanvasTransientDiff,
    owner: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set DWG Canvas Window Transient",
    payload_schema: "stdio.dwg.canvas-window.transient",
    envelope: "s.stdio.dwg.canvas-window.transient",
    extension: "dwgcanvaswindowtransient",
    fields: { session: String },
}

semio_plugin::window_transient_owners! {
    state: DwgCanvasTransient,
    mutation: DwgCanvasTransientMutation,
    windows: {
        DwgCanvasTransientOwner => "dwg-canvas",
    },
}
