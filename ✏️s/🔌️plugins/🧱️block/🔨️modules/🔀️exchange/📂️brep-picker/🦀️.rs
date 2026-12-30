//! 📂️ Issues the BRep picker through the invoking Block operation.

use semio_plugin::{ArtifactApp, Emit, Fault, RequestId, __job::{OriginalTurnFailure, StepContext}, __value::RetainedCloneProgress};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWorkStep};

/// 🪪 Admits a picker against the exact artifact operation before opening the native file chooser.
pub fn issue_brep_picker<A: ArtifactApp>(
    input: &ArtifactCommandInputs<'_, A>, request_id: RequestId, maximum_bytes: usize, cx: &mut StepContext<'_>,
) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
    use semio_plugin::original_media::{issue::issue_args, OriginalMediaLoan, RawMediaIntent, ORIGINAL_MEDIA_COMMAND_KIND};
    let wire_limit = u32::try_from(maximum_bytes).map_err(|_| Fault::from("brep-picker-extent"))?;
    let operation = input.operation;
    let loan = OriginalMediaLoan { operation_id: operation.operation_id, generation: operation.generation, instance_id: operation.app_instance_id, document_id: &operation.parent_document_id, base_revision: &operation.canonical_base_revision };
    let charge = RetainedCloneProgress { copied_items: 4, copied_bytes: 8192, retained_capacity_bytes: 4096, ..Default::default() };
    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < RawMediaIntent::ISSUE_WORK + 5 || cx.retained_grant().maximum_depth < 2 || !charge.fits(cx.retained_grant()) { return Ok(ArtifactCommandWorkStep::Pending { stage: "brep-picker-admission", preview: b"" }); }
    let mut original = None;
    if !RawMediaIntent::issue(loan, [0; 8], ORIGINAL_MEDIA_COMMAND_KIND, maximum_bytes, &mut original, cx)? { return Ok(ArtifactCommandWorkStep::Pending { stage: "brep-picker-admission", preview: b"" }); }
    let Some(args) = issue_args(original.as_ref().ok_or_else(|| Fault::from("brep-picker-intent-missing"))?, cx)? else { return Ok(ArtifactCommandWorkStep::Pending { stage: "brep-picker-admission", preview: b"" }); };
    let accept = ".sbrep".to_owned();
    let import_action = "import-media".to_owned();
    let lexical = accept.capacity() + import_action.capacity();
    let emit = Emit::effect(semio_framework::kernel::Effect::RequestFileOpen { req: request_id, accept, read_as: None, import_action, multiple: false, args: Some(args), max_file_bytes: Some(wire_limit) });
    let bytes = lexical + emit.effects.capacity() * std::mem::size_of::<semio_framework::kernel::Effect>();
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(ArtifactCommandWorkStep::Complete(emit))
}
