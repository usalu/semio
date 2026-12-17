//! 🌉️ Generation2D retained document-load envelope and store.

use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use store::{os_store::store_schema::ArtifactEnvelope, ArtifactStore};

//#region 🔖️Store
pub type Generation2dEnvelope = ArtifactEnvelope<Generation2dSnapshot, Generation2dMutation>;
pub type Generation2dStore = ArtifactStore<Generation2dSnapshot, Generation2dMutation>;
//#endregion 🔖️Store

