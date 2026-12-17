//! 🔬️ Counts what every owner closing batch of this thread costs, so a law can name the turns that spend too much: actions, demand quotes, work units and CPU time.

use std::cell::{Cell, RefCell};
use std::time::Duration;

/// 🧮️ What one [`crate::WorkClosing::close_batch`] call spent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CloseBatch {
    pub actions: u32,
    pub quotes: u32,
    pub work: u64,
    pub quote_cpu_us: u64,
    pub cpu_us: u64,
}

thread_local! {
    static OPEN: Cell<CloseBatch> = const { Cell::new(CloseBatch { actions: 0, quotes: 0, work: 0, quote_cpu_us: 0, cpu_us: 0 }) };
    static BATCHES: RefCell<Vec<CloseBatch>> = const { RefCell::new(Vec::new()) };
}

fn micros(since: Option<Duration>) -> u64 {
    let now = semio_framework_trace::thread_cpu_time();
    now.zip(since).map_or(0, |(now, since)| u64::try_from(now.saturating_sub(since).as_micros()).unwrap_or(u64::MAX))
}

/// ⏱️ Starts timing one quote or one batch.
pub fn start() -> Option<Duration> {
    semio_framework_trace::thread_cpu_time()
}

/// 📏️ Records one demand quote that started at `since`.
pub fn quote(since: Option<Duration>) {
    OPEN.with(|open| {
        let mut batch = open.get();
        batch.quotes += 1;
        batch.quote_cpu_us += micros(since);
        open.set(batch);
    });
}

/// 🪙️ Records one owner action that spent `work` units.
pub fn action(work: u64) {
    OPEN.with(|open| {
        let mut batch = open.get();
        batch.actions += 1;
        batch.work += work;
        open.set(batch);
    });
}

/// 🧾️ Settles the batch that started at `since` and keeps it when it did any action.
pub fn settle(since: Option<Duration>) {
    let mut batch = OPEN.with(|open| open.replace(CloseBatch::default()));
    batch.cpu_us = micros(since);
    if batch.actions > 0 {
        BATCHES.with(|batches| batches.borrow_mut().push(batch));
    }
}

/// 📚️ The batches of this thread so far, oldest first, and forgets them.
pub fn take() -> Vec<CloseBatch> {
    BATCHES.with(|batches| std::mem::take(&mut *batches.borrow_mut()))
}

/// 📰️ The `count` most expensive batches by CPU time as `index actions quotes work quote-cpu cpu`, to name the turns of a slow tail.
pub fn report(batches: &[CloseBatch], count: usize) -> String {
    let mut ranked: Vec<_> = batches.iter().enumerate().collect();
    ranked.sort_by_key(|(_, batch)| std::cmp::Reverse(batch.cpu_us));
    ranked.iter().take(count).map(|(index, b)| format!("[batch {index} of {}: {} actions, {} quotes, {} work, quote cpu {} us, cpu {} us]", batches.len(), b.actions, b.quotes, b.work, b.quote_cpu_us, b.cpu_us)).collect::<Vec<_>>().join(" ")
}

const IMPORT_TURNS: usize = 8192;

#[derive(Clone, Copy)]
struct ImportTurn {
    stage: u8,
    index: u32,
    cpu_us: u32,
}

struct ImportTurns {
    turns: [ImportTurn; IMPORT_TURNS],
    len: usize,
    last_stage: u8,
    index: u32,
    facts: [u32; 8],
}

thread_local! {
    static IMPORT: RefCell<ImportTurns> = const { RefCell::new(ImportTurns { turns: [ImportTurn { stage: 0, index: 0, cpu_us: 0 }; IMPORT_TURNS], len: 0, last_stage: u8::MAX, index: 0, facts: [0; 8] }) };
}

/// ⏱️ Times one step of the import work until it drops; the step lands in a fixed ring, so no heap is touched while measuring.
pub struct ImportStepGuard {
    stage: u8,
    since: Option<Duration>,
}

impl ImportStepGuard {
    /// ▶️ Starts timing a step of `stage`.
    pub fn begin(stage: u8) -> Self {
        Self { stage, since: start() }
    }
}

impl Drop for ImportStepGuard {
    fn drop(&mut self) {
        let cpu_us = u32::try_from(micros(self.since)).unwrap_or(u32::MAX);
        IMPORT.with(|import| {
            let mut import = import.borrow_mut();
            import.index = if import.last_stage == self.stage { import.index + 1 } else { 0 };
            import.last_stage = self.stage;
            if import.len < IMPORT_TURNS {
                let turn = ImportTurn { stage: self.stage, index: import.index, cpu_us };
                let at = import.len;
                import.turns[at] = turn;
                import.len += 1;
            }
        });
    }
}

/// 🧾️ Keeps one fact of the import (slot 0 to 7), such as a row count at the start of the pack.
pub fn import_fact(slot: usize, value: u32) {
    IMPORT.with(|import| import.borrow_mut().facts[slot] = value);
}

/// 📰️ Every step of at least `threshold_us` CPU as `ordinal stage index cpu`, then the facts, and forgets the ring.
pub fn import_report(threshold_us: u32) -> String {
    IMPORT.with(|import| {
        let mut import = import.borrow_mut();
        let slow: Vec<String> = import.turns[..import.len].iter().enumerate().filter(|(_, turn)| turn.cpu_us >= threshold_us).map(|(ordinal, turn)| format!("[step {ordinal}: stage {} index {} cpu {} us]", turn.stage, turn.index, turn.cpu_us)).collect();
        let report = format!("{} of {} steps at or above {threshold_us} us: {} facts {:?}", slow.len(), import.len, slow.join(" "), import.facts);
        import.len = 0;
        import.last_stage = u8::MAX;
        import.facts = [0; 8];
        report
    })
}
