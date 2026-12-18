//! 📤️ The checked Generation 2D SVG file output declaration.

use semio_plugin::plugin_app_close_prelude::{EXPORT_MEDIA_FILE_ACTION_ID, media_file_export_command_definition};
use semio_plugin::{CommandDefinition, LocalizedLabel, MediaPortDirection, MediaPortSpec, PortMultiplicity};
use semio_plugin::{ArtifactMediaExportJobRequest, ArtifactReservedJob, EditorApp, MediaConstruction};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_procedural_2d_svg_publication::{document, job, pages};

use super::Generation2dPlayApp;

#[path = "🏭️factory/🦀️.rs"]
mod factory;

#[path = "📥️source/🦀️.rs"]
mod source;

#[path = "🧵️program/🦀️.rs"]
mod program;

pub(super) use factory::SvgFileFactory;

/// 🎟️ Admits the native producer belonging to this editor's SVG output port.
pub(super) fn admit(
    request: &mut Option<ArtifactMediaExportJobRequest<EditorApp<Generation2dPlayApp>>>,
    output: &mut Option<Box<dyn ArtifactReservedJob + Send>>,
    construction: &mut MediaConstruction, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    job::SvgFileJob::<EditorApp<Generation2dPlayApp>, program::MountedSvgProgram>::admit(request, output, construction, cx)
}

/// 🔌️ The binary SVG file port of the committed Generation 2D drawing.
pub(super) fn port() -> MediaPortSpec {
    MediaPortSpec {
        id: pages::PORT.into(),
        label: LocalizedLabel::native("SVG Drawing", "SVG-Zeichnung"),
        direction: MediaPortDirection::Out,
        media_type: pages::MEDIA,
        kind_id: Some(pages::FORMAT.into()),
        required: false,
        multiplicity: PortMultiplicity::Many,
    }
}

/// 🗂️ The localized checked file download for the SVG drawing port.
pub(super) fn command() -> CommandDefinition {
    media_file_export_command_definition(
        EXPORT_MEDIA_FILE_ACTION_ID,
        LocalizedLabel::native("Export Drawing as SVG", "Zeichnung als SVG exportieren"),
        pages::PORT,
        pages::FILENAME,
        pages::MIME,
        pages::FORMAT,
    ).with_in_palette(true)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
