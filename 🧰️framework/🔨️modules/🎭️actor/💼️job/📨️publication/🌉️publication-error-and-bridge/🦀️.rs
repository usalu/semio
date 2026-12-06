//! ❌️ Publication error: the validation failure of one actor job publication. See [`super`].

use super::*;

/// 🚫️ Publication validation failure detected before actor-visible state can change.
#[derive(Debug)]
pub enum JobPublicationError {
    OperationMismatch { active: u64, published: u64 },
    Stale { live_revision: u64, live_generation: u64 },
    StepSequence { expected: u64, published: u64 },
    PreviewSequence { before: u64, after: u64 },
    Terminal,
    Retained(semio_framework_value::ValueError),
    Original(semio_framework_job::OriginalTurnFailure),
}

impl std::fmt::Display for JobPublicationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OperationMismatch { active, published } => write!(formatter, "job bridge operation mismatch: active={active}, published={published}"),
            Self::Stale { live_revision, live_generation } => write!(formatter, "job bridge stale revision/generation: live revision={live_revision}, generation={live_generation}"),
            Self::StepSequence { expected, published } => write!(formatter, "job bridge step sequence mismatch: expected={expected}, published={published}"),
            Self::PreviewSequence { before, after } => write!(formatter, "job bridge preview cursor mismatch: before={before}, after={after}"),
            Self::Terminal => formatter.write_str("job bridge received a turn after a terminal publication"),
            Self::Retained(error) => std::fmt::Display::fmt(error, formatter),
            Self::Original(error)=>formatter.write_str(error.primary.message()),
        }
    }
}

impl std::error::Error for JobPublicationError {}
