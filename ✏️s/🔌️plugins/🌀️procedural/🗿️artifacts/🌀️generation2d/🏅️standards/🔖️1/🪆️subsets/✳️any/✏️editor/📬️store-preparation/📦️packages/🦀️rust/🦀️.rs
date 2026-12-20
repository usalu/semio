//! 📬️ Generation2d editor store preparation crate: the artifact and config one-item publication factories.
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_procedural_2d_editor_config::{Generation2dConfig, Generation2dConfigMutation, SetSelectedGenerationSetting, SetShowModeSetting};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;

#[path = "../../🦀️.rs"]
mod store_preparation;
pub use store_preparation::{Generation2dArtifactStorePreparationFactory, Generation2dConfigPreparationFactory};
