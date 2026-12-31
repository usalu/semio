//! 📈️ The overall measure of a reconstruction run: the share of the whole run behind it, weighted by what each stage
//! took in a measured run, the time it has left, and the five steps a person follows. See [`super`].

use super::*;

/// 🔢️ The counters a run publishes after [`ReconstructionRunCounter::ALL`].
pub const RUN_ELAPSED_SECONDS_COUNTER: u16 = 8;
pub const RUN_PERCENT_COUNTER: u16 = 9;

/// ⚖️ Thousandths of a run each stage takes, in [`ReconstructionRunStage::ALL`] order: a fast preview of 24 photos in the
/// browser, 239 s on 28 December 2026.
const STAGE_PERMILLE: [u64; 11] = [13, 17, 180, 25, 8, 0, 619, 34, 17, 50, 37];

/// ⏱️ Longest gap between two turns of a run that still counts as running; a longer one was a pause.
pub const RUN_TURN_GAP_MAX_US: u64 = 5_000_000;

/// 📊️ Percent of the whole run behind a run at `completed` of `total` units of stage number `stage`; below 100.
pub fn overall_percent(stage: u16, completed: u64, total: Option<u64>) -> u64 {
    let stage = usize::from(stage).min(STAGE_PERMILLE.len() - 1);
    let before: u64 = STAGE_PERMILLE[..stage].iter().sum();
    let within = total.filter(|total| *total > 0).map_or(0, |total| STAGE_PERMILLE[stage] * completed.min(total) / total);
    ((before + within) / 10).min(99)
}

/// ⏳️ Seconds a run at `percent` after `elapsed` seconds has left; `None` while too little is behind it to tell.
pub fn remaining_seconds(elapsed: u64, percent: u64) -> Option<u64> {
    (elapsed >= 10 && (5..100).contains(&percent)).then(|| elapsed * (100 - percent) / percent)
}

/// 🪜️ The five steps a person follows, in order.
pub const RUN_STEPS: [(&str, &str); 5] = [
    ("Read the photos", "Fotos lesen"),
    ("Find matching details", "Gemeinsame Details finden"),
    ("Place the cameras", "Kameras einordnen"),
    ("Measure depth", "Tiefe messen"),
    ("Build the surface", "Oberfläche aufbauen"),
];

/// 🪜️ The step of [`RUN_STEPS`] that stage number `stage` belongs to.
pub fn run_step(stage: u16) -> usize {
    match stage {
        0 => 0,
        1 | 2 => 1,
        3..=5 => 2,
        6 | 7 => 3,
        _ => 4,
    }
}

#[cfg(test)]
#[path = "../🧪️tests/📈️run-progress/🦀️.rs"]
mod tests;
