//! 🪆️ The Semio Brep owner exposes its original read and one native mutation-batch command.

use super::SEMIO_BREP_DIALECT;
use crate::schema::{mutations::SemioBrepMutation, snapshot::SemioBrepSnapshot};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_plugin::app::{
    ChildEmitPreparation,
    child_editor::{registration::ChildEditorRegistration, source::ChildEditorCapability},
    child_read::{ChildReadCapability, ChildReadRegistration, command::OriginalChildEditorCommandAuthority},
};

pub const SEMIO_BREP_APPLY_MUTATIONS_COMMAND_ID: &str = "applyMutations";

pub static SEMIO_BREP_CHILD_READ: ChildReadRegistration<SemioBrepSnapshot> = ChildReadRegistration::new(ChildReadCapability {
    artifact_kind: SEMIO_BREP_DIALECT.artifact_kind,
    standard: SEMIO_BREP_DIALECT.standard.0,
    subset: SEMIO_BREP_DIALECT.subset.0,
});

/// 📨️ Original parent commands authorize their derived, unchanged native Brep leaves through one qualified batch.
pub static SEMIO_BREP_CHILD_APPLY_MUTATIONS: ChildEditorRegistration<SemioBrepSnapshot> = ChildEditorRegistration::new(ChildEditorCapability {
    artifact_kind: SEMIO_BREP_DIALECT.artifact_kind,
    standard: SEMIO_BREP_DIALECT.standard.0,
    subset: SEMIO_BREP_DIALECT.subset.0,
    editor_id: "s.stdio.semio@v1/brep#editor",
    command_id: SEMIO_BREP_APPLY_MUTATIONS_COMMAND_ID,
});

fn brep_batch_authority_is_registered(authority: &Option<OriginalChildEditorCommandAuthority>) -> bool {
    authority.as_ref().and_then(OriginalChildEditorCommandAuthority::stamp)
        .is_some_and(|stamp| stamp.capability_identity() == &SEMIO_BREP_CHILD_APPLY_MUTATIONS.identity as *const _ as usize)
}

/// 📐️ Quotes the canonical native Brep batch before it transfers any original mutation owner.
pub fn semio_brep_mutation_batch_demand(slot_bytes: usize, child_bytes: usize) -> Result<RetirementDemand, ValueError> {
    ChildEmitPreparation::owned_qualified_batch_birth_demand::<SemioBrepMutation>(slot_bytes, child_bytes)
}

/// 🔐️ The defining editor accepts only its own issued batch capability with the unchanged original vector.
pub fn admit_semio_brep_mutation_batch(
    slot: &str,
    child: &str,
    operations: &mut Option<Vec<SemioBrepMutation>>,
    authority: &mut Option<OriginalChildEditorCommandAuthority>,
    grant: RetainedCloneGrant,
) -> Result<Option<(ChildEmitPreparation, RetainedCloneProgress)>, ValueError> {
    let demand = semio_brep_mutation_batch_demand(slot.len(), child.len())?;
    if !retained_clone_grant_admits(grant, demand) {
        return Ok(None);
    }
    if !brep_batch_authority_is_registered(authority) {
        return Err(ValueError::invariant("Semio Brep batch requires its original registered native command authority"));
    }
    ChildEmitPreparation::admit_owned_batch_qualified::<SemioBrepSnapshot, SemioBrepMutation>(slot, child, operations, authority, grant)
}

/// 🪪️ Attaches the issued batch authority to one prebuilt owned Brep edit of an existing member; a foreign capability or a started preparation refuses and stays in its caller's custody.
pub fn qualify_semio_brep_prebuilt(preparation: &mut ChildEmitPreparation, authority: &mut Option<OriginalChildEditorCommandAuthority>, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if !brep_batch_authority_is_registered(authority) {
        return Err(ValueError::invariant("Semio Brep prebuilt edit requires its original registered native command authority"));
    }
    preparation.qualify_prebuilt::<SemioBrepMutation>(authority, grant)
}
