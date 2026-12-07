//! 🎟️ Raster's native declaration installs its presence, members and concrete Window owners.
use crate::RasterPlayApp;
use semio_plugin::{ArtifactEditor,EditorApp,WindowConfigOwnerRegistry,WindowTransientOwnerRegistry,OriginalWindowOwnerRegistration,OriginalWindowTransientOwnerRegistration};
use semio_plugin::original_instance_registration::{OriginalNativeRegistration,OriginalInstanceDeclarations,OriginalWindowSequence,OriginalNoWindows};
use crate::modes::edit::windows::composite::config::{RasterCompositeWindowConfigOwner,RasterNavigatorWindowConfigOwner};
use crate::modes::edit::windows::composite::transient::RasterCompositeWindowTransientOwner;
/// 🧩️ Camera and viewport belong to their concrete windows; Composite gesture state is transient.
pub struct RasterInstanceDeclarations;
impl OriginalInstanceDeclarations<EditorApp<RasterPlayApp>> for RasterInstanceDeclarations{
 type Ephemeral=crate::app::original_ephemeral::RasterEphemeralDeclaration;
 type ConfigWindows=OriginalWindowSequence<OriginalWindowOwnerRegistration<RasterCompositeWindowConfigOwner>,OriginalWindowSequence<OriginalWindowOwnerRegistration<RasterNavigatorWindowConfigOwner>,OriginalNoWindows<WindowConfigOwnerRegistry>>>;
 type TransientWindows=OriginalWindowSequence<OriginalWindowTransientOwnerRegistration<RasterCompositeWindowTransientOwner>,OriginalNoWindows<WindowTransientOwnerRegistry>>;
}
/// 🌱️ The native builder selects this original registrar with its unchanged mounted owner policy.
pub type RasterNativeRegistration=OriginalNativeRegistration<EditorApp<RasterPlayApp>,<RasterPlayApp as ArtifactEditor>::Members,RasterInstanceDeclarations>;
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
