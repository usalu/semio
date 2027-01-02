//! 🌦️ Portable weather publication through the real Energy editor and shared Store.
extern crate semio_os_kernel as store;
extern crate semio_s_artifact_energy_model_editor_commands as editor_commands;
use semio_plugin::PluginApp as _;
use semio_s_artifact_energy_model_editor::{EnergyModelEditor, create_energy_model_editor, examples};

#[path = "../🪟️mounted-editor/🦀️.rs"]
mod mounted_editor;
use mounted_editor::{EnergyEditorApp, close, dispatchable_app};

include!("../🔬️unit/🌧️capture-epw-laws/🦀️.rs");
