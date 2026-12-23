//! 🧭️ Protocol and determinism: the preview and checkpoint limits, the fault, stage, preview and commit types, the sampler, search pulse and job config and the job random number generator. See [`super`].

//#region 🧭️Protocol
use super::{NodeId, ObserveHeuristic, PatternId, RestartSchedule, ValueSampler};

pub(super) const PREVIEW_ITEM_LIMIT: usize = 256;

/// 📦️ Most patterns, trail entries or removals one solver unit handles.
pub(super) const UNIT_PATTERNS: usize = 64;

/// 📦️ Most relation-row words one solver unit folds into an arc's support.
pub(super) const UNIT_ROW_WORDS: usize = 1024;

pub(super) const PREVIEW_UNIT_INTERVAL: u64 = 16;

pub(super) const PREVIEW_TIME_INTERVAL_MS: u64 = 16;

pub(super) const CHECKPOINT_INTERVAL: u64 = 64;

pub(super) const CHECKPOINT_MAGIC: &[u8; 8] = b"SWFCJ006";

pub const MAX_CHECKPOINT_BYTES: usize = 1 << 20;

const CHECKPOINT_HEADER_IDENTITY_U64_FIELDS: usize = 5;

const CHECKPOINT_HEADER_INPUT_U64_FIELDS: usize = 4;

const CHECKPOINT_HEADER_RNG_U64_FIELDS: usize = 4;

const CHECKPOINT_HEADER_PROGRESS_U64_FIELDS: usize = 5;

const CHECKPOINT_HEADER_COUNT_U64_FIELDS: usize = 6;

pub(super) const CHECKPOINT_HEADER_U64_FIELDS: usize = CHECKPOINT_HEADER_IDENTITY_U64_FIELDS + CHECKPOINT_HEADER_INPUT_U64_FIELDS + CHECKPOINT_HEADER_RNG_U64_FIELDS + CHECKPOINT_HEADER_PROGRESS_U64_FIELDS + CHECKPOINT_HEADER_COUNT_U64_FIELDS;

pub(super) const CHECKPOINT_FIXED_HEADER_BYTES: usize = CHECKPOINT_MAGIC.len() + CHECKPOINT_HEADER_U64_FIELDS * size_of::<u64>();

pub(super) const CHECKPOINT_TRAILER_BYTES: usize = size_of::<u64>();

pub(super) const WFC_CHECKPOINT_DAMAGED: &str = "wfc-checkpoint-damaged";

pub(super) const CHECKPOINT_TRAIL_ENTRY_BYTES: usize = 2 * size_of::<u32>();

pub(super) const CHECKPOINT_DECISION_ENTRY_BYTES: usize = 2 * size_of::<u32>() + 5 * size_of::<u64>();

pub(super) const CHECKPOINT_OBSERVED_ENTRY_BYTES: usize = 2 * size_of::<u32>();

pub(super) const CHECKPOINT_SCOPE_ENTRY_BYTES: usize = size_of::<u32>();

pub(super) const MAX_COMMIT_BYTES: usize = COMMIT_FIXED_MAX_BYTES + MAX_COMMIT_ITEMS * COMMIT_ITEM_MAX_BYTES;

pub(super) const COMMIT_FIXED_MAX_BYTES: usize = 160;

pub(super) const COMMIT_ITEM_MAX_BYTES: usize = 11;

pub(super) const MAX_COMMIT_ITEMS: usize = 262_144;

pub(super) const WFC_COMMIT_TOO_LARGE: &str = "wfc-commit-too-large";

pub(super) const WFC_MEMORY_EXHAUSTED: &str = "wfc-memory-exhausted";

pub(super) const WFC_JOB_SUPERSEDED: &str = "wfc-job-superseded";

pub(super) const WFC_INTERNAL_ERROR: &str = "wfc-internal-error";

pub(super) const WFC_CHECKPOINT_STATE_ABSENT: &str = "wfc-checkpoint-state-absent";

/// 🪫️ The named refusal behind a headless runner message: the lifetime ran out, the work budget ran out, or the runner never admitted the job.
pub fn headless_refusal(message: &str) -> &'static str {
    if message.contains("deadline") {
        "wfc-solve-deadline-exceeded"
    } else if message.contains("exhausted") || message.contains("exceeded") {
        "wfc-solve-budget-exhausted"
    } else {
        "wfc-solve-host-refused"
    }
}

pub(super) const INPUT_DIGEST_SEED: u64 = 0xcbf2_9ce4_8422_2325;

