//! 📤️ Files in and out of the wfc3d editor: `exportMedia` answers a `DownloadMediaExport` of the shown solve, `loadMediaRequest` a
//! `RequestFileOpen` the shell answers with `importMediaFile`, which replaces the document as one undoable edit. The formats live in `🚪️io`.

use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::io::exchange::{export_file, import_file, refusal, refusal_data, IMPORT_EXTENSIONS, Wfc3dLoss};
use semio_framework_diagnostic::notice::{notices_value, Notice};
use semio_plugin::{Effect, Emit, Fault};
use std::collections::BTreeMap;
use crate::{Wfc3dMutation, Wfc3dSnapshot};

/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const WFC_3D_FILE_OPEN_REQUEST: u64 = 1_831;
/// 📏️ The largest file the picker hands over; an escaped payload stays within the retained command ceiling.
pub const WFC_3D_FILE_BYTES: u32 = 256 * 1024;

/// 🚫️ A refused file: the shell words it by its code and places in the person's language, the message carries both texts as data.
fn refused(reason: Notice) -> Fault {
    let fault = Fault::new(semio_plugin::FaultOrigin::App, reason.code.clone(), refusal_data(&reason));
    reason.params.0.into_iter().fold(fault, |fault, (name, value)| fault.with_param(name, value))
}

/// 🏷️ One dropped thing as data: its code, its count and both sentences.
fn loss_notice(loss: &Wfc3dLoss) -> Notice {
    let (kind, count) = match *loss {
        Wfc3dLoss::Unsolved(count) => ("unsolved", Some(count)),
        Wfc3dLoss::Placeholder(count) => ("placeholder", Some(count)),
        Wfc3dLoss::Colours => ("colours", None),
        Wfc3dLoss::Names => ("names", None),
        Wfc3dLoss::Picture => ("picture", None),
    };
    let params: Vec<(&str, String)> = count.map(|count| ("count", count.to_string())).into_iter().collect();
    Notice::new(&format!("wfc3d.export.{kind}"), &params, loss.message("en"), loss.message("de"))
}

/// 📣️ What the file drops: one sentence in the person's language, or for a caller without a person the notices as data, each
/// with its code and both texts.
fn loss_message(notices: &[Notice], locale: Option<semio_ui_locale::Locale>) -> String {
    match locale {
        Some(locale) => notices.iter().filter_map(|notice| notice.text.in_locale(locale.as_str())).collect::<Vec<_>>().join(" "),
        None => semio_framework_pack_json::to_json_string(&notices_value(notices)),
    }
}

/// 📤️ The download of the document in `format` with the shown assignment, and a message in the person’s language naming what the format dropped.
pub fn export<C>(document: &Wfc3dSnapshot, shown: &BTreeMap<String, String>, format: &str, locale: Option<semio_ui_locale::Locale>) -> Result<Emit<Wfc3dMutation, C>, Fault> {
    let file = export_file(document, shown, format.trim()).map_err(refused)?;
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    if data.len() > super::WFC_3D_RETAINED_OUTPUT_BYTES / 2 {
        return Err(refused(refusal("wfc3d.export.too-large", &[("format", format.trim().to_string())])));
    }
    let mut effects = vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }];
    if !file.losses.is_empty() {
        effects.push(Effect::Notify { message: loss_message(&file.losses.iter().map(loss_notice).collect::<Vec<_>>(), locale) });
    }
    Ok(Emit { effects, ..Default::default() })
}

/// 📂️ Asks the shell for a problem file.
pub fn request<C>() -> Emit<Wfc3dMutation, C> {
    Emit::effect(Effect::RequestFileOpen {
        req: semio_plugin::RequestId(WFC_3D_FILE_OPEN_REQUEST),
        accept: IMPORT_EXTENSIONS.join(","),
        read_as: Some("text".into()),
        import_action: "importMediaFile".into(),
        args: None,
        multiple: false,
        max_file_bytes: Some(WFC_3D_FILE_BYTES),
    })
}

/// 📥️ Replaces the document with the opened file's problem; an identical one leaves no trace.
pub fn import<C>(document: &Wfc3dSnapshot, name: &str, payload: &str) -> Result<Emit<Wfc3dMutation, C>, Fault> {
    let next = import_file(name, payload.as_bytes()).map_err(refused)?;
    let mutations = super::replace_document_mutations(document, &next);
    Ok(if mutations.is_empty() { Emit::default() } else { Emit::mutations(mutations) })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
