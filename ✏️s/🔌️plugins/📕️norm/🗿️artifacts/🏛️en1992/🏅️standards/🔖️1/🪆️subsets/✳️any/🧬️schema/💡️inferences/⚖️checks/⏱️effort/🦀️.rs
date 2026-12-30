//! ⏱️ Effort: how much the calculation of this thread has worked, counted in steps and not in time, so that a limit holds on every machine. One step is one cell of the fire field moved on by one time step, about 7 ns on the machine it was measured on. See [`super`].

thread_local! {
    static STEPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// 🧾 Steps one evaluation of a member, an anchor or a design case counts beside its numerical loops, for its combinations, texts and tables.
pub const EVALUATION: u64 = 50_000;

/// 🧱 Most steps one member, anchor or design case may take with its remedies, whatever is entered: about one second.
pub const LIMIT: u64 = 140_000_000;

/// ➕ Counts `steps`.
pub fn add(steps: u64) {
    STEPS.with(|sum| sum.set(sum.get().saturating_add(steps)));
}

/// 🧮️ The value of `run` and the steps it took, which count for the caller as well.
pub fn measured<T>(run: impl FnOnce() -> T) -> (T, u64) {
    let before = STEPS.with(std::cell::Cell::get);
    let value = run();
    (value, STEPS.with(std::cell::Cell::get) - before)
}
