//! 📤️ Files in and out of the grid3d editor: `exportMedia` answers a `DownloadMediaExport` of the shown solve, `loadMediaRequest` a
//! `RequestFileOpen` the shell answers with `importMediaFile`, which replaces the document as one undoable edit. The formats live in `🚪️io`.

use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::io::exchange::{export_file, import_file, Grid3dExchangeError, IMPORT_EXTENSIONS};
use semio_plugin::{Effect, Emit, Fault};
use std::collections::BTreeMap;
use crate::standards::v1::subsets::any::schema::mutations::replace_content::{replace_content, Grid3dContent};
use crate::{Grid3dMutation, Grid3dSnapshot};

/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const GRID3D_FILE_OPEN_REQUEST: u64 = 1_841;
/// 📏️ The largest file the picker hands over; an escaped payload stays within the retained command ceiling.
pub const GRID3D_FILE_BYTES: u32 = 256 * 1024;

fn refused(code: &'static str, message: String) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}

fn exchange_fault(error: Grid3dExchangeError) -> Fault {
    let code = match error {
        Grid3dExchangeError::Format(_) => "wfc.grid3d.media.format",
        Grid3dExchangeError::NothingPlaced => "wfc.grid3d.media.nothing-placed",
        Grid3dExchangeError::Unreadable(_) => "wfc.grid3d.media.unreadable",
    };
    refused(code, error.to_string())
}

/// 📤️ The download of the document in `format` with the shown assignment, and a message naming what the format dropped.
pub fn export<C>(document: &Grid3dSnapshot, shown: &BTreeMap<String, String>, format: &str) -> Result<Emit<Grid3dMutation, C>, Fault> {
    let file = export_file(document, shown, format.trim()).map_err(exchange_fault)?;
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    if data.len() > super::GRID3D_RETAINED_OUTPUT_BYTES / 2 {
        return Err(refused("wfc.grid3d.media.too-large", format!("the {format} file needs {} bytes", data.len())));
    }
    let mut effects = vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }];
    if !file.losses.is_empty() {
        let line = |locale: &str| file.losses.iter().map(|loss| loss.message(locale)).collect::<Vec<_>>().join(" ");
        effects.push(Effect::Notify { message: format!("en: {} | de: {}", line("en"), line("de")) });
    }
    Ok(Emit { effects, ..Default::default() })
}

/// 📂️ Asks the shell for a problem file.
pub fn request<C>() -> Emit<Grid3dMutation, C> {
    Emit::effect(Effect::RequestFileOpen {
        req: semio_plugin::RequestId(GRID3D_FILE_OPEN_REQUEST),
        accept: IMPORT_EXTENSIONS.join(","),
        read_as: Some("text".into()),
        import_action: "importMediaFile".into(),
        args: None,
        multiple: false,
        max_file_bytes: Some(GRID3D_FILE_BYTES),
    })
}

/// 📥️ Replaces the document with the opened file's problem; an identical one leaves no trace.
pub fn import<C>(document: &Grid3dSnapshot, name: &str, payload: &str) -> Result<Emit<Grid3dMutation, C>, Fault> {
    let next = import_file(name, payload.as_bytes()).map_err(exchange_fault)?;
    let content = Grid3dContent::of(&next);
    Ok(if content.is_held_by(document) { Emit::default() } else { Emit::mutations(vec![replace_content(content)]) })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
