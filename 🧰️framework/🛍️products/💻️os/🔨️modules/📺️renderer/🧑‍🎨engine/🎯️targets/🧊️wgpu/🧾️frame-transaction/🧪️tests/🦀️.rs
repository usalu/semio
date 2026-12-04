//! 🧾️ Unit tests of frame-transaction; the work package moves the tests of its sources here.

use super::{AppFrameTransactionStep, FrameTransaction};
use semio_framework_trace::{Generation, OperationId};

#[test]
fn deferred_dispatch_precedes_scene_preparation() {
    for row in include_str!("🧫️deferred-admission.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let mut transaction = FrameTransaction::new(Default::default(), OperationId(1), Generation(1), Default::default());
        let status = match transaction.complete_deferred_admission(fields[0] == "true") {
            AppFrameTransactionStep::Pending => "pending",
            AppFrameTransactionStep::Superseded => "superseded",
            _ => panic!("a checkout either keeps preparation pending or supersedes before it starts"),
        };
        assert_eq!(status, fields[2]);
        assert_eq!(transaction.retained_outcome().is_some(), fields[1].is_empty());
    }
}

#[test]
fn superseded_outcome_is_retained_until_the_candidate_can_return() {
    let outcome = |transaction: &FrameTransaction| match transaction.retained_outcome() {
        Some(AppFrameTransactionStep::Superseded) => "superseded",
        None => "pending",
        _ => panic!("a parked frame must keep its supersession"),
    };
    for row in include_str!("🔣️.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let mut transaction = FrameTransaction::new(Default::default(), OperationId(1), Generation(1), Default::default());
        if fields[1] == "1" {
            assert_eq!(fields[0], "0");
            assert!(matches!(transaction.superseded("interaction-owner"), AppFrameTransactionStep::Superseded));
        }
        assert_eq!(outcome(&transaction), fields[2]);
        assert_eq!(outcome(&transaction), fields[3]);
    }
}
