//! 🗂 Asks the host to pick a snapshot or board picture file and re-dispatch import.

use crate::editor::puzzle2d::interaction::Puzzle2dActionCtx;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::kernel::Effect;

/// 🗂 Opens a file picker that re-dispatches `importSnapshot` with the picked file.
pub fn open_import_snapshot(ctx: &mut Puzzle2dActionCtx<'_>) {
    ctx.effects.push(Effect::RequestFileOpen { max_file_bytes: None, req: semio_plugin::RequestId(122), accept: "application/json,.json,.svg,.dxf,.dwg,.pdf,.txt".into(), read_as: Some("dataUrl".into()), import_action: "importSnapshot".into(), multiple: false, args: None });
    *ctx.ui_scope = UiDirtyScope::None;
}
