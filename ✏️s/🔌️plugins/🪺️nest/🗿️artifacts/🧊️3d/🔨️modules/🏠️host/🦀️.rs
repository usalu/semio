//! 🏠️ The host service of `s.nest.nest3d.solve`: a retained inference job stepping [`solve::Nest3dSolve`] one
//! work unit at a time, publishing the best layout and a checkpoint while it runs.

#[path = "🧮️solve/🦀️.rs"]
pub mod solve;

use pack::snapshot::ArtifactPack;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, OriginalTurnFailure, RetainedCloneProgress, StepContext};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::Nest3dSnapshot;
use solve::{Nest3dSolve, Nest3dSolveResult};

/// 🪪️ The inference id.
pub const NEST3D_INFERENCE_TOOL_ID: &str = "s.nest.nest3d.solve";
/// 🪪️ The request schema id.
pub const NEST3D_INFERENCE_PAYLOAD_SCHEMA: &str = "s.nest.nest3d.inference.request.v1";
/// 📏️ Largest partial or final result in bytes; rows beyond it are left out of a partial result.
pub const NEST3D_PARTIAL_MAXIMUM_BYTES: usize = 1 << 19;

const UNITS_PER_TURN: u32 = 16;
const TURNS_PER_CHECKPOINT: u32 = 64;

/// 📜️ What a client sends.
pub const NEST3D_INFERENCE_REQUEST_SCHEMA: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://json.schemas.assets.semio-tech.com/s/nest/nest3d/1/any/inference.request.json",
  "title": "Nest3dInferenceRequest",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "seed": { "type": "integer", "minimum": 0, "description": "Replaces the artifact's own seed; the same seed over the same artifact gives the same result." },
    "checkpoint": { "type": "array", "description": "A previous run's checkpoint bytes, to resume instead of restart.", "items": { "type": "integer", "minimum": 0, "maximum": 255 } }
  }
}"#;

/// 📜️ The published contract.
pub const NEST3D_INFERENCE_CONTRACT: semio_plugin::ArtifactInferencePayloadContract = semio_plugin::ArtifactInferencePayloadContract {
    payload_schema_id: NEST3D_INFERENCE_PAYLOAD_SCHEMA,
    input_schema: NEST3D_INFERENCE_REQUEST_SCHEMA,
    output_schema: include_str!("🧬️schema/🔣️.json"),
    progress_unit: "copies",
    artifact_binding: Some(semio_plugin::ArtifactInferenceDocumentBinding { field: "", encoding: semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, required: true }),
    commit: None,
};

/// 🧭️ The roster identity of the inference.
pub const fn nest3d_inference_metadata() -> semio_plugin::ArtifactInferenceServiceMetadata {
    semio_plugin::ArtifactInferenceServiceMetadata {
        owner: "nest",
        artifact_kind: "s.nest.nest3d",
        artifact_schema: "s.nest.nest3d",
        artifact_schema_version: 1,
        inference_schema: NEST3D_INFERENCE_TOOL_ID,
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        payload: Some(NEST3D_INFERENCE_CONTRACT),
    }
}

/// 🛣️ The production service of `s.nest.nest3d.solve`.
pub fn nest3d_inference_service() -> semio_plugin::ArtifactInferenceService {
    semio_plugin::retained_job_inference_service::<Nest3dInferenceJob>(nest3d_inference_metadata())
}

/// 📦️ A result within the byte limit, rows dropped from the end until it fits.
fn encoded(mut result: Nest3dSolveResult) -> Vec<u8> {
    loop {
        let bytes = semio_framework_pack_json::to_json_string(&result).into_bytes();
        if bytes.len() <= NEST3D_PARTIAL_MAXIMUM_BYTES || result.placements.is_empty() {
            return bytes;
        }
        let keep = result.placements.len() / 2;
        result.placements.truncate(keep);
    }
}

/// 🧵️ The retained inference job.
pub struct Nest3dInferenceJob {
    solve: Option<Nest3dSolve>,
    turns: u32,
    closing: bool,
}

impl Nest3dInferenceJob {
    fn work(&mut self, cx: &mut StepContext<'_>) -> bool {
        let Some(solve) = self.solve.as_mut() else { return true };
        let mut units = 0;
        self.turns += 1;
        solve.step(&mut || {
            units += 1;
            cx.consume_fuel(1);
            units >= UNITS_PER_TURN || cx.fuel_exhausted() || cx.deadline_exceeded()
        })
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Ok(JobOutcomeBorrow::admit_cancelled(cx)?);
        }
        if self.work(cx) {
            Ok(JobOutcomeBorrow::admit_complete(cx, None, None)?)
        } else {
            Ok(JobOutcomeBorrow::admit_yield(cx)?)
        }
    }
}

impl InteractiveJob for Nest3dInferenceJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, semio_framework_value::ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => descriptor.yielded(),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        semio_framework_job::close_original_nested_step(cx, |_, grant| {
            self.closing = true;
            if grant.maximum_items == 0 || grant.maximum_depth == 0 {
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
            }
            self.solve = None;
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() })
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(0)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(0)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(0)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(usize::from(self.solve.is_some()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.solve.is_none()
    }
}

impl semio_plugin::RetainedInferenceJob for Nest3dInferenceJob {
    fn admit(_operation: Operation, document_pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> Result<Self, String> {
        let mut document = <Nest3dSnapshot as ArtifactPack>::decode_pack(document_pack).map_err(|error| format!("nest3d-document:{error:?}"))?;
        if let Some(seed) = request.seed {
            document.rules.seed = seed;
        }
        Ok(Self { solve: Some(Nest3dSolve::new(&document, request.checkpoint.as_deref())?), turns: 0, closing: false })
    }

    fn turn(&mut self, cx: &mut semio_plugin::ArtifactInferenceStepContext<'_>) -> Result<semio_plugin::InferenceJobTurn, OriginalTurnFailure> {
        let done = self.work(cx);
        let Some(solve) = self.solve.as_ref() else { return Ok(semio_plugin::InferenceJobTurn::Refused) };
        Ok(if done {
            semio_plugin::InferenceJobTurn::Complete(encoded(solve.result()))
        } else if self.turns % TURNS_PER_CHECKPOINT == 0 {
            semio_plugin::InferenceJobTurn::Checkpoint(solve.encode())
        } else {
            semio_plugin::InferenceJobTurn::Working
        })
    }

    fn cells(&self) -> (usize, usize) {
        self.solve.as_ref().map_or((0, 0), Nest3dSolve::progress)
    }

    fn partial(&self) -> Option<Vec<u8>> {
        self.solve.as_ref().map(|solve| encoded(solve.result()))
    }
}
