//! 🗂 Asks the host to pick a scene_snapshot JSON file and re-dispatch import.

use semio_s_artifact_puzzle_3d_editor_session::Puzzle3dActionCtx;
use semio_plugin::kernel::Effect;
use semio_s_artifact_puzzle_3d_io::catalog_bundles::CATALOG_ARCHIVE_BYTES;

/// 📁️ What the picker and a drop take: the document as JSON or zip, or a glTF file as a new object.
pub const PUZZLE3D_IMPORT_EXTENSIONS: [&str; 4] = [".json", ".zip", ".glb", ".gltf"];

/// 🗂 The file picker that re-dispatches `importSnapshot` with the picked bytes as a data URL.
pub fn puzzle3d_import_open_effect() -> Effect {
    Effect::RequestFileOpen {
        max_file_bytes: Some(CATALOG_ARCHIVE_BYTES as u32),
        req: semio_plugin::RequestId(121),
        accept: format!("application/json,{}", PUZZLE3D_IMPORT_EXTENSIONS.join(",")),
        read_as: Some("dataUrl".into()),
        import_action: "importSnapshot".into(),
        multiple: false,
        args: None,
    }
}

/// 🗂 Opens the file picker.
pub fn open_import_snapshot(ctx: &mut Puzzle3dActionCtx<'_>) {
    ctx.effects.push(puzzle3d_import_open_effect());
}
