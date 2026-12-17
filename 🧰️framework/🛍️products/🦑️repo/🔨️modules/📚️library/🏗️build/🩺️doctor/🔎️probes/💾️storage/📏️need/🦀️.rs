//! 📏️ The need of an image: the declared need of the platform, else the declared need of its elastic rule, raised to what the lanes it holds were measured at (the working set of a few concurrent builds), never above the elastic maximum.
//! @see ../📈️grow/🦀️.rs

use semio_framework_repo_doctor::{Json, Q, BUDGET, POLICY};
use std::{fs, path::Path};

/// 📐️ The bytes recorded by the lane size files below `directory`, largest first: each lane records what it grew to when its build ended.
pub fn lane_sizes(directory: &Path, size_file: &str) -> Vec<u64> {
    let mut sizes: Vec<u64> = fs::read_dir(directory).into_iter().flatten().flatten()
        .filter_map(|lane| Json::parse(&fs::read_to_string(lane.path().join(size_file)).ok()?)).map(|row| row.g("bytes").n() as u64).collect();
    sizes.sort_unstable_by(|left, right| right.cmp(left));
    sizes
}

/// 🧮️ The working set of `lanes` concurrent builds with the headroom of the elastic rule on top, between the declared need and the maximum; pure.
pub fn learned(declared: u64, maximum: u64, sizes: &[u64], lanes: usize, headroom_percent: u64) -> u64 {
    let held: u64 = sizes.iter().take(lanes).sum();
    declared.max((held.saturating_mul(100 + headroom_percent) / 100).min(maximum))
}

/// 🎯️ The need of the image of a partition mounted at `mount`: `needBytes` of the platform when the partition declares one, else the elastic rule of the partition learned from its lanes (`storage.learnedNeed` of the doctor policy); 0 for a partition that declares nothing.
pub fn of(id: &str, row: &Json, platform: &str, mount: &Path) -> u64 {
    if let Some(bytes) = row.g("needBytes").g(platform).on() { return bytes as u64; }
    let rule = BUDGET.g("elastic").g(id);
    let Some(declared) = rule.g("needBytes").on() else { return 0 };
    let policy = POLICY.g("storage").g("learnedNeed").g(id);
    if matches!(policy, Json::Null) { return declared as u64; }
    let sizes = lane_sizes(&mount.join(policy.g("directory").s()), policy.g("sizeFile").s());
    learned(declared as u64, rule.g("maximumBytes").n() as u64, &sizes, policy.g("concurrentLanes").n() as usize, rule.g("headroomPercent").n() as u64)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
