//! 🧵️ The executable of a long search: an [`InteractiveJob`] over the artifact's head pack as a retained inference, one job turn per callback, publishing what is solved so far. See [`super`].

use super::{inference_document_pack, ArtifactInferenceExecution, ArtifactInferenceExecutionError, ArtifactInferenceExecutionRequest, ArtifactInferenceExecutionStep, ArtifactInferenceService, ArtifactInferenceServiceMetadata, ArtifactInferenceStepContext, RetainedArtifactInference};
use semio_framework_job::{Generation, InteractiveJob, InteractiveJobCloseStep, Operation, OperationId, OriginalTurnFailure, RevisionId};
use semio_framework_pack_json::JsonMemberPolicy;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value_derive::{FromValue, ToValue};

/// ⏱️ Least time between two partial results of one run.
pub const INFERENCE_PARTIAL_INTERVAL_US: u64 = 250_000;
/// 📏️ Largest partial result the host keeps; a checkpoint that would exceed it is left out.
const PARTIAL_MAXIMUM_BYTES: usize = 1 << 20;

/// 📥️ The caller's parameters of a seeded search; the problem itself is the bound artifact.
#[derive(Clone, Debug, Default, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SeededInferenceRequest {
    /// 🎲️ Replaces the artifact's own seed; the same seed over the same artifact gives the same result.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// ⏭️ A previous run's checkpoint bytes, to resume instead of restart.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<Vec<u8>>,
}

/// 🚦️ What one job turn reached.
pub enum InferenceJobTurn {
    Working,
    /// ⏭️ The state a later run resumes from when passed back as `checkpoint`.
    Checkpoint(Vec<u8>),
    Complete(Vec<u8>),
    Refused,
}

/// 🧩️ A job this module can run: admitted from the artifact's pack, stepped, and asked for its solved cells.
pub trait RetainedInferenceJob: InteractiveJob + Send + Sized + 'static {
    fn admit(operation: Operation, document_pack: &[u8], request: SeededInferenceRequest) -> Result<Self, String>;
    fn turn(&mut self, cx: &mut ArtifactInferenceStepContext<'_>) -> Result<InferenceJobTurn, OriginalTurnFailure>;
    /// 🔢️ Cells decided now, of cells to decide.
    fn cells(&self) -> (usize, usize);
    /// 👁️ The result document holding only the cells decided now.
    fn partial(&self) -> Option<Vec<u8>>;
}

/// 🛣️ The service of the job `J`.
pub fn retained_job_inference_service<J: RetainedInferenceJob>(metadata: ArtifactInferenceServiceMetadata) -> ArtifactInferenceService {
    ArtifactInferenceService::new_retained::<JobRoute<J>>(metadata)
}

struct JobRoute<J> {
    job: Option<Box<J>>,
    result: Option<Vec<u8>>,
    checkpoint: Option<Vec<u8>>,
    checkpoint_unpublished: bool,
    published_solved: usize,
    published_at: Option<u64>,
}

impl<J> Default for JobRoute<J> {
    fn default() -> Self {
        Self { job: None, result: None, checkpoint: None, checkpoint_unpublished: false, published_solved: 0, published_at: None }
    }
}

fn refusal(code: &'static str, message: impl Into<String>) -> ArtifactInferenceExecutionError {
    ArtifactInferenceExecutionError::new(code, message)
}

/// 📤️ One published document, partial or final.
fn publication(request: &ArtifactInferenceExecutionRequest<'_>, payload: Vec<u8>, complete: bool) -> ArtifactInferenceExecution {
    ArtifactInferenceExecution {
        retirement_progress: Default::default(),
        canonical_payload: Some(payload),
        diagnostics: Vec::new(),
        validity: "valid".into(),
        quality: if complete { "exact" } else { "partial" }.into(),
        complete,
        actual_cache_mode: request.requested_cache_mode.clone(),
    }
}

/// 🧾️ What this turn posted to the context, at least one item so the host sees the run advance.
fn receipt(before: RetainedCloneProgress, after: RetainedCloneProgress) -> RetainedCloneProgress {
    let delta = RetainedCloneProgress {
        copied_items: after.copied_items - before.copied_items,
        copied_bytes: after.copied_bytes - before.copied_bytes,
        retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
        released_bytes: after.released_bytes - before.released_bytes,
    };
    if delta == Default::default() {
        RetainedCloneProgress { copied_items: 1, ..Default::default() }
    } else {
        delta
    }
}

/// 🔢️ The partial document with its progress members `solved` and `total`.
fn with_cells(mut document: Vec<u8>, (solved, total): (usize, usize)) -> Vec<u8> {
    if document.last() == Some(&b'}') {
        document.pop();
        document.extend_from_slice(format!(",\"solved\":{solved},\"total\":{total}}}").as_bytes());
    }
    document
}

/// ⏭️ The partial document with its `checkpoint` member, when the whole still fits.
fn with_checkpoint(mut document: Vec<u8>, checkpoint: Option<&[u8]>) -> Vec<u8> {
    let Some(checkpoint) = checkpoint else { return document };
    let member = semio_framework_pack_json::to_json_string(&checkpoint.to_vec());
    if document.last() == Some(&b'}') && document.len() + member.len() + 16 <= PARTIAL_MAXIMUM_BYTES {
        document.pop();
        document.extend_from_slice(b",\"checkpoint\":");
        document.extend_from_slice(member.as_bytes());
        document.push(b'}');
    }
    document
}

