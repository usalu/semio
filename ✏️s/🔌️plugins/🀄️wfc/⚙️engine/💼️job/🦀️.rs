//! 🧵️ Persistent, fuel-bounded WFC execution for interactive and batch workers.

use std::collections::VecDeque;

use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, RetainedCloneGrant, RetainedCloneProgress, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};

pub use semio_framework_job_headless::{payload_bytes,payload_equals,run_headless,run_headless_supervised,HeadlessOutcome,HeadlessSite,HeadlessFailure,HeadlessCloseStep,HEADLESS_GRANT};

#[path = "📤️publication/🦀️.rs"]
mod publication;
pub use publication::{Kind as PublicationKind, Publication};
#[path = "📤️publication/📦️owner/🦀️.rs"]
mod publication_owner;
pub use publication_owner::{close_publication_step, publication_retirement_demands};

use crate::bitset::PatternSet;
use crate::heuristics;
pub use crate::heuristics::ObserveHeuristic;
pub use crate::restart::RestartSchedule;
pub use crate::sample::ValueSampler;
use crate::ids::{NodeId, PatternId, RelationId};
use crate::model::CompiledModel;
use crate::topology::Topology;

#[path = "🧭️protocol-and-determinism/🦀️.rs"]
mod protocol_and_determinism;
use protocol_and_determinism::{
    config_digest, empty_job_fault, fold_checkpoint, fold_input_digest, full_domain_word, pins_digest, JobRng, INPUT_DIGEST_SEED, CHECKPOINT_DECISION_ENTRY_BYTES, CHECKPOINT_FIXED_HEADER_BYTES,
    CHECKPOINT_HEADER_U64_FIELDS, CHECKPOINT_INTERVAL, CHECKPOINT_MAGIC,
    CHECKPOINT_OBSERVED_ENTRY_BYTES, CHECKPOINT_SCOPE_ENTRY_BYTES, CHECKPOINT_TRAILER_BYTES, CHECKPOINT_TRAIL_ENTRY_BYTES, COMMIT_FIXED_MAX_BYTES,
    COMMIT_ITEM_MAX_BYTES, MAX_COMMIT_BYTES, MAX_COMMIT_ITEMS, PREVIEW_ITEM_LIMIT,
    PREVIEW_TIME_INTERVAL_MS, PREVIEW_UNIT_INTERVAL, UNIT_PATTERNS, UNIT_ROW_WORDS, WFC_CHECKPOINT_DAMAGED, WFC_CHECKPOINT_STATE_ABSENT, WFC_COMMIT_TOO_LARGE, WFC_INTERNAL_ERROR, WFC_JOB_SUPERSEDED, WFC_MEMORY_EXHAUSTED,
};
pub use protocol_and_determinism::{
    SearchPulse, VisibleCell, WfcActivity, WfcCommit, WfcPartialCommit, WfcFailure, WfcFailureKind, WfcFault, WfcJobConfig, WfcPreview, WfcRestoreRefusal, WfcStage,
    headless_refusal, MAX_CHECKPOINT_BYTES,
};

#[path = "🌡️entropy-queue/🦀️.rs"]
mod entropy_queue;
use entropy_queue::EntropyQueue;

#[path = "📚️persistent-state-and-materialization/🦀️.rs"]
mod persistent_state_and_materialization;
use persistent_state_and_materialization::{
    ensure_materialization_space, put_u32, put_u64, ArcCursor, ArcTarget, CheckpointBuild, CheckpointCounts,
    CheckpointPhase, ChoiceCursor, ChoicePhase, CommitBuild, Decision, InitCursor,
    Removal, WfcState,
};

#[path = "🧩️job-struct-and-preview/🦀️.rs"]
mod job_struct_and_preview;
pub use job_struct_and_preview::WfcJob;

#[path = "🔁️job-queues-patterns-and-initialize/🦀️.rs"]
mod job_queues_patterns_and_initialize;
use job_queues_patterns_and_initialize::fold_arcs;

#[path = "🌊️job-propagate-backtrack-and-checkpoint/🦀️.rs"]
mod job_propagate_backtrack_and_checkpoint;

#[path = "🔄️restore-job-state-and-resume/🦀️.rs"]
mod restore_job_state_and_resume;
use restore_job_state_and_resume::{RestorePreview, RestoreStage, WfcRun};
pub use restore_job_state_and_resume::WfcRestore;

#[path = "⏯️restore-job-run-and-interactive-job/🦀️.rs"]
mod restore_job_run_and_interactive_job;

#[path = "🚦️job-run-and-interactive-job/🦀️.rs"]
mod job_run_and_interactive_job;

//#region 🚚️Drive
// 🚚️ The neutral headless component owns explicit callers and paid retirement.
//#endregion 🚚️Drive

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub mod tests;
//#endregion 🧪️Tests
