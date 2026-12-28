//! 🗂️ Issues the bounded browser-negotiated original model picker.

use crate::{Block3dPlayApp, mesh_import::PICKER_TARGET};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};
use semio_plugin::{EditorApp, Emit, retained_command::{ArtifactCommandInputs, ArtifactCommandWorkStep}};
use semio_plugin::original_media::{issue::issue_args, OriginalMediaLoan, RawMediaIntent, RAW_MEDIA_BYTES, ORIGINAL_MEDIA_COMMAND_KIND};

pub(super) const TRANSPORT: &str = "retained-mesh-original-v1";

pub(super) fn transport_allowed(transport: Option<&str>) -> bool { transport == Some(TRANSPORT) }

pub(super) fn issue(input: &ArtifactCommandInputs<'_, EditorApp<Block3dPlayApp>>, transport: Option<&str>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block3dPlayApp>>, OriginalTurnFailure> {
    if !transport_allowed(transport) { return Err(ValueError::invariant("stored mesh picker transport was not negotiated").into()); }
    let operation = input.operation;
    let loan = OriginalMediaLoan { operation_id: operation.operation_id, generation: operation.generation, instance_id: operation.app_instance_id, document_id: &operation.parent_document_id, base_revision: &operation.canonical_base_revision };
    let charge = RetainedCloneProgress { copied_items: 4, copied_bytes: 8192, retained_capacity_bytes: 4096, ..Default::default() };
    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < RawMediaIntent::ISSUE_WORK + 5 || cx.retained_grant().maximum_depth < 2 || !charge.fits(cx.retained_grant()) { return Ok(ArtifactCommandWorkStep::Pending { stage: "mesh-picker-admission", preview: b"" }); }
    let mut original = None;
    if !RawMediaIntent::issue(loan, PICKER_TARGET, ORIGINAL_MEDIA_COMMAND_KIND, RAW_MEDIA_BYTES, &mut original, cx)? { return Ok(ArtifactCommandWorkStep::Pending { stage: "mesh-picker-admission", preview: b"" }); }
    let Some(args) = issue_args(original.as_ref().expect("admitted mesh picker has a typed intent"), cx)? else { return Ok(ArtifactCommandWorkStep::Pending { stage: "mesh-picker-admission", preview: b"" }); };
    let accept = ".glb,.gltf,.obj,.stl,.ply".to_owned();
    let import_action = "importMesh".to_owned();
    let lexical = accept.capacity() + import_action.capacity();
    let emit = Emit::effect(semio_framework::kernel::Effect::RequestFileOpen { req: semio_plugin::RequestId(1312), accept, read_as: None, import_action, multiple: false, args: Some(args), max_file_bytes: Some(RAW_MEDIA_BYTES as _) });
    let bytes = lexical + emit.effects.capacity() * std::mem::size_of::<semio_framework::kernel::Effect>();
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(ArtifactCommandWorkStep::Complete(emit))
}
