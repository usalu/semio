//! 🏪️ Shared document Store owners for the Nest2D editor and viewer.

use crate::{Nest2dMutation, Nest2dSnapshot};
use semio_plugin::__value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress}, RetirementDemand, ValueError};
use store::os_store::document_store_owners::{DocumentStoreOwners, DocumentStoreOwnersAdmissionError};

/// 📏️ Quotes the original document Store owner source.
pub fn owners_source_demands() -> Result<RetirementDemand, ValueError> {
    semio_plugin::cold_replay_document_store_owners_source_demands::<Nest2dSnapshot, Nest2dMutation>()
}

/// 🏗️ Builds the document Store owners with their original edit-message wire.
pub fn build_owners(grant: RetainedCloneGrant) -> Option<Result<(DocumentStoreOwners<Nest2dSnapshot, Nest2dMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Nest2dSnapshot, Nest2dMutation>>> {
    Some(semio_plugin::cold_replay_document_store_owners::<Nest2dSnapshot, Nest2dMutation>(grant).map(|(mut owners, progress)| {
        owners.operation_wire = store::os_store::original_edit::with_original_edit_message(
            owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving(),
        );
        (owners, progress)
    }))
}

/// ♻️ Builds the bounded document Store disposer.
pub fn build_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Nest2dSnapshot, Nest2dMutation>>>> {
    Some(semio_plugin::bounded_document_store_disposer::<Nest2dSnapshot, Nest2dMutation>())
}
