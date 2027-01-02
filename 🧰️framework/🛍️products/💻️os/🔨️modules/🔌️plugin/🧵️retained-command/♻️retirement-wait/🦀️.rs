//! ♻️ Progress classification for the bounded original retirement loop.

use semio_framework_value::retained_clone::RetainedCloneProgress;

/// 🚦️ Continues a retirement turn only when a granted owner or the original work ledger advanced.
pub fn retirement_unit_advanced(progress: RetainedCloneProgress, lease_ready: bool, work_before: u128, work_after: u128) -> bool {
    progress != RetainedCloneProgress::default() || lease_ready || work_after > work_before
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retirement_wait_matches_shared_fixture() {
        for row in include_str!("🧪️tests/progress.csv").lines().skip(1) {
            let values: Vec<u128> = row.split(',').map(|value| value.parse().unwrap()).collect();
            let [items, bytes, capacity, released, lease, before, after, advance] = values.as_slice() else { panic!("unexpected retirement fixture row") };
            let progress = RetainedCloneProgress {
                copied_items: (*items).try_into().unwrap(),
                copied_bytes: (*bytes).try_into().unwrap(),
                retained_capacity_bytes: (*capacity).try_into().unwrap(),
                released_bytes: (*released).try_into().unwrap(),
            };
            assert_eq!(retirement_unit_advanced(progress, *lease == 1, *before, *after), *advance == 1, "{row}");
        }
    }
}
