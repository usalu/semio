//! 📂️ Issues the BRep picker through the invoking Block operation.

use semio_plugin::{ArtifactApp, Emit, RequestId, __job::{OriginalTurnFailure, StepContext}};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWorkStep};

/// 🪪 Admits a picker against the exact artifact operation before opening the native file chooser.
pub fn issue_brep_picker<A: ArtifactApp>(
    input: &ArtifactCommandInputs<'_, A>, request_id: RequestId, maximum_bytes: usize, cx: &mut StepContext<'_>,
) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
    use semio_plugin::original_media::{OriginalMediaLoan, issue::issue_file_picker};
    let operation = input.operation;
    let loan = OriginalMediaLoan { operation_id: operation.operation_id, generation: operation.generation, instance_id: operation.app_instance_id, document_id: &operation.parent_document_id, base_revision: &operation.canonical_base_revision };
    let Some(effect) = issue_file_picker(loan, [0; 8], request_id, ".sbrep", maximum_bytes, cx)? else {
        return Ok(ArtifactCommandWorkStep::Pending { stage: "brep-picker-admission", preview: b"" });
    };
    Ok(ArtifactCommandWorkStep::Complete(Emit::effect(effect)))
}
