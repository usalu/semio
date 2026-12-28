//! 🚦️ Laws of the maintenance wait of a retained command.
use super::*;

#[test]
fn a_settled_command_refusal_answers_only_its_own_command() {
    use semio_framework_job::OriginalTurnFailure;
    use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let code = case["code"].as_str().unwrap();
        let mut failure = match case["primary"].as_str().unwrap() {
            "fault" => OriginalTurnFailure::from(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(code), "refused")),
            _ => OriginalTurnFailure::from(ValueError::new(ValueRefusalKind::InvalidValue, "refused")),
        };
        if case["primary"] == "value" {
            failure = ValueError::literal(ValueRefusalKind::InvalidValue, if code == "staging.document-revision" { "staging.document-revision" } else { "command wire exceeds its declared maximum" }).into();
        }
        if case["spent"].as_bool().unwrap() { failure.effects = RetainedCloneProgress { copied_items: 1, ..Default::default() }; }
        if case["receiptRefused"].as_bool().unwrap() { failure.receipt_refusal = Some(ValueError::literal(ValueRefusalKind::OwnershipLimit, "receipt")); }
        let answer = scoped_command_refusal(&failure);
        match case["answer"].as_str().unwrap() {
            "fault" => { let wire: serde_json::Value = serde_json::from_slice(&answer.expect("scoped fault")).unwrap(); assert_eq!(wire["code"], code, "{}", case["name"]); }
            "bytes" => assert_eq!(answer.as_deref(), Some(code.as_bytes()), "{}", case["name"]),
            _ => assert!(answer.is_none(), "{}", case["name"]),
        }
    }
}

#[test]
fn only_a_borrowed_unspent_revision_conflict_is_a_scoped_ingress_refusal() {
    use semio_framework_job::OriginalTurnFailure;
    use semio_framework_value::{ValueError, ValueRefusalKind};

    let conflict = || ValueError::literal(ValueRefusalKind::InvalidValue, "staging.document-revision");
    let mut failure = OriginalTurnFailure::from(conflict());
    assert!(settled_document_revision_refusal(&failure));
    failure.context_refusal = Some(conflict());
    assert!(!settled_document_revision_refusal(&failure));
    let mut failure = OriginalTurnFailure::from(conflict());
    failure.effects.copied_items = 1;
    assert!(!settled_document_revision_refusal(&failure));
    let foreign = ValueError::literal(ValueRefusalKind::InvalidValue, "staging.instance");
    assert!(!settled_document_revision_refusal(&foreign.into()));
}

#[test]
fn generic_demands_are_independent_and_closed_without_negotiation() {
    assert_eq!(generic_command_demands(1,0,false,false,false),Some((false,false,false)));
    assert_eq!(generic_command_demands(1,7,true,true,true),Some((true,true,true)));
    assert_eq!(generic_command_demands(1,2,true,false,true),None);
    assert_eq!(generic_command_demands(1,4,true,true,false),None);
    assert_eq!(generic_command_demands(1,8,true,true,true),None);
    assert_eq!(generic_command_demands(4,2,true,true,true),None);
    assert_eq!(generic_command_demands(28,0,true,true,true),None);
}

#[test]
fn generic_commit_witness_requires_the_exact_negotiated_kind_and_immutable_fragments() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("../../🧪️metadata-cases.json")).unwrap();
    for row in rows.as_array().unwrap(){let kind=row["kind"].as_u64().unwrap() as u8;let metadata=row["metadata"].as_u64().unwrap() as u32;let negotiated=row["negotiated"].as_bool().unwrap();let value=generic_command_commit_witness(kind,metadata,negotiated);assert_eq!(value.is_some(),row["accepted"].as_bool().unwrap(),"{row}");assert_eq!(value.unwrap_or(false),row["witness"].as_bool().unwrap(),"{row}");}
    assert_eq!(generic_command_commit_witness(1,1,COMMAND_COMMIT_WITNESS_NEGOTIATED),None);
    let admission:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🏪️store/👷️worker/🪪️execution-lease/🧪️tests/commit-witness-capability.json")).unwrap();
    assert_eq!(semio_framework::GUEST_COMMIT_WITNESS_VERSION.map(u64::from),admission["frameworkGuest"]["commitWitnessVersion"].as_u64());
    let first=CommandPageCursor{owner:1,generation:2,command_index:0,command_count:1,instance:3,seq:4,kind:1,page_index:0,page_count:2,item_count:0,metadata:1};
    let mut next=first.clone();next.page_index=1;assert!(same_command_cursor(&first,&next));next.metadata=0;assert!(!same_command_cursor(&first,&next));next.metadata=1;next.kind=4;assert!(!same_command_cursor(&first,&next));
}

/// 🍽️ LAW: a retained generic command that ends [`COMMAND_MAINTENANCE_WAIT_TURNS`] consecutive turns unapplied makes the live cleanup repeat its step; another command or the completion restarts the count.
#[test]
fn a_waiting_command_requests_repeated_cleanup_until_it_completes_or_another_command_arrives() {
    end_pending_command_turns();
    assert!(!retained_command_waits_for_maintenance());
    for _ in 0..COMMAND_MAINTENANCE_WAIT_TURNS-1{note_pending_command_turn(1,7)}
    assert!(!retained_command_waits_for_maintenance(),"one turn short of the wait does not request repeats");
    note_pending_command_turn(1,7);
    assert!(retained_command_waits_for_maintenance(),"the waiting turn requests repeats");
    note_pending_command_turn(1,8);
    assert!(!retained_command_waits_for_maintenance(),"another command restarts the count");
    for _ in 0..COMMAND_MAINTENANCE_WAIT_TURNS{note_pending_command_turn(1,8)}
    assert!(retained_command_waits_for_maintenance());
    end_pending_command_turns();
    assert!(!retained_command_waits_for_maintenance(),"the completion ends the count");
}
