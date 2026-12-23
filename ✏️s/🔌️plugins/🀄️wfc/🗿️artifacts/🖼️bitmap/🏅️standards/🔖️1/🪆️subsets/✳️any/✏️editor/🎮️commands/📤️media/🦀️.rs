//! 📤️ Files in and out: `exportMedia` answers a `DownloadMediaExport`, `loadMediaRequest` a `RequestFileOpen` the shell answers with
//! `importMediaFile`, which puts the file into the document as one undoable edit. The formats live in `🚪️io`.

use crate::editor::bitmap::commands::{pin_solution, set_active_example};
use crate::schema::snapshot::BitmapSnapshot;
use crate::standards::v1::subsets::any::io::exchange::{self, ExchangeError, ExportedFile, Imported, IMPORT_EXTENSIONS};
use crate::standards::v1::subsets::any::io::raster::Loss;
use crate::standards::v1::subsets::any::io::text::snapshot::decode_base64;
use crate::BitmapMutation;
use semio_framework::kernel::Effect;
use semio_plugin::{ArtifactView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};

/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const BITMAP_FILE_OPEN_REQUEST: u64 = 1_401;
/// 📏️ The largest file the picker or a drop hands over.
pub const BITMAP_FILE_RAW_BYTES: u32 = 4 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const BITMAP_FILE_PAYLOAD_BYTES: usize = (BITMAP_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

fn refused(code: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), code)
}

/// 🚫️ The localized refusal behind one exchange failure.
pub fn media_fault(error: &ExchangeError) -> Fault {
    let code = match error {
        ExchangeError::Format(_) => "wfc.bitmap.media.format",
        ExchangeError::Unreadable(_) => "wfc.bitmap.media.unreadable",
        ExchangeError::Unsolved => "wfc.bitmap.preview.unavailable",
        ExchangeError::Write(_) => "wfc.bitmap.media.write",
    };
    Fault::new(FaultOrigin::App, FaultCode::new(code), error.to_string())
}

/// 📣️ The notice naming what a file or the document did not hold; a headless run has no presentation context.
pub fn loss_notice(name: &str, losses: &[Loss], view: Option<&ViewModel>) -> Option<Effect> {
    let view = view.filter(|_| !losses.is_empty())?;
    let list = losses.iter().map(|loss| loss.text(view.locale)).collect::<Vec<_>>().join(" ");
    Some(Effect::Notify { message: format!("{name}: {list}") })
}

/// 📄️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    if payload.len() > BITMAP_FILE_PAYLOAD_BYTES {
        return Err(refused("wfc.bitmap.media.too-large"));
    }
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| refused("wfc.bitmap.media.unreadable"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|_| refused("wfc.bitmap.media.unreadable"))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📤️ The download of one exported file: text stays text, everything else travels as base64.
pub fn download_effect(file: ExportedFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }
}

/// 📤️ Writes the document, or the solved output `pixels` of the preview, in `format`.
pub fn export(format: &str, snapshot: &BitmapSnapshot, pixels: Option<&str>, view: Option<&ViewModel>) -> Result<Emit<BitmapMutation>, Fault> {
    let solved = pixels.map(|pixels| decode_base64(pixels).ok_or_else(|| refused("wfc.bitmap.solution.pixels-invalid"))).transpose()?;
    let file = exchange::export_file(snapshot, format, solved.as_deref()).map_err(|error| media_fault(&error))?;
    let notice = loss_notice(&file.name, &file.losses, view);
    Ok(Emit { effects: std::iter::once(download_effect(file)).chain(notice).collect(), ..Default::default() })
}

/// 📂️ Opens the host's file picker.
pub fn load_request() -> Emit<BitmapMutation> {
    Emit::effect(Effect::RequestFileOpen {
        max_file_bytes: Some(BITMAP_FILE_RAW_BYTES),
        req: semio_plugin::RequestId(BITMAP_FILE_OPEN_REQUEST),
        accept: IMPORT_EXTENSIONS.join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importMediaFile".into(),
        multiple: false,
        args: None,
    })
}

/// 📥️ The document an opened file leaves behind: a picture replaces the sample and drops the pins, restrictions and ground its
/// palette no longer carries; a `json` or `txt` file replaces the document.
pub fn imported_document(current: &BitmapSnapshot, imported: Imported, losses: &mut Vec<Loss>) -> BitmapSnapshot {
    match imported {
        Imported::Document(document) => *document,
        Imported::Sample(input) if input == current.input => current.clone(),
        Imported::Sample(input) => {
            let mut next = current.clone();
            if !next.pinned.is_empty() || !next.restricted.is_empty() {
                losses.push(Loss::Constraints { pins: next.pinned.len(), restrictions: next.restricted.len() });
                next.pinned.clear();
                next.restricted.clear();
            }
            if next.model.ground.is_some_and(|ground| ground as usize >= input.palette.len()) {
                next.model.ground = None;
                losses.push(Loss::Ground);
            }
            next.input = input;
            next
        }
    }
}

/// 📥️ Imports the opened file as one undoable batch of ordinary mutations.
pub fn import(name: &str, payload: &str, doc: &ArtifactView<'_, BitmapSnapshot>, view: Option<&ViewModel>) -> Result<Emit<BitmapMutation>, Fault> {
    let (imported, mut losses) = exchange::import_file(name, &opened_file_bytes(payload)?).map_err(|error| media_fault(&error))?;
    let next = imported_document(doc.snapshot, imported, &mut losses);
    let mutations = if next == *doc.snapshot { Vec::new() } else { set_active_example::transition_operations(doc.snapshot, &next) };
    Ok(Emit { artifact_mutations: mutations, effects: loss_notice(name, &losses, view).into_iter().collect(), ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() })
}

/// 🧷️ The complete preview an export of pixels needs: finished, current and covering the whole output.
pub fn exportable_pixels<'a>(snapshot: &BitmapSnapshot, transient: &'a crate::editor::bitmap::transient::BitmapTransient, revision: &[u8; 32]) -> Result<&'a str, Fault> {
    let pixels = pin_solution::preview_pixels(snapshot, transient, revision)?;
    transient.output_decided.is_none().then_some(pixels).ok_or_else(|| pin_solution::preview_fault("unavailable"))
}
