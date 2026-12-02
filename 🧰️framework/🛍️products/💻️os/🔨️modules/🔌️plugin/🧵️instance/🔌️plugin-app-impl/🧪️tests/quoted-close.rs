//! 🎟️ Quoted close work respects the remaining mounted loan before releasing an owner.
use super::original_quoted_close_step;
use semio_framework_job::{Generation, OperationId, StepBudget, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand};

fn now() -> Option<u64> { Some(0) }

/// 🧪️ A release the Source can fund still waits when the current mounted batch cannot.
#[test]
fn quoted_close_does_not_spend_beyond_the_mounted_loan() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/quoted-close.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 1048576, maximum_depth: 64 };
        let amount = |key: &str, fallback: usize| case.get(key).and_then(serde_json::Value::as_u64).map_or(fallback, |value| value as usize);
        let loan = RetainedCloneGrant { maximum_items: amount("loanItems", grant.maximum_items), maximum_copy_bytes: amount("loanCopy", grant.maximum_copy_bytes), maximum_capacity_bytes: amount("loanCapacity", grant.maximum_capacity_bytes), maximum_release_bytes: amount("loanRelease", grant.maximum_release_bytes), maximum_depth: amount("loanDepth", grant.maximum_depth) };
        let (mut sequence, mut receipt) = (0, RetainedCloneProgress::default());
        let mut cx = StepContext::new(OperationId(1), Generation(1), StepBudget::new(100, u64::MAX, grant), semio_framework_async::CancelToken::root_now(), now, &mut sequence, &mut receipt);
        let mut performed = false;
        let step = original_quoted_close_step(&mut cx, loan, |same| {
            let demand = RetirementDemand { copy_bytes: 100, capacity_bytes: 200, release_bytes: 64163, depth: 2 };
            let remaining = same.retained_grant();
            if remaining.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(remaining, demand) { return Ok(RetainedCloneStep::Progress(Default::default())) }
            performed = true;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 100, retained_capacity_bytes: 200, released_bytes: 64163 };
            same.consume_retained(progress)?;
            same.consume_fuel(1);
            Ok(RetainedCloneStep::Progress(progress))
        }).unwrap();
        assert_eq!(serde_json::json!({"performed": performed, "items": step.progress().copied_items, "copy": step.progress().copied_bytes, "capacity": step.progress().retained_capacity_bytes, "release": step.progress().released_bytes}), case["expected"], "{}", case["id"]);
        assert_eq!(cx.retained_progress(), step.progress());
        assert_eq!(cx.retained_grant().maximum_release_bytes, grant.maximum_release_bytes - step.progress().released_bytes);
    }
}
