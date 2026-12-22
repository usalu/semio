//! 👁️ The placement preview of one picked workshop capability: the verdict, the rule outcomes and the duration the editor shows for the picked item, optionally at a position on the stock.

use pack::snapshot::ArtifactPack;
use semio_framework_pack_json::JsonMemberPolicy;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactDocumentPayload, ArtifactInferenceExecution, ArtifactInferenceExecutionError, ArtifactInferenceExecutionRequest, ArtifactInferenceExecutionStep, ArtifactInferencePayloadContract, ArtifactInferenceService, ArtifactInferenceServiceMetadata};
use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;

/// 🪪️ The inference id.
pub const PROCESS3D_PREVIEW_INFERENCE_ID: &str = "s.process.process3d.preview";

/// 📥️ The bound artifact, the picked capability and, when it is being placed, its world position.
#[derive(Clone, Debug, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Process3dPreviewRequest {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<ArtifactDocumentPayload>,
    pub machine_id: String,
    pub capability_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f64; 3]>,
}

/// ☑️ One evaluated capability rule or parameter range.
#[derive(Clone, Debug, PartialEq, ToValue)]
#[value(rename_all = "camelCase")]
pub struct PreviewOutcome {
    pub rule_id: String,
    pub severity: RuleSeverity,
    pub passed: bool,
    pub has_comparison: bool,
    pub actual: f64,
    pub required: f64,
    pub comparison: Comparison,
    pub unit: ParameterUnit,
    pub message: CatalogText,
}

/// 👁️ The verdict of the picked capability against the stock: `ok`, `warning` or `blocked`.
#[derive(Clone, Debug, PartialEq, ToValue)]
#[value(rename_all = "camelCase")]
pub struct Process3dPreview {
    pub machine_id: String,
    pub capability_id: String,
    pub state: String,
    pub outcomes: Vec<PreviewOutcome>,
    pub duration_seconds: f64,
}

/// 👁️ Assesses the picked capability of `snapshot`, at `position` when one is given.
pub fn process3d_preview(snapshot: &Process3dSnapshot, machine_id: &str, capability_id: &str, position: Option<[f64; 3]>) -> Option<Process3dPreview> {
    let (_, capability) = crate::find_capability(&snapshot.workshop, machine_id, capability_id)?;
    let context = crate::validation_context_for_stock(&snapshot.stock_payload).map(|context| match position {
        Some(position) => context.with_world_placement(&snapshot.stock_pose, position),
        None => context,
    });
    let mut outcomes = context.map(|context| crate::evaluate_capability(capability, &context)).unwrap_or_default();
    outcomes.extend(crate::parameter_range_outcomes(capability));
    let state = if crate::blocks(&outcomes) {
        "blocked"
    } else if outcomes.iter().any(|outcome| !outcome.passed) {
        "warning"
    } else {
        "ok"
    };
    let measure = crate::measure_for_capability(capability, None);
    Some(Process3dPreview {
        machine_id: machine_id.to_string(),
        capability_id: capability_id.to_string(),
        state: state.to_string(),
        outcomes: outcomes.into_iter().map(|o| PreviewOutcome { rule_id: o.rule_id, severity: o.severity, passed: o.passed, has_comparison: o.has_comparison, actual: o.actual, required: o.required, comparison: o.comparison, unit: o.unit, message: o.message }).collect(),
        duration_seconds: crate::estimate_duration_seconds(capability, &measure),
    })
}

/// 🙅️ A terminal execution refusal.
fn refusal(code: &'static str, message: impl Into<String>) -> ArtifactInferenceExecutionError {
    ArtifactInferenceExecutionError::new(code, message)
}

fn infer_preview(request: &ArtifactInferenceExecutionRequest<'_>, cx: &mut semio_plugin::ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
    if request.cancelled || cx.is_cancelled() {
        return Err(refusal("artifact-inference.cancelled", "the preview was cancelled"));
    }
    if request.budgets.work_units == 0 || request.canonical_payload.len() as u64 > request.budgets.allocation_bytes {
        return Err(refusal("artifact-inference.budget", "the preview exceeds its execution budget"));
    }
    let text = std::str::from_utf8(request.canonical_payload).map_err(|error| refusal("process3d.preview.request", error.to_string()))?;
    let parsed: Process3dPreviewRequest = semio_framework_pack_json::from_json_str(text, JsonMemberPolicy::Reject).map_err(|error| refusal("process3d.preview.request", error.to_string()))?;
    let document = parsed.document.ok_or_else(|| refusal("process3d.preview.request", "name the artifact so `document` is bound"))?;
    let (pack, _) = document.pair().map_err(|error| refusal("process3d.preview.request", error))?;
    let snapshot = <Process3dSnapshot as ArtifactPack>::decode_pack(&pack).map_err(|error| refusal("process3d.preview.document", format!("{error:?}")))?;
    semio_plugin::require_inference_children(&snapshot, &semio_plugin::RequestChildren(request.dependencies))?;
    let preview = process3d_preview(&snapshot, &parsed.machine_id, &parsed.capability_id, parsed.position)
        .ok_or_else(|| refusal("process3d.preview.capability", format!("the workshop has no capability {}/{}", parsed.machine_id, parsed.capability_id)))?;
    Ok(ArtifactInferenceExecution {
        retirement_progress: Default::default(),
        canonical_payload: Some(semio_framework_pack_json::to_json_string(&preview).into_bytes()),
        diagnostics: Vec::new(),
        validity: "valid".into(),
        quality: "exact".into(),
        complete: true,
        actual_cache_mode: request.requested_cache_mode.clone(),
    }
    .into_step(true))
}

fn no_retained_demands(_request: &ArtifactInferenceExecutionRequest<'_>, _copy: usize) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand::default())
}

/// 📜️ The published request and result of the preview.
pub const PROCESS3D_PREVIEW_INFERENCE_CONTRACT: ArtifactInferencePayloadContract = ArtifactInferencePayloadContract {
    payload_schema_id: "s.process.process3d.preview.request",
    input_schema: include_str!("📥️request.json"),
    output_schema: include_str!("📤️result.json"),
    progress_unit: "step",
    artifact_binding: Some(semio_plugin::ArtifactInferenceDocumentBinding { field: "document", encoding: semio_framework::INFERENCE_ARTIFACT_PACK_BASE64, required: true }),
    commit: None,
};

/// 🛣️ The preview service of the process3d artifact.
pub fn process3d_preview_inference_service() -> ArtifactInferenceService {
    ArtifactInferenceService::new(
        ArtifactInferenceServiceMetadata {
            owner: "process",
            artifact_kind: "s.process.process3d",
            artifact_schema: "s.process.process3d",
            artifact_schema_version: 1,
            inference_schema: PROCESS3D_PREVIEW_INFERENCE_ID,
            inference_schema_version: 1,
            algorithm_version: 1,
            policy_version: 1,
            payload: Some(PROCESS3D_PREVIEW_INFERENCE_CONTRACT),
        },
        infer_preview,
        no_retained_demands,
    )
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
