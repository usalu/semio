//! 📤️ Files in and out of the wfc2d editor: `exportMedia` answers a `DownloadMediaExport` of the shown board, `loadMediaRequest` a
//! `RequestFileOpen` the shell answers with `importMediaFile`, which replaces the document as one undoable edit. The formats live in `🚪️io`.

use crate::mutations::replace_content;
use crate::schema::mutations::replace_content::Wfc2dContent;
use crate::standards::v1::subsets::any::io::exchange::{export_file, import_file, IMPORT_EXTENSIONS};
use crate::{Wfc2dMutation, Wfc2dSnapshot};
use semio_plugin::{Effect, Emit, Fault};
use semio_s_artifact_stdio_semio_drawing::io::refusal::bilingual_line;
use std::collections::BTreeMap;

/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const WFC_2D_FILE_OPEN_REQUEST: u64 = 1_821;
/// 📏️ The largest file the picker hands over; an escaped payload stays within the retained command ceiling.
pub const WFC_2D_FILE_BYTES: u32 = 256 * 1024;

fn refused(code: &'static str, message: String) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}

/// 📤️ The download of the board in `format` with the shown assignment, and a message naming what the format dropped.
pub fn export<C>(document: &Wfc2dSnapshot, shown: &BTreeMap<String, String>, format: &str) -> Result<Emit<Wfc2dMutation, C>, Fault> {
    let file = export_file(document, shown, format.trim()).map_err(|error| refused("wfc2d.media.export", error))?;
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let mut effects = vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }];
    effects.extend(bilingual_line(&file.notices).map(|message| Effect::Notify { message }));
    Ok(Emit { effects, ..Default::default() })
}

/// 📂️ Asks the shell for a board file.
pub fn request<C>() -> Emit<Wfc2dMutation, C> {
    Emit::effect(Effect::RequestFileOpen {
        req: semio_plugin::RequestId(WFC_2D_FILE_OPEN_REQUEST),
        accept: IMPORT_EXTENSIONS.join(","),
        read_as: Some("text".into()),
        import_action: "importMediaFile".into(),
        args: None,
        multiple: false,
        max_file_bytes: Some(WFC_2D_FILE_BYTES),
    })
}

/// 📥️ Replaces the document with the opened file's board; an identical board leaves no trace.
pub fn import<C>(document: &Wfc2dSnapshot, name: &str, payload: &str) -> Result<Emit<Wfc2dMutation, C>, Fault> {
    let next = import_file(name, payload.as_bytes()).map_err(|error| refused("wfc2d.media.import", error))?;
    let content = Wfc2dContent::of(&next);
    Ok(if content.is_held_by(document) { Emit::default() } else { Emit::mutations(vec![replace_content(content)]) })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
