//! 🧵️ Drawing editor region jobs: erasing, simplifying, outlining, offsetting, flattening and the measured selection edits as one retained command job, generic over the owning app.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
use semio_s_artifact_draw_drawing_editor_commands::artboard::{fit_artboard_to_drawing, set_artboard_size};
use semio_s_artifact_draw_drawing_editor_commands::{edit_selection, erase_paths, flatten_boolean, offset_path, outline_stroke, preview_path_operation, simplify_paths};
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_DEFAULT_UTILITY;
use semio_s_artifact_draw_drawing_editor_io_commands::DRAWING_BOUNDED_PAYLOAD_SCHEMA;

pub const DRAWING_REGION_TOOL_IDS: &[&str] = &["erasePaths", "simplifyPaths", "outlineStroke", "flattenBoolean", "offsetPath", "previewPathOperation", "editSelection", "fitArtboardToDrawing", "setArtboardSize"];

pub const DRAWING_REGION_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "outlineStroke", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "flattenBoolean", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "offsetPath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "erasePaths", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "simplifyPaths", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "previewPathOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "fitArtboardToDrawing", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setArtboardSize", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
];

/// 🎯️ The commands this job runs, borrowed out of the owning app's command enum.
pub enum DrawingCommand<'a> {
    EditSelection(&'a edit_selection::EditSelection),
    FitArtboardToDrawing(&'a fit_artboard_to_drawing::FitArtboardToDrawing),
    SetArtboardSize(&'a set_artboard_size::SetArtboardSize),
    OutlineStroke(&'a outline_stroke::OutlineStroke),
    OffsetPath(&'a offset_path::OffsetPath),
    FlattenBoolean(&'a flatten_boolean::FlattenBoolean),
    ErasePaths(&'a erase_paths::ErasePaths),
    SimplifyPaths(&'a simplify_paths::SimplifyPaths),
    PreviewPathOperation(&'a preview_path_operation::PreviewPathOperation),
}

/// 🔌️ What an app's command enum states so this job can run its commands.
pub trait RegionCommandSource {
    fn region_command(&self) -> Option<DrawingCommand<'_>>;
    fn region_command_id(&self) -> &'static str;
}

#[path = "../🎮️commands/🎛️edit-selection/🔤️glyph-outline/🦀️.rs"]
pub mod glyph_outline;
#[path = "../🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs"]
mod region_job;
pub use region_job::*;
