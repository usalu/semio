//! 🧊 The order of the retained release phases and where a failure ends them.

use super::*;
use serde_json::Value;

#[test]
fn release_phases_match_shared_vectors() {
    let rows: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let calls = RefCell::new(Vec::new());
        let mut checkpoints = 0;
        let result = phases(
            &mut || {
                checkpoints += 1;
                calls.borrow_mut().push("checkpoint");
                if row["failingCheckpoint"].as_u64() == Some(checkpoints) { Err(7) } else { Ok(()) }
            },
            &mut |phase| {
                let name = match phase { Phase::Check => "check", Phase::Build => "build" };
                calls.borrow_mut().push(name);
                if row["failingPhase"] == name { Err(101) } else { Ok(()) }
            },
        );
        assert_eq!(serde_json::json!(*calls.borrow()), row["calls"], "{row}");
        assert_eq!(result.err().map(i64::from), row["code"].as_i64(), "{row}");
    }
}
