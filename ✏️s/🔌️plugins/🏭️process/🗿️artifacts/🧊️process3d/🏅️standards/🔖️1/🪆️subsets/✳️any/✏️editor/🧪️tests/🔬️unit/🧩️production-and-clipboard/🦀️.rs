//! 🧪️ Process editor production-envelope and clipboard integration laws.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_framework::DslValue;
use semio_os_kernel::snapshot::ArtifactPack;
use semio_plugin::{ArtifactEditor, PluginApp};
use semio_s_artifact_process_process3d_commands::step;
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetCursor};
use semio_s_artifact_process_process3d_editor::Process3dPlayApp;
use semio_s_artifact_process_process3d_harness as context;
use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, Process3dSnapshot, ProcessMeasure, ProcessStep, WorkshopMachine};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;

#[path = "../🏭️production-envelope/🦀️.rs"]
mod production_envelope;

#[path = "../📋️clipboard/🦀️.rs"]
mod clipboard_laws;
