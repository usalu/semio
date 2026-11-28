use crate::io::binary::entity_identity::{content_addressed_entity_id,edit_scoped_id,mint_alternative_id,mint_change_id,mint_edit_id,mint_mutation_id};
use crate::io::binary::checkpoint_identity::{content_addressed_checkpoint_id,content_addressed_checkpoint_id_with_pending_change};
use super::*;
use semio_framework_test_fixtures::fixture_text;
use serde::{Deserialize, Serialize};

#[test]
fn original_history_directory_cursor_pins_and_returns_the_actual_ledger() {
    let mut ledger=ArtifactHistoryLedger::new();
    for value in 0u32..3 { ledger.try_push(value).unwrap(); }
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ArtifactHistoryDirectoryCursor::<u32>::copy_bytes(),maximum_depth:1,..Default::default()};
    {let mut denied_cursor=None;let denied=ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,7,semio_framework_value::RetainedCloneGrant{maximum_items:0,..grant},&mut denied_cursor);assert_eq!(denied.work,0);assert!(!denied.result.unwrap().0);assert!(denied_cursor.is_none());}
    let mut slot=None;let born=ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,7,grant,&mut slot);assert_eq!(born.work,1);assert!(born.result.unwrap().0);let mut cursor=slot.take().unwrap();drop(slot);
    assert!(cursor.advance(8,grant,1).result.is_err());
    let turn=cursor.advance(7,grant,1);assert_eq!(turn.work,1);let(_,value,previous)=turn.result.unwrap().0.unwrap();assert_eq!(*value,2);assert!(previous.is_some());
    let rearmed=cursor.rearm_following(7,grant);assert_eq!(rearmed.work,1);assert!(rearmed.result.unwrap().0);
    let turn=cursor.advance(7,grant,1);assert_eq!(turn.work,1);assert_eq!(*turn.result.unwrap().0.unwrap().1,1);
    let denied=cursor.close(semio_framework_value::RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(denied.work,0);assert!(!denied.result.unwrap().0);
    let returned=cursor.close(grant);assert_eq!(returned.work,1);assert!(returned.result.unwrap().0);drop(cursor);while ledger.pop().is_some() {}assert!(ledger.terminal_is_empty());
}

#[test]
fn original_history_directory_cursor_handles_empty_and_refuses_staged_sources() {
    let mut first=ArtifactHistoryLedger::<u32>::empty();let mut second=ArtifactHistoryLedger::new();second.try_push(1).unwrap();
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ArtifactHistoryDirectoryCursor::<u32>::copy_bytes(),maximum_depth:1,..Default::default()};
    assert_ne!(second.retained_issuance(),first.retained_issuance());
    let mut a=None;let mut b=None;assert!(ArtifactHistoryDirectoryCursor::admit_tail(&mut first,1,grant,&mut a).result.unwrap().0);assert!(ArtifactHistoryDirectoryCursor::admit_tail(&mut second,1,grant,&mut b).result.unwrap().0);
    assert!(a.as_mut().unwrap().close(grant).result.unwrap().0);assert!(b.as_mut().unwrap().close(grant).result.unwrap().0);drop(a);drop(b);while second.pop().is_some() {}
    let mut staged=ArtifactHistoryLedger::<u32>::new();let reservation=staged.reserve_one().unwrap();let mut cursor=None;assert!(ArtifactHistoryDirectoryCursor::admit_tail(&mut staged,1,grant,&mut cursor).result.is_err());assert!(cursor.is_none());drop(cursor);staged.cancel_reservation(reservation).unwrap();
}

