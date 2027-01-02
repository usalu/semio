//! 🗃️ 3D document Store ownership boundary.

use semio_s_artifact_nest_3d_mut_any::{Nest3dMutation, Nest3dSnapshot};
use semio_os_kernel as store;

/// 🧹️ The bounded document-store disposer.
pub fn disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Nest3dSnapshot, Nest3dMutation>>>> {
    Some(semio_plugin::bounded_document_store_disposer::<Nest3dSnapshot, Nest3dMutation>())
}
