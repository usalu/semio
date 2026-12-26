//! 🚿️ A displaced queue retires a grant's worth per call and never more than the grant holds.

use super::*;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementPollExit};

struct Items(usize);

impl ErasedSnapshotRetirement for Items {
    fn native_header_release(&self) -> Option<semio_framework_value::RetirementHeaderRelease> { self.terminal_is_empty().then(|| unsafe { semio_framework_value::RetirementHeaderRelease::native(self, 0, 0) }) }
    fn close_step(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let one = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        let step = if self.0 == 0 {
            RetainedCloneStep::Complete(Default::default())
        } else if effect.grant().maximum_items == 0 {
            RetainedCloneStep::Progress(Default::default())
        } else {
            self.0 -= 1;
            if self.0 == 0 { RetainedCloneStep::Complete(one) } else { RetainedCloneStep::Progress(one) }
        };
        RetirementPollExit::settle(effect, Ok(step))
    }
    fn terminal_is_empty(&self) -> bool { self.0 == 0 }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_capacity_byte_demand(&self, _body: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
}

fn drain(edits: usize, items: usize, maximum_items: usize) -> (usize, usize) {
    let mut queue = ArtifactStoreDisplacedRetirements::new();
    for _ in 0..edits {
        queue.push_reserved(Box::new(Items(items)));
    }
    let grant = RetainedCloneGrant { maximum_items, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 24, maximum_depth: 8 };
    let (mut calls, mut retired) = (0, 0);
    while !queue.terminal_is_empty() {
        calls += 1;
        assert!(calls <= 4 * edits * (items + 1), "the queue drains");
        let mut wallet = semio_framework_value::AuthoringWallet::new(grant, 1 << 20);
        let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| queue.close_step(grant.maximum_copy_bytes, effect)).expect("funded close").expect("turn");
        let progress = turn.result.map_err(|failure| failure.into_value_error()).expect("close step").progress();
        assert!(progress.copied_items <= maximum_items && progress.released_bytes <= grant.maximum_release_bytes, "a receipt fits its grant: {progress:?}");
        retired += progress.copied_items;
    }
    (calls, retired)
}

#[test]
fn a_close_retires_a_grant_worth_and_the_same_total_as_one_item_steps() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("displaced queues");
    for case in cases["queues"].as_array().expect("queues") {
        let number = |name: &str| case[name].as_u64().expect("number") as usize;
        let (edits, items) = (number("edits"), number("items"));
        let (single_calls, single_retired) = drain(edits, items, 1);
        let (batch_calls, batch_retired) = drain(edits, items, 100_000);
        assert_eq!(batch_retired, single_retired, "{case}");
        assert_eq!(single_calls, single_retired, "a one-item grant retires one item: {case}");
        assert!(batch_calls <= batch_retired.div_ceil(DISPLACED_RETIREMENT_UNITS_PER_STEP) + 1, "{case}: {batch_calls} calls for {batch_retired} items");
    }
}