#[test]
fn original_history_directory_cursor_pages_across_real_directory_chunks() {
    let mut ledger=ArtifactHistoryLedger::new();let count=ArtifactHistoryLedger::<u32>::page_slot_count()*ARTIFACT_HISTORY_DIRECTORY_PAGES+1;
    for value in 0..count { ledger.try_push(value as u32).unwrap(); }
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ArtifactHistoryDirectoryCursor::<u32>::copy_bytes(),maximum_depth:1,..Default::default()};let mut cursor=None;
    assert!(ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,grant,&mut cursor).result.unwrap().0);let mut owned=cursor.take().unwrap();drop(cursor);
    let first=owned.advance(1,grant,1);assert_eq!(first.work,1);assert!(first.result.unwrap().0.is_none());
    let second=owned.advance(1,grant,1);assert_eq!(second.work,1);assert_eq!(*second.result.unwrap().0.unwrap().1,(count-1) as u32);
    assert!(owned.close(grant).result.unwrap().0);drop(owned);
    let mut forward=None;assert!(ArtifactHistoryDirectoryCursor::admit_head(&mut ledger,1,grant,&mut forward).result.unwrap().0);let mut owned=forward.take().unwrap();drop(forward);
    for expected in 0..count{
        loop{let turn=owned.advance(1,grant,1);assert_eq!(turn.work,1);if let Some((_,value,_))=turn.result.unwrap().0{assert_eq!(*value,expected as u32);break}}
        let current=owned.current(1,grant,1);assert_eq!(current.work,1);assert_eq!(*current.result.unwrap().unwrap().1,expected as u32);
        if expected+1<count{let turn=owned.rearm_following(1,grant);assert_eq!(turn.work,1);assert!(turn.result.unwrap().0);}
    }
    assert!(!owned.has_following());assert!(owned.close(grant).result.unwrap().0);drop(owned);while ledger.pop().is_some() {}
}

#[test]
fn original_history_directory_unwind_recovers_only_under_funded_ledger_authority() {
    let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(7u32).unwrap();
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ArtifactHistoryDirectoryCursor::<u32>::copy_bytes(),maximum_depth:1,..Default::default()};
    let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,grant,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());
    let demand=ledger.abandoned_directory_demand().unwrap();let denied=ledger.recover_abandoned_directory(semio_framework_value::RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());assert!(ledger.abandoned_directory_demand().is_some());
    let funded=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth,..Default::default()};let recovered=ledger.recover_abandoned_directory(funded);assert_eq!(recovered.work,1);assert!(recovered.result.unwrap().progress().fits(funded));assert!(ledger.abandoned_directory_demand().is_none());assert_eq!(ledger.pop(),Some(7));assert!(ledger.terminal_is_empty());
}

#[test]
fn original_history_reverse_cursor_keeps_issuer_and_generation_on_denial() {
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: ArtifactHistoryReverseCursor::copy_bytes(), maximum_depth: 1, ..Default::default() };
    for (input, expected) in [(&[][..], &[][..]), (&[3u32][..], &[3u32][..]), (&[3u32,7,11,19][..], &[19u32,11,7,3][..])] {
        let mut source = ArtifactHistoryLedger::new();
        for value in input { source.try_push(*value).unwrap(); }
        let mut cursor = ArtifactHistoryReverseCursor::new();
        let mut actual = Vec::new();
        while !cursor.complete() { if let Some((_, value)) = cursor.advance(&source, 1, grant, u64::MAX).result.unwrap().0 { actual.push(*value); } }
        assert_eq!(actual, expected);
        while source.pop().is_some() {}
    }
    let mut ledger = ArtifactHistoryLedger::new();
    for value in [3u32,7,11,19] { ledger.try_push(value).unwrap(); }
    let mut foreign = ArtifactHistoryLedger::new();
    for value in [3u32,7,11,19] { foreign.try_push(value).unwrap(); }
    let mut cursor = ArtifactHistoryReverseCursor::new();
    let denied = cursor.advance(&ledger, 7, grant, 0);
    assert_eq!(denied.work, 0);
    assert!(denied.result.unwrap().0.is_none());
    let saved = cursor;
    let short = cursor.advance(&ledger, 7, grant, 6);
    assert_eq!(short.work, 0);
    assert!(short.result.unwrap().0.is_none());
    assert_eq!(cursor, saved);
    let first = cursor.advance(&ledger, 7, grant, u64::MAX);
    assert!(first.work > 1);
    let (entry, progress) = first.result.unwrap();
    assert!(progress.fits(grant));
    assert_eq!(*entry.unwrap().1, 19);
    let saved = cursor;
    assert!(cursor.advance(&foreign, 7, grant, 1).result.is_err());
    assert!(cursor.advance(&ledger, 8, grant, 1).result.is_err());
    assert_eq!(cursor, saved);
    ledger.try_push(23).unwrap();
    assert!(cursor.advance(&ledger, 7, grant, 1).result.is_err());
    assert_eq!(cursor, saved);
    assert_eq!(ledger.pop(), Some(23));
    let mut values = vec![19];
    while let Some((_, value)) = cursor.advance(&ledger, 7, grant, u64::MAX).result.unwrap().0 { values.push(*value); }
    assert_eq!(values, [19,11,7,3]);
    while ledger.pop().is_some() {}
    while foreign.pop().is_some() {}
}

