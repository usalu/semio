//! 🗃️ Shared document-store ownership for Nest3D surfaces.

use crate::{Nest3dMutation, Nest3dSnapshot};
use semio_os_kernel as store;
use semio_plugin::__value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress}, RetirementDemand, ValueError};
use store::os_store::document_store_owners::{DocumentStoreOwners, DocumentStoreOwnersAdmissionError};

/// 📏️ The source demand for cold document replay.
pub fn source_demands() -> Result<RetirementDemand, ValueError> {
    semio_plugin::cold_replay_document_store_owners_source_demands::<Nest3dSnapshot, Nest3dMutation>()
}

/// 🏗️ The cold replay owners and their original-edit wire.
pub fn owners(grant: RetainedCloneGrant) -> Option<Result<(DocumentStoreOwners<Nest3dSnapshot, Nest3dMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Nest3dSnapshot, Nest3dMutation>>> {
    Some(semio_plugin::cold_replay_document_store_owners::<Nest3dSnapshot, Nest3dMutation>(grant).map(|(mut owners, progress)| {
        owners.operation_wire = store::os_store::original_edit::with_original_edit_message(owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving());
        (owners, progress)
    }))
}

/// 🧹️ The bounded document-store disposer.
pub fn disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Nest3dSnapshot, Nest3dMutation>>>> {
    Some(semio_plugin::bounded_document_store_disposer::<Nest3dSnapshot, Nest3dMutation>())
}
