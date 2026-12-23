//! 📤️ Animate presentation app commands — files in and out: `exportDeck` downloads the deck in the chosen format (a PNG per
//! slide when the source picture's bytes are at hand, else it first asks for them), `loadDeckRequest` opens the host's file
//! picker and `importDeckFile` turns the opened or dropped file into one undoable edit. The formats live in `🚪️io`.

#![allow(clippy::result_large_err)]

use crate::editor::animate::config::{PresentationConfig, PresentationConfigMutation};
use crate::editor::animate::support::{interaction_select_effect, tile_roster_mutations, PresentationDispatchCtx};
use crate::mutations::replace_source::ReplaceSource;
use crate::standards::v1::subsets::any::schema::mutations::PresentationMutation;
use crate::PresentationSnapshot;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_animate_presentation_viewer::standards::v1::subsets::any::io::exchange::{data_url_picture, export_presentation, import_presentation, ExportedFile, FileKind, Notice};

/// 📦️ The file-open request id the shell echoes back.
pub const PRESENTATION_FILE_OPEN_REQUEST: u64 = 1_401;
/// 📏️ The largest file the picker or a drop hands over.
pub const PRESENTATION_FILE_RAW_BYTES: u32 = 8 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const PRESENTATION_FILE_BYTES: usize = (PRESENTATION_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 📁️ The extensions an import accepts.
pub const PRESENTATION_IMPORT_EXTENSIONS: [&str; 5] = [".pptx", ".pdf", ".md", ".json", ".txt"];
/// 🀄️ The most tiles one import may bring.
const MAXIMUM_IMPORTED_TILES: usize = 256;

fn fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.into())
}

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault("animate.presentation.file.unreadable", "data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault("animate.presentation.file.unreadable", error.to_string()))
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
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.media_type.to_string(), data, encoding }
}

/// 🗣️ Every notice as a message in the viewer's language, or in both when no view states one.
pub fn notice_effects(notices: &[Notice], view_state: Option<&semio_plugin::ViewModel>) -> Vec<Effect> {
    notices
        .iter()
        .map(|notice| {
            let message = match view_state {
                Some(view) => semio_plugin::LocalizedLabel::native(&notice.en, &notice.de).resolve(view.terminology, view.locale).to_string(),
                None => format!("{} / {}", notice.en, notice.de),
            };
            Effect::Notify { message }
        })
        .collect()
}

fn open_request(accept: String, import_action: &str, args: Option<DslValue>) -> Effect {
    Effect::RequestFileOpen { max_file_bytes: Some(PRESENTATION_FILE_RAW_BYTES), req: semio_plugin::RequestId(PRESENTATION_FILE_OPEN_REQUEST), accept, read_as: Some("dataUrl".into()), import_action: import_action.into(), multiple: false, args }
}

//#region 🔖️ExportDeck
pub mod export_deck {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-deck")]
    pub struct ExportDeck {
        pub format: String,
        /// 🖼️ The source picture the shell opened for a PNG export, empty otherwise.
        #[value(default)]
        pub payload: String,
    }

    pub fn handle(command: &ExportDeck, doc: &ArtifactView<'_, PresentationSnapshot>, _cfg: &ConfigView<'_, PresentationConfig>, ctx: &mut PresentationDispatchCtx) -> Result<Emit<PresentationMutation, PresentationConfigMutation>, Fault> {
        let format = command.format.trim().to_ascii_lowercase();
        let kind = FileKind::from_extension(&format).ok_or_else(|| fault("animate.presentation.export.format", format!("'{format}' is not an export format")))?;
        let picture = if command.payload.is_empty() { None } else { Some(opened_file_bytes(&command.payload)?) };
        let (source, _) = crate::presentation_working_scene(doc.snapshot);
        if kind == FileKind::Png && picture.is_none() && data_url_picture(&source.src).is_none() {
            let args = DslValue::object([("format".to_string(), DslValue::String(format))]);
            return Ok(Emit::effect(open_request(".png".into(), "exportDeck", Some(args))));
        }
        let exported = export_presentation(doc.snapshot, kind, picture.as_deref()).map_err(|message| fault("animate.presentation.export.failed", message))?;
        let mut effects: Vec<Effect> = exported.files.into_iter().map(download_effect).collect();
        effects.extend(notice_effects(&exported.notices, ctx.view_state.as_ref()));
        Ok(Emit { effects, ..Default::default() })
    }
}
//#endregion 🔖️ExportDeck

//#region 🔖️LoadDeckRequest
pub mod load_deck_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-deck-request")]
    pub struct LoadDeckRequest {}

    pub fn handle(_command: &LoadDeckRequest, _doc: &ArtifactView<'_, PresentationSnapshot>, _cfg: &ConfigView<'_, PresentationConfig>, _ctx: &mut PresentationDispatchCtx) -> Result<Emit<PresentationMutation, PresentationConfigMutation>, Fault> {
        Ok(Emit::effect(open_request(PRESENTATION_IMPORT_EXTENSIONS.join(","), "importDeckFile", None)))
    }
}
//#endregion 🔖️LoadDeckRequest

//#region 🔖️ImportDeckFile
pub mod import_deck_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-deck-file")]
    pub struct ImportDeckFile {
        pub name: String,
        pub payload: String,
    }

    /// 📥️ Replaces the tiles (and the source picture, when the file states one) as one edit.
    pub fn handle(command: &ImportDeckFile, doc: &ArtifactView<'_, PresentationSnapshot>, _cfg: &ConfigView<'_, PresentationConfig>, ctx: &mut PresentationDispatchCtx) -> Result<Emit<PresentationMutation, PresentationConfigMutation>, Fault> {
        let bytes = opened_file_bytes(&command.payload)?;
        let imported = import_presentation(&command.name, &bytes).map_err(|message| fault("animate.presentation.import.failed", message))?;
        if imported.tiles.len() > MAXIMUM_IMPORTED_TILES {
            return Err(fault("animate.presentation.import.too-many-slides", format!("the file has more than {MAXIMUM_IMPORTED_TILES} slides")));
        }
        let mut mutations = Vec::new();
        let (held, _) = crate::presentation_working_scene(doc.snapshot);
        if let Some(source) = imported.source.filter(|source| source.src != held.src || source.frame != held.frame) {
            mutations.push(PresentationMutation::ReplaceSource(ReplaceSource { new_source: source }));
        }
        mutations.extend(tile_roster_mutations(doc.snapshot, imported.tiles));
        let mut effects = vec![interaction_select_effect(&[], "replace")];
        effects.extend(notice_effects(&imported.notices, ctx.view_state.as_ref()));
        Ok(Emit { artifact_mutations: mutations, effects, ..Default::default() })
    }
}
//#endregion 🔖️ImportDeckFile

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