impl<J: RetainedInferenceJob> JobRoute<J> {
    fn admit(&mut self, request: &ArtifactInferenceExecutionRequest<'_>, revision: RevisionId) -> Result<(), ArtifactInferenceExecutionError> {
        let pack = inference_document_pack(request.dependencies).ok_or_else(|| refusal("artifact-inference.document-missing", "name the artifact with `artifactId`"))?;
        let parameters = std::str::from_utf8(request.canonical_payload).map_err(|error| refusal("artifact-inference.request", error.to_string()))?;
        let parameters = if parameters.trim().is_empty() {
            SeededInferenceRequest::default()
        } else {
            semio_framework_pack_json::from_json_str(parameters, JsonMemberPolicy::Reject).map_err(|error| refusal("artifact-inference.request", error.to_string()))?
        };
        let operation = Operation::new(OperationId(request.operation), revision, Generation(request.generation), 0);
        self.job = Some(Box::new(J::admit(operation, pack, parameters).map_err(|error| refusal("artifact-inference.admission", error))?));
        Ok(())
    }

    /// 👁️ The next partial result, when something changed since the last one and the interval passed.
    fn publish(&mut self, request: &ArtifactInferenceExecutionRequest<'_>, now: Option<u64>) -> Option<ArtifactInferenceExecution> {
        if self.result.is_some() || self.published_at.zip(now).is_some_and(|(at, now)| now.saturating_sub(at) < INFERENCE_PARTIAL_INTERVAL_US) {
            return None;
        }
        let job = self.job.as_ref()?;
        let cells = job.cells();
        let solved = cells.0;
        if solved == self.published_solved && !self.checkpoint_unpublished {
            return None;
        }
        let payload = with_checkpoint(with_cells(job.partial()?, cells), self.checkpoint.as_deref());
        self.published_solved = solved;
        self.published_at = now;
        self.checkpoint_unpublished = false;
        Some(publication(request, payload, false))
    }

    fn close_job(&mut self, cx: &mut ArtifactInferenceStepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let Some(job) = self.job.as_mut() else { return Ok(()) };
        job.begin_close();
        if job.terminal_is_empty() {
            self.job = None;
        } else if let InteractiveJobCloseStep::Complete { .. } = job.close_step(cx)? {
            if job.terminal_is_empty() {
                self.job = None;
            }
        }
        Ok(())
    }
}

impl<J: RetainedInferenceJob> RetainedArtifactInference for JobRoute<J> {
    fn step(&mut self, request: &ArtifactInferenceExecutionRequest<'_>, revision: RevisionId, cx: &mut ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
        if request.cancelled || cx.is_cancelled() {
            return Err(refusal("artifact-inference.cancelled", "the search was cancelled"));
        }
        let before = cx.retained_progress();
        let mut execution = None;
        let mut terminal = false;
        if self.result.is_some() {
            if self.job.is_some() {
                self.close_job(cx).map_err(|failure| ArtifactInferenceExecutionError::original(failure, true))?;
            } else {
                terminal = true;
                execution = self.result.take().map(|payload| publication(request, payload, true));
            }
        } else if self.job.is_none() {
            self.admit(request, revision)?;
        } else {
            let job = self.job.as_mut().expect("admitted job");
            match job.turn(cx).map_err(|failure| ArtifactInferenceExecutionError::original(failure, true))? {
                InferenceJobTurn::Complete(payload) => {
                    if payload.len() as u64 > request.budgets.allocation_bytes {
                        return Err(refusal("artifact-inference.budget", "the result exceeds its allocation budget"));
                    }
                    self.result = Some(payload);
                }
                InferenceJobTurn::Refused => return Err(refusal("artifact-inference.unsolved", "the search ended without a solution: the rules are unsatisfiable or the attempts are used up")),
                InferenceJobTurn::Checkpoint(checkpoint) => {
                    self.checkpoint = Some(checkpoint);
                    self.checkpoint_unpublished = true;
                }
                InferenceJobTurn::Working => {}
            }
            execution = self.publish(request, cx.now_us());
        }
        Ok(ArtifactInferenceExecutionStep { execution, retained_progress: receipt(before, cx.retained_progress()), terminal })
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let Some(job) = self.job.as_ref() else { return Ok(Default::default()) };
        if job.terminal_is_empty() {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand {
            copy_bytes: job.next_close_copy_byte_demand()?,
            capacity_bytes: job.next_close_capacity_byte_demand(body)?,
            release_bytes: job.next_close_release_byte_demand()?,
            depth: job.next_close_depth_demand()?.max(1),
        })
    }

    fn close_step(&mut self, cx: &mut ArtifactInferenceStepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        let before = cx.retained_progress();
        self.close_job(cx)?;
        self.result = None;
        Ok(receipt(before, cx.retained_progress()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.job.is_none() && self.result.is_none()
    }
}
