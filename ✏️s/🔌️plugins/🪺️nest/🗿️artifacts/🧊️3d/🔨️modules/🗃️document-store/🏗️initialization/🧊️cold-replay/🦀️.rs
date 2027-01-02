//! 🧊️ Cold replay owners for a 3D nesting document.

use semio_s_artifact_nest_3d_mut_any::{Nest3dMutation, Nest3dSnapshot};
use semio_os_kernel as store;
use semio_plugin::__value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use store::os_store::document_store_owners::{DocumentStoreOwners, DocumentStoreOwnersAdmissionError};

/// 🏗️ Admits the bounded replay owners without changing their operation wire.
pub fn owners(grant: RetainedCloneGrant) -> Result<(DocumentStoreOwners<Nest3dSnapshot, Nest3dMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Nest3dSnapshot, Nest3dMutation>> {
    semio_plugin::cold_replay_document_store_owners::<Nest3dSnapshot, Nest3dMutation>(grant)
}
