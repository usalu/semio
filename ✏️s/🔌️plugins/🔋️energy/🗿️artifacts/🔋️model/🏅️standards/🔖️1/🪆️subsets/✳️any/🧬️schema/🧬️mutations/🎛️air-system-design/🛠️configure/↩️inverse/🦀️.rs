//! ↩️ Cold central-air inverse that preserves the previous row and its rank.

use super::ConfigureAirSystem;
use crate::snapshot::reference::EnergyModelSnapshot;

impl ConfigureAirSystem {
    /// 🪃️ Returns the inverse operation for an applied central-air change.
    pub fn reference_inverse(&self, base: &EnergyModelSnapshot) -> Option<Self> {
        self.prepare(&base.model).ok().flatten().map(|change| change.inverse)
    }
}
