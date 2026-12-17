//! ⏱️ Hop pacing of the preview evaluation run: what keeps the tick and resolve chain from working at rest. See [`super`].

use super::*;
use std::cell::Cell;

/// ⛔️ How many unchanged hops beyond one per attached window the run dispatches before it calls the chain stalled.
pub const PREVIEW_EVAL_STALL_SLACK: usize = 2;

thread_local! {
    static SERIALIZATIONS: Cell<u64> = const { Cell::new(0) };
    static CENSUS_MEMO: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
    static HOST_REBUILDS: Cell<u64> = const { Cell::new(0) };
    static EVAL_MEMO: std::cell::RefCell<Option<(u64, std::rc::Rc<semio_framework_pack_json::Value>)>> = const { std::cell::RefCell::new(None) };
}

/// 🧮️ The phases of one preview evaluation hop the ledger accounts separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalPhase {
    HostBuild,
    Evaluate,
    Finish,
    Census,
    Publication,
    Tessellation,
    Observation,
    Close,
}

/// 🧮️ How many phases the ledger holds.
pub const PREVIEW_EVAL_PHASES: usize = 8;

/// 🧮️ Calls and microseconds one phase has cost on this thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewEvalPhaseCost {
    pub calls: u64,
    pub micros: u64,
}

thread_local! {
    static LEDGER: Cell<[PreviewEvalPhaseCost; PREVIEW_EVAL_PHASES]> = const { Cell::new([PreviewEvalPhaseCost { calls: 0, micros: 0 }; PREVIEW_EVAL_PHASES]) };
}

/// ⏲️ Runs `work` and books its wall cost to `phase`; a target without a clock books the call only.
pub(crate) fn timed<R>(phase: PreviewEvalPhase, work: impl FnOnce() -> R) -> R {
    let started = semio_framework_job::default_now_us();
    let result = work();
    let micros = started.zip(semio_framework_job::default_now_us()).map_or(0, |(started, finished)| finished.saturating_sub(started));
    LEDGER.with(|ledger| {
        let mut rows = ledger.get();
        rows[phase as usize].calls += 1;
        rows[phase as usize].micros += micros;
        ledger.set(rows);
    });
    result
}

/// 🧮️ The cost every phase has booked on this thread; a law reads the difference around the work it measures.
pub fn preview_eval_ledger() -> [PreviewEvalPhaseCost; PREVIEW_EVAL_PHASES] {
    LEDGER.with(Cell::get)
}

/// 🏗️ Counts one evaluation host built for a tick on this thread.
pub(crate) fn note_host_rebuild() {
    HOST_REBUILDS.with(|count| count.set(count.get() + 1));
}

/// 🏗️ How many evaluation hosts this thread has built for ticks; a tick that only repeats the previous one builds none.
pub fn preview_eval_host_rebuilds() -> u64 {
    HOST_REBUILDS.with(Cell::get)
}

/// 📃️ The parsed evaluation of `eval_json`, parsed once per distinct text: consecutive converged ticks read the same evaluation.
pub fn memoized_evaluation(eval_json: &str) -> std::rc::Rc<semio_framework_pack_json::Value> {
    let key = fingerprint(eval_json);
    if let Some(hit) = EVAL_MEMO.with(|memo| memo.borrow().as_ref().filter(|(held, _)| *held == key).map(|(_, value)| value.clone())) {
        return hit;
    }
    note_serialization();
    let value = std::rc::Rc::new(semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| semio_framework_pack_json::Value::Object(semio_framework_pack_json::Object::new())));
    EVAL_MEMO.with(|memo| *memo.borrow_mut() = Some((key, value.clone())));
    value
}

/// 🧾️ Counts one parse or serialization of a session status or evaluation text on this thread.
pub(crate) fn note_serialization() {
    SERIALIZATIONS.with(|count| count.set(count.get() + 1));
}

/// 🧾️ How many status or evaluation texts this thread has parsed so far; a law reads the difference around the work it measures.
pub fn preview_eval_serializations() -> u64 {
    SERIALIZATIONS.with(Cell::get)
}

fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// 🕸️ [`node_census_digest`] remembered by the fingerprint of its text: a tick opens on the status the previous tick closed on, so the digest is parsed once per distinct status.
pub(crate) fn memoized_census_digest(status_json: &str, digest: impl FnOnce(&str) -> u64) -> u64 {
    let key = fingerprint(status_json);
    if let Some((held, value)) = CENSUS_MEMO.with(Cell::get) {
        if held == key {
            return value;
        }
    }
    let value = digest(status_json);
    CENSUS_MEMO.with(|memo| memo.set(Some((key, value))));
    value
}

/// 🎞️ Decides, per run step, whether the session must be observed again and whether another hop may still be dispatched.
///
/// 🔁️ Observation is keyed by the link revision, which every fold of the session bumps: a step that sees the revision it already observed reuses that observation and serializes nothing. A chain whose hops move neither the observation nor the extension waves for more than one hop per window plus [`PREVIEW_EVAL_STALL_SLACK`] is stalled and settles; new debt from outside reopens it.
#[derive(Default)]
pub struct PreviewEvalPacer {
    observed_at: Option<(u64, bool)>,
    stall: Option<(PreviewEvalObservation, u64, u64, usize)>,
}

impl PreviewEvalPacer {
    /// 🔎️ Computes a fresh observation only when the revision or the settled flag moved since the last one; `None` means the held observation still stands.
    pub fn observe(&mut self, revision: u64, settled: bool, compute: impl FnOnce() -> PreviewEvalObservation) -> Option<PreviewEvalObservation> {
        if self.observed_at == Some((revision, settled)) {
            return None;
        }
        self.observed_at = Some((revision, settled));
        Some(compute())
    }

    /// 🚦️ Turns a dispatch into a settle once the chain has repeated itself without moving anything.
    pub fn gate(&mut self, hop: PreviewEvalHop, observation: &PreviewEvalObservation, waves: u64, epoch: u64, windows: usize) -> PreviewEvalHop {
        match hop {
            PreviewEvalHop::Dispatch(_) => {
                let repeats = match &self.stall {
                    Some((held, held_waves, held_epoch, repeats)) if held == observation && *held_waves == waves && *held_epoch == epoch => repeats + 1,
                    _ => 0,
                };
                self.stall = Some((observation.clone(), waves, epoch, repeats));
                if repeats > windows + PREVIEW_EVAL_STALL_SLACK { PreviewEvalHop::Settled } else { hop }
            }
            PreviewEvalHop::Settled => {
                self.stall = None;
                hop
            }
            PreviewEvalHop::Wait => hop,
        }
    }
}
