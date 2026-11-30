//! 🪆️ The Semio Model pane exposes its original read and one native insert-element command.

use super::SEMIO_MODEL_DIALECT;
use crate::schema::{mutations::SemioModelMutation, snapshot::SemioModelSnapshot};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_plugin::app::{
    ChildEmitPreparation,
    child_editor::{registration::ChildEditorRegistration, source::ChildEditorCapability},
    child_read::{ChildReadCapability, ChildReadRegistration, command::OriginalChildEditorCommandAuthority},
};

pub static SEMIO_MODEL_CHILD_READ: ChildReadRegistration<SemioModelSnapshot> = ChildReadRegistration::new(ChildReadCapability {
    artifact_kind: SEMIO_MODEL_DIALECT.artifact_kind,
    standard: SEMIO_MODEL_DIALECT.standard.0,
    subset: SEMIO_MODEL_DIALECT.subset.0,
});

pub static SEMIO_MODEL_CHILD_INSERT_ELEMENT: ChildEditorRegistration<SemioModelSnapshot> = ChildEditorRegistration::new(ChildEditorCapability {
    artifact_kind: SEMIO_MODEL_DIALECT.artifact_kind,
    standard: SEMIO_MODEL_DIALECT.standard.0,
    subset: SEMIO_MODEL_DIALECT.subset.0,
    editor_id: "s.stdio.semio@v1/model#editor",
    command_id: "insertElement",
});

/// 🧱️ Admits the Model insertion with its own issued authority and exactly one native leaf.
pub fn admit_semio_model_insert_element(
    slot: &str,
    child: &str,
    mutation: &mut Option<SemioModelMutation>,
    authority: &mut Option<OriginalChildEditorCommandAuthority>,
    grant: RetainedCloneGrant,
) -> Result<Option<(ChildEmitPreparation, RetainedCloneProgress)>, ValueError> {
    let demand = ChildEmitPreparation::owned_qualified_birth_demand::<SemioModelMutation>(slot.len(), child.len())?;
    if !retained_clone_grant_admits(grant, demand) {
        return Ok(None);
    }
    if !matches!(mutation, Some(SemioModelMutation::InsertElement(_))) || authority.as_ref().and_then(OriginalChildEditorCommandAuthority::stamp)
        .is_none_or(|stamp| stamp.capability_identity() != &SEMIO_MODEL_CHILD_INSERT_ELEMENT.identity as *const _ as usize)
    {
        return Err(ValueError::invariant("Semio Model insertion requires its original command authority and insert-element leaf"));
    }
    ChildEmitPreparation::admit_owned_qualified::<SemioModelSnapshot, SemioModelMutation>(slot, child, mutation, authority, grant)
}

pub const SEMIO_MODEL_APPLY_MUTATIONS_COMMAND_ID: &str = "applyMutations";

/// 📨️ Original parent commands authorize their derived, unchanged native Model leaves (translate, rotate, scale, patch, remove, duplicate, derived results, import) through one qualified batch.
pub static SEMIO_MODEL_CHILD_APPLY_MUTATIONS: ChildEditorRegistration<SemioModelSnapshot> = ChildEditorRegistration::new(ChildEditorCapability {
    artifact_kind: SEMIO_MODEL_DIALECT.artifact_kind,
    standard: SEMIO_MODEL_DIALECT.standard.0,
    subset: SEMIO_MODEL_DIALECT.subset.0,
    editor_id: "s.stdio.semio@v1/model#editor",
    command_id: SEMIO_MODEL_APPLY_MUTATIONS_COMMAND_ID,
});

fn model_batch_authority_is_registered(authority: &Option<OriginalChildEditorCommandAuthority>) -> bool {
    authority.as_ref().and_then(OriginalChildEditorCommandAuthority::stamp)
        .is_some_and(|stamp| stamp.capability_identity() == &SEMIO_MODEL_CHILD_APPLY_MUTATIONS.identity as *const _ as usize)
}

/// 📐️ Quotes the canonical native Model batch before it transfers any original mutation owner.
pub fn semio_model_mutation_batch_demand(slot_bytes: usize, child_bytes: usize) -> Result<RetirementDemand, ValueError> {
    ChildEmitPreparation::owned_qualified_batch_birth_demand::<SemioModelMutation>(slot_bytes, child_bytes)
}

/// 🔐️ The defining editor accepts only its own issued batch capability with the unchanged original vector.
pub fn admit_semio_model_mutation_batch(
    slot: &str,
    child: &str,
    operations: &mut Option<Vec<SemioModelMutation>>,
    authority: &mut Option<OriginalChildEditorCommandAuthority>,
    grant: RetainedCloneGrant,
) -> Result<Option<(ChildEmitPreparation, RetainedCloneProgress)>, ValueError> {
    let demand = semio_model_mutation_batch_demand(slot.len(), child.len())?;
    if !retained_clone_grant_admits(grant, demand) {
        return Ok(None);
    }
    if !model_batch_authority_is_registered(authority) {
        return Err(ValueError::invariant("Semio Model batch requires its original registered native command authority"));
    }
    ChildEmitPreparation::admit_owned_batch_qualified::<SemioModelSnapshot, SemioModelMutation>(slot, child, operations, authority, grant)
}

/// 🪪️ Attaches the issued batch authority to one prebuilt owned Model edit of an existing member; a foreign capability or a started preparation refuses and stays in its caller's custody.
pub fn qualify_semio_model_prebuilt(preparation: &mut ChildEmitPreparation, authority: &mut Option<OriginalChildEditorCommandAuthority>, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if !model_batch_authority_is_registered(authority) {
        return Err(ValueError::invariant("Semio Model prebuilt edit requires its original registered native command authority"));
    }
    preparation.qualify_prebuilt::<SemioModelMutation>(authority, grant)
}
