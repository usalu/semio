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
    extensions.chain(media_types().into_iter().map(str::to_owned)).collect()
}

/// 📨️ A file the shell hands over: its data URL, name and drop point in page coordinates.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-file")]
pub struct ImportFile {
    pub payload: String,
    pub name: String,
    #[value(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

pub fn handle(command: &ImportFile, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    if command.payload.len() > MAX_PAYLOAD_BYTES || !command.payload.starts_with("data:") {
        return Err(crate::faults::MEDIA_UNSUPPORTED.fault());
    }
    canvas_drop::place_file(&command.name, &command.payload, command.x.zip(command.y), doc, cfg)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