//#region 🔖️ContentAddressedCheckpointAndMergeBase
#[semio_framework_async_macros::async_test]
async fn fixed_history_ledger_preserves_order_capacity_and_aba_rejection() {
    let mut ledger = ArtifactHistoryLedger::new();
    let admitted = ARTIFACT_HISTORY_PAGE_SLOTS + 1;
    let mut keys = Vec::with_capacity(admitted);
    for index in 0..admitted {
        keys.push(ledger.try_push(format!("history-{index:02}")).expect("a full page opens the next page"));
    }
    assert_eq!(ledger.iter().next().map(String::as_str), Some("history-00"));
    assert_eq!(ledger.get(ARTIFACT_HISTORY_PAGE_SLOTS).map(String::as_str), Some("history-64"));
    assert_eq!(ledger.iter().next_back().map(String::as_str), Some("history-64"));

    let removed = ledger.remove_key(keys[17]).expect("live generation removes its exact owner");
    assert_eq!(removed, "history-17");
    assert_eq!(ledger.remove_key(keys[17]), Err(keys[17]), "a stale generation cannot remove the reused slot");
    let replacement = ledger.try_push("history-replacement".to_string()).expect("one tombstone admits one replacement");
    assert_eq!(replacement.index, keys[17].index);
    assert!(replacement.generation > keys[17].generation);
    assert_eq!(ledger.last().map(String::as_str), Some("history-replacement"));

    let mut drained = 0;
    while ledger.pop().is_some() {
        drained += 1;
    }
    assert_eq!(drained, admitted);
    assert!(ledger.terminal_is_empty());
}

/// 🪑️ `vacancies` counts tombstones, unused slots in allocated pages, and one not-yet-opened page once those pages are full.
/// A held reservation leaves none, so a batch of inserts can be refused before its first one.
#[semio_framework_async_macros::async_test]
async fn fixed_history_ledger_vacancies_count_every_admissible_insert() {
    let mut ledger = ArtifactHistoryLedger::new();
    assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count());
    let mut keys = Vec::with_capacity(ArtifactHistoryLedger::<String>::page_slot_count());
    for index in 0..ArtifactHistoryLedger::<String>::page_slot_count() {
        assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count() - index);
        keys.push(ledger.try_push(format!("history-{index:02}")).expect("the first page admits every slot"));
    }
    assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count(), "a full page still admits the next page");
    let interior = keys.len() / 2;
    assert!(interior + 1 < keys.len(), "the page keeps an interior slot distinct from its last slot");
    ledger.remove_key(keys[interior]).expect("live generation removes its exact owner");
    ledger.remove_key(*keys.last().expect("the actual page has a distinct last slot")).expect("live generation removes its exact owner");
    assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count() + 2);
    let reservation = ledger.reserve_one().expect("a tombstone admits a reservation");
    assert_eq!(ledger.vacancies(), 0, "a held reservation admits no further insert");
    ledger.cancel_reservation(reservation).expect("the exact reservation cancels");
    assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count() + 2);
    for vacancy in 0..2 {
        ledger.try_push(format!("refill-{vacancy}")).expect("every counted tombstone admits one insert");
    }
    assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count());
    ledger.try_push("next-page".to_string()).expect("the next entry opens the next page");
    assert_eq!(ledger.vacancies(), ArtifactHistoryLedger::<String>::page_slot_count() - 1);
    while ledger.pop().is_some() {}
    assert!(ledger.terminal_is_empty());
}

