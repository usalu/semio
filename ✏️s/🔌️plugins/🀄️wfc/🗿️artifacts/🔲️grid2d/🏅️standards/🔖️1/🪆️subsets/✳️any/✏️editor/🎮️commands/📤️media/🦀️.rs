//! 📤️ Files in and out of the grid2d editor: `exportMedia` answers a `DownloadMediaExport` of the shown grid, `loadMediaRequest` a
//! `RequestFileOpen` the shell answers with `importMediaFile`, which replaces the document as one undoable edit. The formats live in `🚪️io`.

use crate::mutations::replace_content;
use crate::schema::mutations::replace_content::Grid2dContent;
use crate::standards::v1::subsets::any::io::exchange::{export_file, import_file, refusal_data, IMPORT_EXTENSIONS};
use crate::{Grid2dMutation, Grid2dSnapshot};
use semio_framework_diagnostic::notice::{notices_value, Notice};
use semio_plugin::{Effect, Emit, Fault};
use std::collections::BTreeMap;

/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const WFC_GRID2D_FILE_OPEN_REQUEST: u64 = 1_822;
/// 📏️ The largest file the picker hands over; an escaped payload stays within the retained command ceiling.
pub const WFC_GRID2D_FILE_BYTES: u32 = 384 * 1024;

/// 🚫️ A refused file: the shell words it by its code and places in the person's language, the message carries both texts as data.
fn refused(reason: Notice) -> Fault {
    let fault = Fault::new(semio_plugin::FaultOrigin::App, reason.code.clone(), refusal_data(&reason));
    reason.params.0.into_iter().fold(fault, |fault, (name, value)| fault.with_param(name, value))
}

/// 📣️ What the file drops: one sentence in the person's language, or for a caller without a person the notices as data, each
/// with its code and both texts.
fn loss_message(notices: &[Notice], locale: Option<semio_ui_locale::Locale>) -> String {
    match locale {
        Some(locale) => notices.iter().filter_map(|notice| notice.text.in_locale(locale.as_str())).collect::<Vec<_>>().join(" "),
        None => semio_framework_pack_json::to_json_string(&notices_value(notices)),
    }
}

/// 📤️ The download of the grid in `format` with the shown assignment, and a message in the person’s language naming what the format dropped.
pub fn export<C>(document: &Grid2dSnapshot, shown: &BTreeMap<(u32, u32), String>, format: &str, locale: Option<semio_ui_locale::Locale>) -> Result<Emit<Grid2dMutation, C>, Fault> {
    let file = export_file(document, shown, format.trim()).map_err(refused)?;
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let mut effects = vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }];
    if !file.notices.is_empty() {
        effects.push(Effect::Notify { message: loss_message(&file.notices, locale) });
    }
    Ok(Emit { effects, ..Default::default() })
}

/// 📂️ Asks the shell for a grid file.
pub fn request<C>() -> Emit<Grid2dMutation, C> {
    Emit::effect(Effect::RequestFileOpen {
        req: semio_plugin::RequestId(WFC_GRID2D_FILE_OPEN_REQUEST),
        accept: IMPORT_EXTENSIONS.join(","),
        read_as: Some("text".into()),
        import_action: "importMediaFile".into(),
        args: None,
        multiple: false,
        max_file_bytes: Some(WFC_GRID2D_FILE_BYTES),
    })
}

/// 📥️ Replaces the document with the opened file's grid; an identical grid leaves no trace.
pub fn import<C>(document: &Grid2dSnapshot, name: &str, payload: &str) -> Result<Emit<Grid2dMutation, C>, Fault> {
    let next = import_file(name, payload.as_bytes()).map_err(refused)?;
    let content = Grid2dContent::of(&next);
    Ok(if content.is_held_by(document) { Emit::default() } else { Emit::mutations(vec![replace_content(content)]) })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
