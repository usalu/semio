//! ✏️ The editor of `s.nest.nest2d`: canvas, parts, stock and report windows, the artifact and inspection panels, the nesting tools, and every durable change as one event mutation per intent.

#![allow(clippy::result_large_err)]

pub use semio_s_artifact_nest_2d_config::editor::nest2d::config;
pub use semio_s_artifact_nest_2d_presence::editor::nest2d::presence;
pub use semio_s_artifact_nest_2d_transient::editor::nest2d::transient;

#[path = "🎭️modes/✏️edit/🦀️.rs"]
mod edit_mode;
pub mod modes {
    pub mod edit {
        pub use super::super::edit_mode::{definition, layout, NEST_2D_EDIT_MODE_ID};
        pub use super::super::tools;
        pub use super::super::windows;
    }
}
#[path = "🎭️modes/✏️edit/🪟️windows/🦀️.rs"]
pub mod windows;
#[path = "."]
pub mod tools {
    #[path = "🎭️modes/✏️edit/🛠️tools/🪺️nest/🦀️.rs"]
    pub mod nest;
    #[path = "🎭️modes/✏️edit/🛠️tools/✋️transform/🦀️.rs"]
    pub mod transform;
    #[path = "🎭️modes/✏️edit/🛠️tools/📌️pin/🦀️.rs"]
    pub mod pin;
    #[path = "🎭️modes/✏️edit/🛠️tools/🧩️add-part/🦀️.rs"]
    pub mod add_part;
    #[path = "🎭️modes/✏️edit/🛠️tools/🟫️add-stock/🦀️.rs"]
    pub mod add_stock;
    #[path = "🎭️modes/✏️edit/🛠️tools/📏️measure/🦀️.rs"]
    pub mod measure;
}
#[path = "."]
pub mod panels {
    #[path = "📌️panels/🗿️artifact/🦀️.rs"]
    pub mod artifact;
    #[path = "📌️panels/🔍️inspection/🦀️.rs"]
    pub mod inspection;
}
#[path = "🧮️operations/🦀️.rs"]
pub mod operations;
#[path = "🔁️exchange/🦀️.rs"]
pub mod exchange;
#[path = "🧾️command-enum/🦀️.rs"]
mod command_enum;
#[path = "🧭️dispatch/🦀️.rs"]
mod dispatch_commands;
#[path = "🚀️editor-assembly/🦀️.rs"]
mod editor_assembly;
#[path = "🪛️artifact-editor/🦀️.rs"]
mod artifact_editor;

pub use artifact_editor::{render_body, Nest2dEditor};
pub use command_enum::{nest2d_command_id, Nest2dEditorCommand, Nest2dRetainedCommandJobFactory, NEST_2D_ACTIONS, NEST_2D_RETAINED_OUTPUT_BYTES, NEST_2D_RETAINED_RAW_BYTES, NEST_2D_RETAINED_TOOL_IDS};
pub use dispatch_commands::{armed, dispatch, parse_orientation, refusal, select_effect, Outcome, Session};
pub use editor_assembly::create_nest2d_editor;
pub use crate::scene::NEST_2D_DIALECT;

use crate::scene;
use crate::{Nest2dMutation, Nest2dSnapshot};
use command_enum::Nest2dCommandWork;
use config::{ChangeCamera, ChangeSettings, Nest2dConfig, Nest2dConfigMutation};
use panels::artifact::DOMAIN;
use presence::{Nest2dPresence, Nest2dPresenceMutation};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactToolPublicationContract, ArtifactToolPublicationLane, EditorApp, Emit, EphemeralEmit, Fault, InteractiveJobClassification};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::{change_part::ChangePart, change_stock::ChangeStock, create_part::CreatePart, create_stock::CreateStock, delete_part::DeletePart, delete_stock::DeleteStock, replace_content::ReplaceContent};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::*;
use semio_ui_locale::{Locale, LocalizedLabel};
use transient::{Nest2dTransient, Nest2dTransientMutation, SetGesture};

/// 🗂️ The document schema id.
pub const NEST_2D_DOCUMENT_SCHEMA: &str = crate::NEST_2D_DOCUMENT_SCHEMA;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
