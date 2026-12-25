//! 📤️ Files in and out: `exportMedia` answers a `DownloadMediaExport`, `loadMediaRequest` a `RequestFileOpen` the shell answers with
//! `importMediaFile`, which puts the file into the document as one undoable edit. The formats live in `🚪️io`.

use crate::editor::bitmap::commands::{pin_solution, set_active_example};
use crate::schema::snapshot::BitmapSnapshot;
use crate::standards::v1::subsets::any::io::exchange::{self, refusal, refusal_data, ExportedFile, Imported, IMPORT_EXTENSIONS};
use crate::standards::v1::subsets::any::io::raster::Loss;
use crate::BitmapMutation;
use semio_framework::kernel::Effect;
use semio_framework_diagnostic::notice::{notices_value, Notice};
use semio_plugin::{ArtifactView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};

/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const BITMAP_FILE_OPEN_REQUEST: u64 = 1_401;
/// 📏️ The largest file the picker or a drop hands over.
pub const BITMAP_FILE_RAW_BYTES: u32 = 4 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const BITMAP_FILE_PAYLOAD_BYTES: usize = (BITMAP_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

/// 🚫️ A refused file: the shell words it by its code and places in the person's language, the message carries both texts as data.
fn refused(reason: Notice) -> Fault {
    let fault = Fault::new(FaultOrigin::App, reason.code.clone(), refusal_data(&reason));
    reason.params.0.into_iter().fold(fault, |fault, (name, value)| fault.with_param(name, value))
}

/// 🧩️ A file whose payload string cannot be taken apart.
fn garbled(detail: String) -> Fault {
    refused(refusal("wfc.bitmap.import.payload", &[("detail", detail)]))
}

/// 📣️ The notice naming what a file or the document did not hold: one sentence in the person's language, or for a caller
/// without a person the notices as data, each with its code and both texts.
pub fn loss_notice(name: &str, losses: &[Loss], view: Option<&ViewModel>) -> Option<Effect> {
    if losses.is_empty() {
        return None;
    }
    let message = match view {
        Some(view) => format!("{name}: {}", losses.iter().map(|loss| loss.text(view.locale)).collect::<Vec<_>>().join(" ")),
        None => semio_framework_pack_json::to_json_string(&notices_value(&losses.iter().map(|loss| loss.notice(Some(name))).collect::<Vec<_>>())),
    };
    Some(Effect::Notify { message })
}

/// 📄️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    if payload.len() > BITMAP_FILE_PAYLOAD_BYTES {
        return Err(refused(refusal("wfc.bitmap.import.too-large", &[("limit", (BITMAP_FILE_RAW_BYTES >> 20).to_string())])));
    }
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| garbled("data url without a body".into()))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| garbled(format!("{error:?}")))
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

/// 📤️ Writes the document, or the `shown` output, in `format`. Pixels still open are written transparent and named in the
/// loss notice.
pub fn export(format: &str, snapshot: &BitmapSnapshot, shown: Option<&[Option<u32>]>, view: Option<&ViewModel>) -> Result<Emit<BitmapMutation>, Fault> {
    let mut document = std::borrow::Cow::Borrowed(snapshot);
    let open = shown.map_or(0, |shown| shown.iter().filter(|color| color.is_none()).count());
    let mut gap = 0u8;
    if let Some(shown) = shown.filter(|_| open > 0 && !matches!(format, "json" | "txt")) {
        let used: std::collections::BTreeSet<u32> = shown.iter().flatten().copied().collect();
        let index = (0..=u32::from(u8::MAX)).rev().find(|index| *index as usize <= snapshot.input.palette.len() && !used.contains(index)).ok_or_else(|| refused(refusal("wfc.bitmap.export.encoder", &[("detail", "palette".to_string())])))?;
        let palette = &mut document.to_mut().input.palette;
        let transparent = crate::schema::snapshot::BitmapColor { r: 0, g: 0, b: 0, a: 0 };
        match palette.get_mut(index as usize) {
            Some(color) => *color = transparent,
            None => palette.push(transparent),
        }
        gap = index as u8;
    }
    let solved: Option<Vec<u8>> = shown.map(|shown| shown.iter().map(|color| color.map_or(gap, |color| color as u8)).collect());
    let mut file = exchange::export_file(&document, format, solved.as_deref()).map_err(refused)?;
    if open > 0 && !matches!(format, "json" | "txt") {
        file.losses.push(Loss::Open { pixels: open });
    }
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

/// 📥️ The document an opened file leaves behind: a picture replaces the sample, drops the pins and restrictions, and keeps the
/// ground colour at its place in the new palette or switches it off; a `json` or `txt` file replaces the document.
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
            if let Some(ground) = next.model.ground {
                let color = next.input.palette.get(ground as usize);
                next.model.ground = input.palette.iter().position(|other| Some(other) == color).map(|at| at as u32);
                if next.model.ground.is_none() {
                    losses.push(Loss::Ground);
                }
            }
            next.input = input;
            next
        }
    }
}

/// 📥️ Imports the opened file as one undoable batch of ordinary mutations.
pub fn import(name: &str, payload: &str, doc: &ArtifactView<'_, BitmapSnapshot>, view: Option<&ViewModel>) -> Result<Emit<BitmapMutation>, Fault> {
    let (imported, mut losses) = exchange::import_file(name, &opened_file_bytes(payload)?).map_err(refused)?;
    let next = imported_document(doc.snapshot, imported, &mut losses);
    let mutations = if next == *doc.snapshot { Vec::new() } else { set_active_example::transition_operations(doc.snapshot, &next) };
    Ok(Emit { artifact_mutations: mutations, effects: loss_notice(name, &losses, view).into_iter().collect(), ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() })
}

/// 🧷️ What an export of pixels writes: the output shown by the run that has not ended, else the retained solve of this
/// document; with neither, it is refused.
pub fn shown_pixels(snapshot: &BitmapSnapshot, live: Option<Vec<Option<u32>>>, transient: Option<&crate::editor::bitmap::transient::BitmapTransient>, revision: &[u8; 32]) -> Result<Vec<Option<u32>>, Fault> {
    let retained = || {
        let transient = transient?;
        let pixels = pin_solution::preview_pixels(snapshot, transient, revision).ok()?;
        pin_solution::solved_colors(snapshot, pixels, transient.output_decided.as_deref()).ok()
    };
    live.or_else(retained).filter(|shown| shown.len() == (snapshot.output.width as usize) * (snapshot.output.height as usize) && shown.iter().any(Option::is_some)).ok_or_else(|| refused(refusal("wfc.bitmap.export.unsolved", &[])))
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
