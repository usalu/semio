//! 🌱️ The Energy surface declares native retained sources for every persisted lane.
impl semio_plugin::OriginalArtifactEditorBirth for super::EnergyModelEditor {
 type DocumentGenesis=semio_s_artifact_energy_model_initialization::EnergyModelGenesis;
 type ConfigGenesis=semio_s_artifact_energy_model_editor_config::original_genesis::EnergyConfigGenesis;
 type DraftGenesis=semio_plugin::NoDraftGenesisOwner;
}

use semio_plugin::original_instance_registration::{OriginalInstanceDeclarations,OriginalNativeRegistration,OriginalNoWindows,OriginalWindowSequence};
use semio_plugin::{EditorApp,OriginalWindowOwnerRegistration,OriginalWindowTransientOwnerRegistration,WindowConfigOwnerRegistry,WindowTransientOwnerRegistry};
use super::editor_edit::windows;

/// 🪟️ The 3d and the results window keep settings; the 3d window also keeps the open gesture.
pub struct EnergyModelInstanceDeclarations;
impl OriginalInstanceDeclarations<EditorApp<super::EnergyModelEditor>> for EnergyModelInstanceDeclarations {
 type Ephemeral=semio_plugin::original_ephemeral::OriginalEmptyEphemeralDeclaration;
 type ConfigWindows=OriginalWindowSequence<OriginalWindowOwnerRegistration<windows::model::config::EnergyModelWindowConfigOwner>,OriginalWindowSequence<OriginalWindowOwnerRegistration<windows::results::config::EnergyResultsWindowConfigOwner>,OriginalNoWindows<WindowConfigOwnerRegistry>>>;
 type TransientWindows=OriginalWindowSequence<OriginalWindowTransientOwnerRegistration<windows::model::transient::EnergyModelWindowTransientOwner>,OriginalNoWindows<WindowTransientOwnerRegistry>>;
}

/// 🎟️ Native surface registration retains its actual declared tools and every declared window authority.
pub type EnergyModelNativeRegistration=OriginalNativeRegistration<EditorApp<super::EnergyModelEditor>,semio_s_artifact_stdio_semio::SemioMembers,EnergyModelInstanceDeclarations>;
