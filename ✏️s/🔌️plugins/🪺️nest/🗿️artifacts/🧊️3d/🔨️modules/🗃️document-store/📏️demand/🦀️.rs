//! 🗃️ 3D document Store ownership boundary.

use semio_s_artifact_nest_3d_mut_any::{Nest3dMutation, Nest3dSnapshot};
use semio_plugin::__value::{RetirementDemand, ValueError};

/// 📏️ The source demand for cold document replay.
pub fn source_demands() -> Result<RetirementDemand, ValueError> {
    semio_plugin::cold_replay_document_store_owners_source_demands::<Nest3dSnapshot, Nest3dMutation>()
}
