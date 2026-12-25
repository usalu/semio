//! 📂️ Layout play app commands command — `import-file`.

use crate::canvas_drop;
use crate::cards;
use crate::config::{LayoutConfig, LayoutConfigMutation};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📏️ The largest file a drop or paste hands over.
pub const MAX_FILE_BYTES: u32 = 8 * 1024 * 1024;

/// 📷️ The largest picture kept with its original; the shell hands over a small preview of it.
pub const MAX_PICTURE_BYTES: u32 = 64 * 1024 * 1024;

/// 📦️ The longest data URL of an admitted file: its base64 body and header.
pub const MAX_PAYLOAD_BYTES: usize = (MAX_FILE_BYTES as usize).div_ceil(3) * 4 + 128;

/// 🗂️ The media types the registered cards read, in registry order.
pub fn media_types() -> Vec<&'static str> {
    let mut types = Vec::new();
    for media in cards::entries().iter().flat_map(|card| card.descriptor.media) {
        if !types.contains(&media.mime) {
            types.push(media.mime);
        }
    }
    types
}

/// 🛬️ The extensions and media types a drop onto the window hands over.
pub fn drop_types() -> Vec<String> {
    let extensions = cards::entries().iter().flat_map(|card| card.descriptor.media).flat_map(|media| media.extensions).map(|extension| format!(".{extension}"));
    let documents = crate::import_document::DOCUMENT_FORMATS.iter().map(|(extension, _)| format!(".{extension}"));
    let mut types: Vec<String> = extensions.chain(media_types().into_iter().map(str::to_owned)).collect();
    types.extend(documents.filter(|extension| !types.contains(extension)).collect::<Vec<_>>());
    types
}

/// 📨️ A file the shell hands over: its data URL, name and drop point in page coordinates. For a picture whose original the
/// shell keeps, the data URL is its preview and `original`, `width` and `height` name the original.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-file")]
pub struct ImportFile {
    pub payload: String,
    pub name: String,
    #[value(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

impl ImportFile {
    /// 📷️ The original this command names, `None` without one.
    fn picture_original(&self) -> Result<Option<canvas_drop::PictureOriginal<'_>>, Fault> {
        match (&self.original, self.width, self.height) {
            (None, None, None) => Ok(None),
            (Some(hash), Some(width), Some(height)) if hash.len() == 64 && hash.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) && width > 0 && height > 0 => Ok(Some(canvas_drop::PictureOriginal { hash, width, height })),
            _ => Err(crate::faults::MEDIA_UNSUPPORTED.fault()),
        }
    }
}

/// 📂️ Whether a handed-over file is opened as the document: no card reads it, it is no picture, and its extension names a document format.
pub fn opens_document(name: &str, data_url: &str) -> bool {
    let mime = cards::data_url_mime(data_url);
    cards::for_media(mime, name).is_none() && !mime.starts_with("image/") && crate::import_document::format_of(name).is_some()
}

pub fn handle(command: &ImportFile, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    if command.payload.len() > MAX_PAYLOAD_BYTES || !command.payload.starts_with("data:") {
        return Err(crate::faults::MEDIA_UNSUPPORTED.fault());
    }
    if opens_document(&command.name, &command.payload) {
        return crate::import_document::handle(&crate::import_document::ImportDocument { payload: command.payload.clone(), name: command.name.clone() }, doc, cfg);
    }
    canvas_drop::place_file(&command.name, &command.payload, command.picture_original()?, command.x.zip(command.y), doc, cfg)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
