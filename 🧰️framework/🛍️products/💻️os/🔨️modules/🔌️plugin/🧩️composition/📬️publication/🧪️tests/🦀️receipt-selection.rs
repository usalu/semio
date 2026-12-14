use super::ComposedGestureResult;
use semio_framework::{InvocationId, UndoGroup};
use std::collections::VecDeque;

fn result(operation: u64) -> ComposedGestureResult {
    ComposedGestureResult { operation, mutations: Vec::new(), inverse_group: UndoGroup { invocation_id: InvocationId(operation.to_string()), mutations: Vec::new(), inverse_mutations: Vec::new(), member_edits: Vec::new() } }
}

#[test]
fn takes_only_the_requested_operation_from_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️receipt-selection.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut queue: VecDeque<_> = case["queued"].as_array().unwrap().iter().map(|value| result(value.as_u64().unwrap())).collect();
        let taken = ComposedGestureResult::take_for_operation(&mut queue, case["requested"].as_u64().unwrap()).map(|value| value.operation);
        assert_eq!(taken, case["taken"].as_u64());
        let remaining: Vec<_> = queue.iter().map(|value| value.operation).collect();
        let expected: Vec<_> = case["remaining"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
        assert_eq!(remaining, expected);
    }
}

#[test]
fn selection_can_be_repeated_for_more_than_sixty_four_operations() {
    let mut queue = VecDeque::new();
    for operation in 0..96 {
        queue.push_back(result(operation));
        assert_eq!(ComposedGestureResult::take_for_operation(&mut queue, operation).unwrap().operation, operation);
        assert!(queue.is_empty());
    }
}

#[test]
fn receipt_demand_controls_publication_backpressure() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️receipt-demand.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let retain = case["retain"].as_bool().unwrap();
        let room = case["queueHasRoom"].as_bool().unwrap();
        let ready = ComposedGestureResult::publication_ready(retain, room);
        assert_eq!(ready, case["commit"].as_bool().unwrap());
        assert_eq!(ready && retain, case["queued"].as_bool().unwrap());
    }
    for _ in 0..96 { assert!(ComposedGestureResult::publication_ready(false, false)); }
}
