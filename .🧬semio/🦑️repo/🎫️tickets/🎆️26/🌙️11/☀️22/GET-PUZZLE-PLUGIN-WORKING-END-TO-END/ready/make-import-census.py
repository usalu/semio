# 🛠️ Builds the turn-census drafts of the 3D import (test cfg only, no heap): census.module.new.rs (jobs close-census module plus the import turn ring), census.jobs.new.rs (jobs lib with the public no-op shim, built on close-quote.jobs.new.rs), census.work.new.rs (3D import work with a guard per step) and census.law.new.rs (3D law message). Usage: python3 make-import-census.py <census module> <close-quote.jobs.new.rs> <3D import work> <3D law file> <out dir>
import sys, os, hashlib
module, jobs, work, law, out = sys.argv[1:6]
def read(p, name):
    s = open(p).read(); open(os.path.join(out, name + ".base.md5"), "w").write(hashlib.md5(s.encode()).hexdigest() + "\n"); return s
m = read(module, "census.module.new.rs")
m += '''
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
'''
open(os.path.join(out, "census.module.new.rs"), "w").write(m)
j = read(jobs, "census.jobs.new.rs")
old = '''#[cfg(not(any(test, feature = "testing")))]
mod close_census {
    pub fn start() -> Option<std::time::Duration> { None }'''
assert j.count(old) == 1
j = j.replace(old, '''#[cfg(not(any(test, feature = "testing")))]
pub mod close_census {
    pub struct ImportStepGuard;
    impl ImportStepGuard { pub fn begin(_: u8) -> Self { Self } }
    pub fn import_fact(_: usize, _: u32) {}
    pub fn start() -> Option<std::time::Duration> { None }''', 1)
open(os.path.join(out, "census.jobs.new.rs"), "w").write(j)
w = read(work, "census.work.new.rs")
old = "    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<A>>, semio_framework_job::OriginalTurnFailure> {\n"
assert w.count(old) == 1
w = w.replace(old, old + "        let _timed = semio_s_plugin_puzzle_jobs::close_census::ImportStepGuard::begin(self.stage as u8);\n", 1)
old = "                    self.packing = Some(pack_work(&head, std::mem::take(&mut self.rows_packed))?);"
assert w.count(old) == 1
w = w.replace(old, "".join(f"                    semio_s_plugin_puzzle_jobs::close_census::import_fact({i}, self.rows_packed.len(Puzzle3dPackTable::{t}) as u32);\n" for i, t in enumerate(["Objects", "Attractions", "TargetVolumes", "References"])) + "                    semio_s_plugin_puzzle_jobs::close_census::import_fact(4, cx.retained_grant().maximum_items as u32);\n" + old, 1)
open(os.path.join(out, "census.work.new.rs"), "w").write(w)
l = read(law, "census.law.new.rs")
old = "closing batches: {}\""
assert l.count(old) == 1
l = l.replace(old, "closing batches: {}; import steps: {}\"", 1)
old = "semio_s_plugin_puzzle_jobs::close_census::report(&semio_s_plugin_puzzle_jobs::close_census::take(), 8));"
assert l.count(old) == 1
l = l.replace(old, "semio_s_plugin_puzzle_jobs::close_census::report(&semio_s_plugin_puzzle_jobs::close_census::take(), 8), semio_s_plugin_puzzle_jobs::close_census::import_report(5_000));", 1)
open(os.path.join(out, "census.law.new.rs"), "w").write(l)
