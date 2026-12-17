//! 🧮️ Flow extension evaluation core: request admission and drive, reply custody, input preparation, retained evaluation output, evaluation jobs and external completion.

use neural_engine::{inject_channel_defaults, ColdOwner, Dictionary, Registry};

use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework_value::{ErasedSnapshotRetirement,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retirement::RetireOwned,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};

use semio_os_flow_operators::extensions::schema::*;

#[path = "../🔎️inference-dependency-and-evaluate-json/🦀️.rs"]
mod inference_dependency_and_evaluate_json;
pub use inference_dependency_and_evaluate_json::{
    evaluate_function_json, evaluate_json, flow_inference_dependency_json,
};

#[path = "../🎫️evaluate-request-admission-and-drive/🦀️.rs"]
mod evaluate_request_admission_and_drive;
pub use evaluate_request_admission_and_drive::{
    evaluate_step_envelope_cold, evaluation_admit_original_request, evaluation_drive_original, evaluation_remaining_grant, EvaluateRequest,
    EvaluationContinuationIdentity, EvaluationExternalResult, EvaluationRequestAdmission, EvaluationRound,
    EVALUATE_ENVELOPE_SCHEMA, EVALUATE_STEP_BUDGET, EVALUATE_STEP_WALL_MICROS,
};
use evaluate_request_admission_and_drive::COLD_EVALUATION_IDENTITY_POLICY;

#[path = "../🧯️reply-failure-and-child-demands/🦀️.rs"]
mod reply_failure_and_child_demands;
pub use reply_failure_and_child_demands::{
    evaluation_admit_original, evaluation_child_close, evaluation_child_demands, evaluation_effect, evaluation_effect_cx, evaluation_effect_step,
    evaluation_owned_birth, evaluation_pause_decoding, evaluation_pause_encoding, evaluation_resume_decoding, evaluation_resume_encoding,
    EvaluationFailure, EvaluationReply, EvaluationWire,
};
use reply_failure_and_child_demands::{evaluation_settled, evaluation_value_demands};

#[path = "../🧰️input-preparation-and-envelope-source/🦀️.rs"]
mod input_preparation_and_envelope_source;
pub use input_preparation_and_envelope_source::{EvaluationInputPreparation, EvaluationStep};
use input_preparation_and_envelope_source::{EvaluationEnvelopeSource, EVALUATION_JOB_CAPACITY};

#[path = "../🗃️evaluation-output-and-retained-evaluation/🦀️.rs"]
mod evaluation_output_and_retained_evaluation;
pub use evaluation_output_and_retained_evaluation::{EvaluationOutput, RetainedEvaluation};

#[path = "../⏱️evaluation-jobs-and-cancellation/🦀️.rs"]
mod evaluation_jobs_and_cancellation;
pub use evaluation_jobs_and_cancellation::{
    cancel_all_evaluations, cancel_evaluation, cancel_inference_evaluation, evaluation_dependency_identity, evaluation_jobs, evaluation_progress,
    evaluation_retire_cold, evaluation_retirement_demands, evaluation_retirement_pending, retire_cancelled_evaluations_close_step, EvaluationCapacity,
    EvaluationJobRegistry,
};

#[path = "../📨️result/🦀️.rs"]
pub mod external_completion;
use external_completion::EvaluationExternalCompletion;

#[path = "../⚠️failure/🦀️.rs"]
pub mod original_failure;
pub use original_failure::admit_evaluation_failure;