/// 🐍 The live order after the fixture's pushes, logical removal, and tail replacement equals a Python list.
#[semio_framework_async_macros::async_test]
async fn paged_history_ledger_matches_the_python_list_oracle() {
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🧬️schema/📸️paged-history-ledger/🔣️.json");
    let law: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture).expect("paged ledger fixture")).expect("paged ledger fixture json");
    let pushes = law["pushes"].as_u64().expect("pushes") as usize;
    let remove_logical = law["removeLogical"].as_u64().expect("removeLogical") as usize;
    let replacement = law["replacement"].as_str().expect("replacement").to_string();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🧪️tests/🔬️paged-ledger/📜️oracle.py");
    let output = std::process::Command::new("python3").arg(script).output().expect("python3 list oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let expected: Vec<String> = serde_json::from_slice(&output.stdout).expect("python list oracle json");
    let mut ledger = ArtifactHistoryLedger::new();
    let mut keys = Vec::with_capacity(pushes);
    for index in 0..pushes {
        keys.push(ledger.try_push(index.to_string()).expect("each edit opens a page when the current page is full"));
    }
    ledger.remove_key(keys[remove_logical]).expect("the fixture's logical index is a live generation");
    ledger.try_push(replacement).expect("the replacement occupies the tail");
    let actual: Vec<String> = ledger.iter().cloned().collect();
    assert_eq!(actual, expected);
    while ledger.pop().is_some() {}
    assert!(ledger.terminal_is_empty());
}

/// 📄 A catalog of edit ids admits a 65th entry by opening another page and keeps prefix equality with a slice.
#[semio_framework_async_macros::async_test]
async fn history_page_stack_admits_past_one_page() {
    let mut stack = HistoryPageStack::new();
    assert!(stack.admits_one());
    for index in 0..ARTIFACT_HISTORY_PAGE_SLOTS + 1 {
        stack.push(index.to_string());
    }
    assert_eq!(stack.len(), ARTIFACT_HISTORY_PAGE_SLOTS + 1);
    assert_eq!(stack[ARTIFACT_HISTORY_PAGE_SLOTS], "64");
    assert!(stack.starts_with(&[0.to_string(), 1.to_string()]));
    assert_eq!(stack.remove(17), "17");
    assert_eq!(stack.len(), ARTIFACT_HISTORY_PAGE_SLOTS);
    while stack.pop().is_some() {}
    assert!(stack.is_empty());
    assert!(stack.capacity() >= ARTIFACT_HISTORY_PAGE_SLOTS);
}

