//! 🚿️ A replay takes a replaced snapshot apart a grant's worth per settlement and never more than the grant holds.

use super::*;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementPollExit, ValueError};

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

fn drain(items: usize, maximum_items: usize, stop_after: usize) -> (usize, RetainedCloneProgress) {
    let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = Some(Box::new(Items(items)));
    let grant = RetainedCloneGrant { maximum_items, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 24, maximum_depth: 8 };
    let (mut calls, mut spent) = (0, RetainedCloneProgress::default());
    while active.is_some() && calls < stop_after {
        calls += 1;
        assert!(calls <= 4 * (items + 1), "the owner drains");
        let mut wallet = semio_framework_value::AuthoringWallet::new(grant, 1 << 20);
        let (turn, _) = wallet
            .run_settled(grant, 1 << 20, |effect| {
                let step = semio_os_store_read::settle_close_poll(artifact_retirement_box_close_step(&mut active, grant.maximum_copy_bytes, effect));
                let step = step.and_then(|first| keep_closing(&mut active, first, effect));
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: step, work: effect.performed_work() })
            })
            .expect("funded settlement")
            .expect("turn");
        let progress = turn.result.expect("settlement step").progress();
        assert!(progress.copied_items <= maximum_items && progress.released_bytes <= grant.maximum_release_bytes, "a receipt fits its grant: {progress:?}");
        spent = spent.checked_add(progress).expect("receipts add");
    }
    if stop_after != usize::MAX {
        let mut left = active;
        while left.is_some() {
            let mut wallet = semio_framework_value::AuthoringWallet::new(grant, 1 << 20);
            let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| artifact_retirement_box_close_step(&mut left, grant.maximum_copy_bytes, effect)).expect("funded close").expect("turn");
            spent = spent.checked_add(turn.result.map_err(|failure| failure.into_value_error()).expect("close step").progress()).expect("receipts add");
        }
    }
    (calls, spent)
}

#[test]
fn a_settlement_closes_a_grant_worth_with_the_receipts_of_single_steps() {
    for items in [1, 7, 32, 300, 4_000] {
        let (single_calls, single) = drain(items, 1, usize::MAX);
        let (batched_calls, batched) = drain(items, 100_000, usize::MAX);
        assert_eq!(batched, single, "{items}: the same receipts");
        assert!(batched_calls <= single_calls.div_ceil(ARTIFACT_STORE_REPLAY_RETIREMENT_STEPS) + 1, "{items}: {batched_calls} settlements against {single_calls}");
        let (_, interrupted) = drain(items, 100_000, 1);
        assert_eq!(interrupted, single, "{items}: what a cancelled replay leaves stays retirable with the same receipts");
    }
}
