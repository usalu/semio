//! 🎟️ The committed child result stays attached to its original typed operation until receipt.

use super::{ArtifactApp, MountedTypedCommandFullOperation};

impl<A: ArtifactApp> MountedTypedCommandFullOperation<A> {
    /// 📭️ Reports whether the child result still belongs to the mounted receiving lane.
    pub(super) fn child_receipt_pending(&self) -> bool {
        self.owned_child_committed && self.owned_child_result_pending
    }
}
