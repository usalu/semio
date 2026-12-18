//! 📬️ Process3d editor store preparation crate: retained byte measures, grants and the one-item factories.
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetCamera, Process3dConfigSetContributions, Process3dConfigSetCursor, Process3dConfigSetEngagementInput, Process3dConfigSetSun, Process3dConfigSetUtilityRequest};
use semio_s_artifact_process_process3d_kit::PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;

#[path = "../../🦀️.rs"]
mod store_preparation;
pub use store_preparation::*;