/// 🧮️ Folds one input word into a checkpoint input digest, mixing every bit.
pub(super) fn fold_input_digest(digest: u64, word: u64) -> u64 {
    let mut z = (digest ^ word).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// 🧾️ Folds checkpoint bytes, four at a time, into the integrity digest that closes a checkpoint.
pub(super) fn fold_checkpoint(digest: u64, bytes: &[u8]) -> u64 {
    bytes.chunks_exact(4).fold(digest, |digest, word| fold_input_digest(digest, u64::from(u32::from_le_bytes([word[0], word[1], word[2], word[3]]))))
}

/// ⚙️ Digest of the solver settings, every field of them.
pub(super) fn config_digest(config: &WfcJobConfig) -> u64 {
    format!("{config:?}").bytes().fold(INPUT_DIGEST_SEED, |digest, byte| fold_input_digest(digest, u64::from(byte)))
}

/// 🧱️ One word of the unrestricted domain over `patterns` patterns.
pub(super) fn full_domain_word(patterns: usize, word: usize) -> u64 {
    let remaining = patterns.saturating_sub(word * 64);
    if remaining >= 64 { u64::MAX } else { (1u64 << remaining) - 1 }
}

/// 📌️ Digest of the pin set: order and repetition do not count, pins outside the topology are ignored.
pub(super) fn pins_digest(node_count: usize, pins: &[(NodeId, PatternId)]) -> u64 {
    let mut keys: Vec<u64> = pins.iter().filter(|(node, _)| node.index() < node_count).map(|(node, pattern)| u64::from(node.get()) << 32 | u64::from(pattern.get())).collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter().fold(INPUT_DIGEST_SEED, fold_input_digest)
}

/// 🚪️ Why a restore refused a checkpoint that does not belong to its job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WfcRestoreRefusal {
    Input,
    Pins,
    Restrictions,
    Scope,
}

impl WfcRestoreRefusal {
    /// 🚪️ The stable fault detail published for this refusal.
    pub fn code(self) -> &'static str {
        match self {
            Self::Input => "wfc-checkpoint-input-mismatch",
            Self::Pins => "wfc-checkpoint-pins-mismatch",
            Self::Restrictions => "wfc-checkpoint-restrictions-mismatch",
            Self::Scope => "wfc-checkpoint-scope-mismatch",
        }
    }

    /// 🚪️ The refusal a published fault detail names, `None` for any other fault.
    pub fn from_code(detail: &[u8]) -> Option<Self> {
        [Self::Input, Self::Pins, Self::Restrictions, Self::Scope].into_iter().find(|refusal| refusal.code().as_bytes() == detail)
    }
}

/// 💥️ A bounded materialization or restore refusal; the job names it with a refusal code before it publishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WfcFault;

pub(super) fn empty_job_fault() -> WfcFault {
    WfcFault
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
pub enum WfcStage {
    InitializeDomains,
    FindMinimumEntropySlot,
    ChooseCandidate,
    PropagateCompatibilityEdge,
    DetectContradiction,
    BacktrackTrailEntry,
    CommitSlot,
    MaterializeCheckpoint,
    MaterializeCommit,
    Complete,
}

impl WfcStage {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::InitializeDomains => "wfc.initialize-domains",
            Self::FindMinimumEntropySlot => "wfc.find-minimum-entropy-slot",
            Self::ChooseCandidate => "wfc.choose-candidate",
            Self::PropagateCompatibilityEdge => "wfc.propagate-compatibility-edge",
            Self::DetectContradiction => "wfc.detect-contradiction",
            Self::BacktrackTrailEntry => "wfc.backtrack-trail-entry",
            Self::CommitSlot => "wfc.commit-slot",
            Self::MaterializeCheckpoint => "wfc.materialize-checkpoint",
            Self::MaterializeCommit => "wfc.materialize-commit",
            Self::Complete => "wfc.complete",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
pub struct WfcPreview {
    pub sequence: u64,
    pub stage: WfcStage,
    pub active_slot: Option<u32>,
    pub candidates: Vec<u32>,
    pub tested_tile: Option<u32>,
    pub propagation_wave: Vec<u32>,
    pub contradiction: Option<u32>,
    pub backtrack_path: Vec<u32>,
    pub incomplete_grid: Vec<Option<u32>>,
    pub domain_count: usize,
    pub truncated: bool,
    pub observations: u64,
    pub compatibility_edges: u64,
    pub backtracks: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub struct WfcCommit {
    pub assignment: Vec<u32>,
    pub observations: u64,
    pub compatibility_edges: u64,
    pub backtracks: u64,
}

/// 🧩️ The published result of a job: one entry per node, `None` where a scoped run left the node open.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
pub struct WfcPartialCommit {
    pub assignment: Vec<Option<u32>>,
    pub observations: u64,
    pub compatibility_edges: u64,
    pub backtracks: u64,
}

/// 🌊️ What the search is touching right now, borrowed from the job. `wave` holds the propagation sources since the last decision or preview, `backtrack` the cells restored since the last contradiction or preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WfcActivity<'a> {
    pub active: Option<NodeId>,
    pub wave: &'a [NodeId],
    pub contradiction: Option<NodeId>,
    pub backtrack: &'a [NodeId],
}

/// 👁️ What one headless [`WfcJob::advance_one`] unit did. `Collapsed` and `Discarded` are the
/// events a fill preview paints, including choices the search later undoes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchPulse {
    Worked,
    Collapsed { node: u32, pattern: u32 },
    Discarded { node: u32, pattern: u32 },
    Solved,
    Unsatisfiable,
}

/// 👁 One cell that became a singleton or stopped being one during `advance_one`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleCell {
    pub node: u32,
    pub pattern: u32,
    pub discarded: bool,
}