#[semio_framework_async_macros::async_test]
async fn fixed_history_reservation_returns_exact_rejected_owner_and_blocks_aba() {
    let mut first = ArtifactHistoryLedger::new();
    let mut second = ArtifactHistoryLedger::new();
    let reservation = first.reserve_one().expect("empty fixed ledger reserves one exact slot");
    assert_eq!(first.reserve_one().unwrap_err(), ArtifactHistoryReservationFault::Busy);
    let rejected = first.try_push("parallel-owner".to_string()).expect_err("an outstanding reservation excludes parallel adoption");
    assert_eq!(rejected, "parallel-owner");
    let (reservation, rejected) = second.insert_reserved(reservation, "wrong-ledger-owner".to_string()).expect_err("a reservation cannot cross ledger authority");
    assert_eq!(rejected, "wrong-ledger-owner");
    first.cancel_reservation(reservation).expect("the exact unconsumed token returns to its issuing ledger");

    let reservation = first.reserve_one().expect("cancelled reservation releases capacity");
    let key = first.insert_reserved(reservation, "committed-owner".to_string()).expect("matching token adopts exactly once");
    assert_eq!(first.remove_key(key).expect("live key returns its exact owner"), "committed-owner");
    assert!(first.terminal_is_empty());
    assert!(second.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn content_addressed_checkpoint_id_is_deterministic_and_content_sensitive() {
    let root_change = Change { id: "change-root".into(), edit_ids: vec!["edit-1".into()], description: Some("root".into()), saved_at: "2026-07-27T00:00:00Z".into() };
    let mut changes = ArtifactHistoryLedger::try_from_preflighted(vec![root_change]).expect("one change fits the fixed ledger");
    let change_ids = vec!["change-root".to_string()];
    let authors = vec![Author { id: "a1".into(), name: "Alice".into(), avatar: None }];

    let id_a = content_addressed_checkpoint_id(None, &change_ids, &changes, Some("root"), &authors, "2026-07-27T00:00:01Z", &[]).await;
    let id_b = content_addressed_checkpoint_id(None, &change_ids, &changes, Some("root"), &authors, "2026-07-27T00:00:01Z", &[]).await;
    assert_eq!(id_a, id_b, "identical inputs converge on the identical id");
    assert!(id_a.starts_with("ck-"), "got {id_a}");

    let id_different_message = content_addressed_checkpoint_id(None, &change_ids, &changes, Some("other message"), &authors, "2026-07-27T00:00:01Z", &[]).await;
    assert_ne!(id_a, id_different_message, "a different message must change the id");

    let id_different_parent = content_addressed_checkpoint_id(Some("ck-parent"), &change_ids, &changes, Some("root"), &authors, "2026-07-27T00:00:01Z", &[]).await;
    assert_ne!(id_a, id_different_parent, "a different parent must change the id");

    let id_different_timestamp = content_addressed_checkpoint_id(None, &change_ids, &changes, Some("root"), &authors, "2026-07-27T00:00:02Z", &[]).await;
    assert_ne!(id_a, id_different_timestamp, "a different timestamp must change the id");
    drop(changes.pop());
}

#[semio_framework_async_macros::async_test]
async fn pending_change_checkpoint_hash_is_byte_identical_before_history_reservation() {
    for description in [Some("pending".to_owned()),None]{
    let mut changes = ArtifactHistoryLedger::new();
    let change = Change { id: "change-pending".into(), edit_ids: vec!["edit-a".into(), "edit-b".into()], description, saved_at: "2026-08-23T00:00:00Z".into() };
    let change_ids = vec![change.id.clone()];
    let authors = vec![Author { id: "actor".into(), name: "Actor".into(), avatar: None }];
    let before_reservation = content_addressed_checkpoint_id_with_pending_change(None, &change_ids, &changes, &change.id, &change.edit_ids, change.description.as_deref(), &change.saved_at, Some("checkpoint"), &authors, "2026-08-23T00:00:01Z", &[]);
    let reservation = changes.reserve_one().expect("hashing does not consume the fixed ledger reservation");
    changes.insert_reserved(reservation, change).expect("exact reservation adopts the pending change");
    let after_commit = content_addressed_checkpoint_id(None, &change_ids, &changes, Some("checkpoint"), &authors, "2026-08-23T00:00:01Z", &[]).await;
    assert_eq!(before_reservation, after_commit, "borrowing the pending change before reservation preserves the exact wire hash");
    drop(changes.pop());
    }
}





/// 🧩️ `composition_pins`/`CompositionPin` extension to `content_addressed_checkpoint_id`:
/// the three properties the ticket calls for — pin-set changes flip the id, identical
/// pins-in-identical-order converge, and (critically) an EMPTY pin list must hash to the exact
/// same bytes `content_addressed_checkpoint_id` produced before this field existed, so every
/// checkpoint id ever minted for a non-composite artifact stays valid.
#[semio_framework_async_macros::async_test]
async fn content_addressed_checkpoint_id_composition_pins_are_deterministic_and_backward_compatible() {
use semio_framework_artifact_reference::io::text::artifact_reference::{ArtifactReferenceText as _};

    let root_change = Change { id: "change-root".into(), edit_ids: vec!["edit-1".into()], description: Some("root".into()), saved_at: "2026-07-27T00:00:00Z".into() };
    let mut changes = ArtifactHistoryLedger::try_from_preflighted(vec![root_change]).expect("one change fits the fixed ledger");
    let change_ids = vec!["change-root".to_string()];
    let authors = vec![Author { id: "a1".into(), name: "Alice".into(), avatar: None }];
    let args = (None, &change_ids, &changes, Some("root"), &authors, "2026-07-27T00:00:01Z");

    let mut legacy_input = Vec::new();
    legacy_input.extend_from_slice(args.0.unwrap_or("").as_bytes());
    legacy_input.push(0);
    for change_id in args.1 {
        let change_hash = args.2.iter().find(|change| change.id == *change_id).map_or([0u8; 32], |change| *semio_framework_hash::hash(&serde_json::to_vec(change).unwrap_or_default()).as_bytes());
        legacy_input.extend_from_slice(&change_hash);
    }
    legacy_input.push(0);
    legacy_input.extend_from_slice(args.3.unwrap_or("").as_bytes());
    legacy_input.push(0);
    for author in args.4 {
        legacy_input.extend_from_slice(author.id.as_bytes());
        legacy_input.push(0);
    }
    legacy_input.push(0);
    legacy_input.extend_from_slice(args.5.as_bytes());
    let legacy_digest = *semio_framework_hash::hash(&legacy_input).as_bytes();
    let legacy_hex16: String = legacy_digest[..8].iter().map(|byte| format!("{byte:02x}")).collect();
    let legacy_id = format!("ck-{legacy_hex16}");
    let id_no_pins = content_addressed_checkpoint_id(args.0, args.1, args.2, args.3, args.4, args.5, &[]).await;
    assert_eq!(id_no_pins, legacy_id, "an empty pin list must not change a single byte of the pre-existing hash input");

    let child_a_ref = semio_framework_artifact_reference::ArtifactRef::parse_uri("child-a!s.stdio.mesh@87a/mesh").expect("valid test fixture uri");
    let child_b_ref = semio_framework_artifact_reference::ArtifactRef::parse_uri("child-b!s.stdio.image@87a/image").expect("valid test fixture uri");
    let pins_one = vec![CompositionPin { child_ref: child_a_ref.clone(), checkpoint_id: "ck-child-a-1".into() }];
    let id_with_pins = content_addressed_checkpoint_id(args.0, args.1, args.2, args.3, args.4, args.5, &pins_one).await;
    assert_ne!(id_no_pins, id_with_pins, "a non-empty pin list must change the id relative to no composition");

    let id_with_pins_again = content_addressed_checkpoint_id(args.0, args.1, args.2, args.3, args.4, args.5, &pins_one).await;
    assert_eq!(id_with_pins, id_with_pins_again, "identical pins in identical order converge on the identical id");

    let pins_one_moved = vec![CompositionPin { child_ref: child_a_ref.clone(), checkpoint_id: "ck-child-a-2".into() }];
    let id_pin_moved = content_addressed_checkpoint_id(args.0, args.1, args.2, args.3, args.4, args.5, &pins_one_moved);
    assert_ne!(id_with_pins, id_pin_moved.await, "a different pinned checkpoint_id for the same child must change the id");

    let pins_two_ordered = vec![CompositionPin { child_ref: child_a_ref.clone(), checkpoint_id: "ck-child-a-1".into() }, CompositionPin { child_ref: child_b_ref.clone(), checkpoint_id: "ck-child-b-1".into() }];
    let pins_two_reordered = vec![CompositionPin { child_ref: child_b_ref, checkpoint_id: "ck-child-b-1".into() }, CompositionPin { child_ref: child_a_ref, checkpoint_id: "ck-child-a-1".into() }];
    let id_ordered = content_addressed_checkpoint_id(args.0, args.1, args.2, args.3, args.4, args.5, &pins_two_ordered);
    let id_reordered = content_addressed_checkpoint_id(args.0, args.1, args.2, args.3, args.4, args.5, &pins_two_reordered);
    assert_eq!(id_ordered.await, id_reordered.await, "two peers discovering the same pin set in different incidental order must converge on the identical id");
    drop(changes.pop());
}

//#region 🆔️Ids
#[semio_framework_async_macros::async_test]
async fn content_addressed_entity_and_mint_helpers_are_deterministic() {
    let mut progress=Vec::new();
    let mut observer=|event|{progress.push(event);true};
    let mut control=semio_framework_value::NativeEncodeControl::new(32*("alternative".len()+17),&mut observer);
    assert_eq!(content_addressed_entity_id("x", b"payload", &mut control).unwrap(), content_addressed_entity_id("x", b"payload", &mut control).unwrap());
    assert_ne!(content_addressed_entity_id("x", b"a", &mut control).unwrap(), content_addressed_entity_id("x", b"b", &mut control).unwrap());
    assert_eq!(edit_scoped_id("edit-1", 0, &mut control).unwrap(), edit_scoped_id("edit-1", 0, &mut control).unwrap());
    assert_ne!(edit_scoped_id("edit-1", 0, &mut control).unwrap(), edit_scoped_id("edit-1", 1, &mut control).unwrap());
    assert!(edit_scoped_id("edit-1", 0, &mut control).unwrap().starts_with("scoped-"));
    assert_eq!(mint_edit_id(7, 3, b"fwd", &mut control).unwrap(), mint_edit_id(7, 3, b"fwd", &mut control).unwrap());
    assert_ne!(mint_edit_id(7, 3, b"fwd", &mut control).unwrap(), mint_edit_id(8, 3, b"fwd", &mut control).unwrap());
    assert_eq!(mint_change_id(&["e1".into(), "e2".into()], Some("msg"), &mut control).unwrap(), mint_change_id(&["e1".into(), "e2".into()], Some("msg"), &mut control).unwrap());
    assert_eq!(mint_alternative_id("main", &["ck1".into()], &mut control).unwrap(), mint_alternative_id("main", &["ck1".into()], &mut control).unwrap());
    assert_eq!(mint_mutation_id(b"op-bytes", (7, 1, 0), &mut control).unwrap(), mint_mutation_id(b"op-bytes", (7, 1, 0), &mut control).unwrap());
    assert_ne!(mint_mutation_id(b"op-bytes", (7, 1, 0), &mut control).unwrap(), mint_mutation_id(b"op-bytes", (7, 1, 1), &mut control).unwrap());
    assert_ne!(mint_mutation_id(b"op-bytes", (7, 1, 0), &mut control).unwrap(), mint_mutation_id(b"op-bytes", (8, 1, 0), &mut control).unwrap());
    drop(control);drop(observer);
    assert!(!progress.is_empty());
}
//#endregion 🆔️Ids

/// ↔️ Paged traversal follows the portable deque oracle across front/back crossings and exhaustion.
#[test]
fn paged_history_stack_traversal_follows_the_portable_deque_vectors() {
    let corpus: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/📸️paged-history-stack/🔣️.json")).unwrap();
    for vector in corpus["vectors"].as_array().unwrap() {
        let mut stack: HistoryPageStack<String> = (0..vector["pushes"].as_u64().unwrap()).map(|i| i.to_string()).collect();
        if let Some(index) = vector["removeLogical"].as_u64() { stack.remove(index as usize); }
        if let Some(value) = vector["replacement"].as_str() { stack.push(value.into()); }
        let forward: Vec<String> = stack.iter().cloned().collect();
        assert_eq!(serde_json::to_value(&forward).unwrap(), vector["forward"]);
        assert_eq!(serde_json::to_value(stack.iter().rev().cloned().collect::<Vec<_>>()).unwrap(), vector["reverse"]);
        let mut oracle: std::collections::VecDeque<_> = forward.into();
        let mut iterator = stack.iter();
        let mut actual = Vec::new();
        for direction in vector["directions"].as_array().unwrap() {
            let value = if direction == "front" { iterator.next().cloned() } else { iterator.next_back().cloned() };
            let expected = if direction == "front" { oracle.pop_front() } else { oracle.pop_back() };
            assert_eq!(value, expected);
            assert_eq!(iterator.len(), oracle.len());
            assert_eq!(iterator.size_hint(), (oracle.len(), Some(oracle.len())));
            actual.push(value);
        }
        assert_eq!(serde_json::to_value(actual).unwrap(), vector["expected"]);
        assert_eq!(serde_json::to_value(iterator.cloned().collect::<Vec<_>>()).unwrap(), vector["remaining"]);
        assert_eq!(stack.len(), vector["forward"].as_array().unwrap().len());
    }
}
