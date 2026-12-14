use super::*;

/// 🧪️ Exact admission and paid settlement are distinct receipt frontiers.
#[test]
fn receipt_requires_exact_birth_token_and_paid_settlement() {
    let pages = [12];
    let token = WitnessPageToken { receiver: 7, operation: 42, generation: 12, sequence: 3, attempt: 1 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let no_funds = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let mut cursor = WitnessDeliveryCursor::new(7, 42, 9, &pages).unwrap();
    cursor.reserve(&pages, token, None, grant).unwrap();
    assert!(cursor.request_receipt(token, 10, 4, grant).is_err());
    assert!(cursor.request_receipt(WitnessPageToken { sequence: 4, ..token }, 9, 4, grant).is_err());
    assert!(cursor.request_receipt(token, 9, 0, grant).is_err());
    assert!(matches!(cursor.request_receipt(token, 9, 4, no_funds).unwrap(), RetainedCloneStep::Progress(_)));
    assert!(matches!(cursor.request_receipt(token, 9, 4, grant).unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(cursor.receipt_settled(token, 9, 4), Some(false));
    assert!(cursor.request_receipt(token, 9, 5, grant).is_err());
    assert_eq!(cursor.receipt_settled(token, 10, 4), None);
    assert!(matches!(cursor.settle(&pages, grant).unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(cursor.receipt_settled(token, 9, 4), Some(false));
    assert!(cursor.acknowledge(token));
    assert!(matches!(cursor.settle(&pages, no_funds).unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(cursor.receipt_settled(token, 9, 4), Some(false));
    assert!(matches!(cursor.settle(&pages, grant).unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(cursor.receipt_settled(token, 9, 4), Some(true));
    assert_eq!(cursor.receipt_settled(token, 9, 5), None);
    assert!(matches!(cursor.retire_receipt(token, 9, 4, no_funds), RetainedCloneStep::Progress(_)));
    assert_eq!(cursor.receipt_settled(token, 9, 4), Some(true));
    assert!(matches!(cursor.retire_receipt(token, 9, 4, grant), RetainedCloneStep::Complete(_)));
    assert_eq!(cursor.receipt_settled(token, 9, 4), None);
    let next=WitnessPageToken{sequence:4,..token};
    cursor.reserve(&pages,next,Some(WitnessTerminalOutcome::Complete),grant).unwrap();
    assert!(cursor.request_receipt(token,9,4,grant).is_err());
    assert!(!cursor.acknowledge(token));assert!(cursor.acknowledge(next));
    assert!(matches!(cursor.settle(&pages,grant).unwrap(),RetainedCloneStep::Complete(_)));
    assert!(matches!(cursor.close_step(grant),RetainedCloneStep::Complete(_)));
}

/// 🛑️ A terminal receipt is not settled by disconnect, and its custody closes under grant.
#[test]
fn terminal_receipt_abandon_retires_without_inventing_settlement() {
    let pages=[];
    let token=WitnessPageToken{receiver:7,operation:42,generation:12,sequence:9,attempt:1};
    let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let empty=RetainedCloneGrant{maximum_items:0,..full};
    let mut cursor=WitnessDeliveryCursor::new(7,42,9,&pages).unwrap();
    cursor.reserve(&pages,token,Some(WitnessTerminalOutcome::Cancelled),full).unwrap();
    cursor.request_receipt(token,9,4,full).unwrap();
    assert_eq!(cursor.receipt_settled(token,9,4),Some(false));
    assert!(matches!(cursor.abandon(false,empty),RetainedCloneStep::Progress(_)));
    assert_eq!(cursor.receipt_settled(token,9,4),Some(false));
    assert!(matches!(cursor.abandon(false,full),RetainedCloneStep::Complete(_)));
    assert!(cursor.terminal_is_empty());assert_eq!(cursor.receipt_settled(token,9,4),None);
}
