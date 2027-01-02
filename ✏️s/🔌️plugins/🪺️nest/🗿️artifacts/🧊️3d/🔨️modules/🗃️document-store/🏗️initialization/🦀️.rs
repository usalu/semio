//! 🗃️ 3D document Store ownership boundary.

use semio_s_artifact_nest_3d_mut_any::{Nest3dMutation, Nest3dSnapshot};
use semio_os_kernel as store;
use semio_plugin::__value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use store::os_store::document_store_owners::{DocumentStoreOwners, DocumentStoreOwnersAdmissionError};

/// 🏗️ The cold replay owners and their original-edit wire.
pub fn owners(grant: RetainedCloneGrant) -> Option<Result<(DocumentStoreOwners<Nest3dSnapshot, Nest3dMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Nest3dSnapshot, Nest3dMutation>>> {
    Some(semio_s_artifact_nest_3d_document_cold_replay::owners(grant).map(|(mut owners, progress)| {
        owners.operation_wire = semio_s_artifact_nest_3d_document_message::wire(semio_s_artifact_nest_3d_document_receiving::wire(owners.operation_wire));
        (owners, progress)
    }))
}
