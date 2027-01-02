//! 🧵️ A typed stage of the 3D original operation wire.

use semio_os_kernel as store;
use semio_s_artifact_nest_3d_mut_any::Nest3dMutation;
use store::os_store::ArtifactOperationWire;

/// 🔌️ Installs this stage on the original operation wire.
pub fn wire(wire: ArtifactOperationWire<Nest3dMutation>) -> ArtifactOperationWire<Nest3dMutation> {
    wire.with_original_target(|operation| Some(operation)).with_original_receiving()
}
