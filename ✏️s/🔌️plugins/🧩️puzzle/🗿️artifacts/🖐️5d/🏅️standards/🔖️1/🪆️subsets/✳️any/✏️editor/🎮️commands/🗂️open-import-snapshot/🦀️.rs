//! 🗂 Asks the host to pick a JSON, zip, glTF or GLB file and re-dispatch import.

use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::interaction::Puzzle5dActionCtx;
use semio_plugin::kernel::Effect;
use semio_s_plugin_puzzle_retained::PUZZLE_IMPORT_TOTAL_BYTES;

/// 🗂 The request id this app's file picker answers on — distinct from puzzle 3d's (121) and puzzle
/// 2d's (122), so three editors mounted in one shell never collide on one open request.
pub const PUZZLE5D_OPEN_IMPORT_REQUEST: u64 = 123;

/// 🗂 Opens a file picker whose picked `data:` URL the shell dispatches to `importSnapshot` in
/// `semio_framework::kernel::IMPORT_CHUNK_BYTES` pages, reassembled by the framework before the action runs.
pub fn open_import_snapshot(ctx: &mut Puzzle5dActionCtx<'_>) {
    ctx.effects.push(Effect::RequestFileOpen {
        max_file_bytes: Some(PUZZLE_IMPORT_TOTAL_BYTES as u32),
        req: semio_plugin::RequestId(PUZZLE5D_OPEN_IMPORT_REQUEST),
        accept: "application/json,.json,.zip,.glb,.gltf".into(),
        read_as: Some("dataUrl".into()),
        import_action: "importSnapshot".into(),
        multiple: false,
    args: None, });
    ctx.abort = true;
}
