//! ✏️ The editor of `s.nest.nest3d`: 3D layout, parts, containers and report windows, the artifact and inspection panels, the nesting tools, and every durable change as one event mutation per intent.

#![allow(clippy::result_large_err)]

pub use semio_s_artifact_nest_3d_config::editor::nest3d::config;
pub use semio_s_artifact_nest_3d_presence::editor::nest3d::presence;
pub use semio_s_artifact_nest_3d_transient::editor::nest3d::transient;

#[path = "🎭️modes/✏️edit/🦀️.rs"]
mod edit_mode;
pub mod modes {
    pub mod edit {
        pub use super::super::edit_mode::{definition, layout, NEST_3D_EDIT_MODE_ID};
        pub use super::super::tools;
        pub use super::super::windows;
    }
}
#[path = "🎭️modes/✏️edit/🪟️windows/🦀️.rs"]
pub mod windows;
#[path = "."]
pub mod tools {
    pub use semio_s_artifact_nest_3d_run::nest;
    #[path = "🎭️modes/✏️edit/🛠️tools/✋️transform/🦀️.rs"]
    pub mod transform;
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

pub use artifact_editor::{marks, measured_between, render_body, Nest3dEditor};
pub use command_enum::{nest3d_command_id, Nest3dEditorCommand, Nest3dRetainedCommandJobFactory, NEST_3D_ACTIONS, NEST_3D_RETAINED_OUTPUT_BYTES, NEST_3D_RETAINED_RAW_BYTES, NEST_3D_RETAINED_TOOL_IDS};
pub use dispatch_commands::{armed, dispatch, orbit_of, refusal, select_effect, Outcome, Session};
pub use editor_assembly::create_nest3d_editor;
pub use crate::scene::NEST_3D_DIALECT;

use crate::scene::paint::{Orbit, UNIT};
use crate::scene::{axis_angle, bodies};
use crate::schema::mutations::{change_container::ChangeContainer, change_part::ChangePart, create_container::CreateContainer, create_part::CreatePart, delete_container::DeleteContainer, delete_part::DeletePart};
use crate::schema::snapshot::{Balance, Container3d, ContainerShape3d, LoadingSide, Objective3d, Orientation3d, Part3d, Rules3d, Shape3d, NEST3D_DOCUMENT_SCHEMA};
use crate::{Nest3dMutation, Nest3dSnapshot};
use command_enum::Nest3dCommandWork;
use config::{ChangeCamera, ChangeSettings, ChangeView, Nest3dConfig, Nest3dConfigMutation};
use panels::artifact::DOMAIN;
use presence::{Nest3dPresence, Nest3dPresenceMutation};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactToolPublicationContract, ArtifactToolPublicationLane, EditorApp, Emit, EphemeralEmit, Fault, InteractiveJobClassification};
use semio_ui_locale::{Locale, LocalizedLabel};
use transient::{Nest3dTransient, Nest3dTransientMutation, SetGesture};

/// 🗂️ The document schema id.
pub const NEST_3D_DOCUMENT_SCHEMA: &str = NEST3D_DOCUMENT_SCHEMA;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