/// ⚙️ Solver settings of one job; the default is the unbounded single-attempt min-entropy weighted-roulette search. Schema: `🔣️.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WfcJobConfig {
    pub sampler: ValueSampler,
    pub heuristic: ObserveHeuristic,
    pub max_backtracks: Option<u64>,
    pub restart: RestartSchedule,
    pub max_attempts: u32,
}

impl Default for WfcJobConfig {
    fn default() -> Self {
        Self { sampler: ValueSampler::WeightedRoulette, heuristic: ObserveHeuristic::WeightedEntropy, max_backtracks: None, restart: RestartSchedule::Never, max_attempts: 1 }
    }
}

/// 🧯️ Why a job ended without a solution; hosts localize by [`WfcFailureKind`] and place the failure at [`WfcFailure::node`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
pub enum WfcFailureKind {
    Unsatisfiable,
    BacktrackBudgetExhausted,
    AttemptsExhausted,
}

impl WfcFailureKind {
    /// 🧯️ The stable fault detail published for this kind.
    pub fn code(self) -> &'static str {
        match self {
            Self::Unsatisfiable => "wfc-unsatisfiable",
            Self::BacktrackBudgetExhausted => "wfc-backtrack-budget-exhausted",
            Self::AttemptsExhausted => "wfc-attempts-exhausted",
        }
    }

    /// 🧯️ The kind a published fault detail names, `None` for any other fault.
    pub fn from_code(detail: &[u8]) -> Option<Self> {
        [Self::Unsatisfiable, Self::BacktrackBudgetExhausted, Self::AttemptsExhausted].into_iter().find(|kind| kind.code().as_bytes() == detail)
    }
}

/// 🧯️ A typed solve failure: the kind, the cell whose domain wiped out last, the attempts used and the work spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
pub struct WfcFailure {
    pub kind: WfcFailureKind,
    pub node: Option<u32>,
    pub attempts: u32,
    pub backtracks: u64,
    pub observations: u64,
}
//#endregion 🧭️Protocol

//#region 🎲️Determinism
#[derive(Clone, Copy, Debug)]
pub(super) struct JobRng {
    pub(super) state: [u64; 4],
}

semio_framework_value::artifact_retire_leaf!(WfcStage, VisibleCell, JobRng, WfcFailure);

impl JobRng {
    pub(super) fn from_seed(seed: u64) -> Self {
        let mut cursor = seed;
        let mut state = [0; 4];
        for word in &mut state {
            cursor = cursor.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = cursor;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            *word = z ^ (z >> 31);
        }
        Self { state }
    }

    pub(super) fn for_attempt(seed: u64, attempt: u32) -> Self {
        Self::from_seed(seed.wrapping_add(u64::from(attempt).wrapping_mul(0xd1b5_4a32_d192_ed03)))
    }

    pub(super) fn next_u64(&mut self) -> u64 {
        let result = self.state[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.state[1] << 17;
        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);
        result
    }

    pub(super) fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    pub(super) fn range(&mut self, hi: u64) -> u64 {
        if hi == 0 {
            return 0;
        }
        ((u128::from(self.next_u64()) * u128::from(hi)) >> 64) as u64
    }
}
//#endregion 🎲️Determinism
