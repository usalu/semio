//! ⏳️ A stalled archive load waits a bounded time.

use super::StallWait;

/// ⏳️ LAW (vectors `⏳️archive-wait`): a wait ends as expired exactly when its witness stayed unchanged for the ceiling; any witness change or clear restarts it; no clock counts one tick per observation and expires by count.
#[test]
fn a_wait_expires_only_while_its_witness_stays_unchanged() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/⏳️archive-wait/🔣️.json")).unwrap();
    let ceiling = fixture["ceilingUs"].as_u64().unwrap();
    for sequence in fixture["sequences"].as_array().unwrap() {
        let mut wait = StallWait::<u64>::default();
        let mut expired = false;
        for step in sequence["steps"].as_array().unwrap() {
            if step["clear"].as_bool().unwrap_or(false) {
                wait.clear();
                continue;
            }
            let mut waited = 0;
            for _ in 0..step["repeat"].as_u64().unwrap_or(1) {
                waited = wait.observe(step["nowUs"].as_u64(), step["witness"].as_u64().unwrap());
                expired |= waited >= ceiling;
            }
            assert_eq!(waited, step["waitedUs"].as_u64().unwrap(), "{sequence}");
        }
        assert_eq!(expired, sequence["expires"].as_bool().unwrap(), "{sequence}");
    }
}
