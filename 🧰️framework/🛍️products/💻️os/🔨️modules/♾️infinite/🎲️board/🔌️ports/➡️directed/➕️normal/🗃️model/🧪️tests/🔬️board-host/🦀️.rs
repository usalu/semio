//! 🧪️ normal-model tests (🔬️board-host): compiled against the `testkit` surface of the board crates.

use semio_os_infinite_board_normal_model::{BOARD_EVENT_ITEM_CAPACITY, BoardEventKind, BoardEventQueue, BoardOwnedEvent};

#[cfg(test)]
    #[test]
    fn typed_event_queue_preserves_fifo_saturation_and_one_event_close_progress() {
        let mut queue = BoardEventQueue::default();
        for index in 0..BOARD_EVENT_ITEM_CAPACITY {
            let payload = format!(r#"{{"id":"node-{index}"}}"#);
            queue.push(BoardOwnedEvent::from_payload(BoardEventKind::NodeMove, &payload, Some("node")).unwrap()).unwrap();
        }
        let overflow = BoardOwnedEvent::from_payload(BoardEventKind::Select, r#"{"ids":[]}"#, None).unwrap();
        assert!(queue.push(overflow).is_err());
        assert_eq!(queue.len(), BOARD_EVENT_ITEM_CAPACITY);
        for index in 0..BOARD_EVENT_ITEM_CAPACITY {
            let event = queue.pop().expect("fifo event");
            assert_eq!(event.kind(), BoardEventKind::NodeMove);
            assert!(event.payload_json().contains(&format!("node-{index}")));
        }
        assert!(queue.terminal_is_empty());

        queue.push(BoardOwnedEvent::from_payload(BoardEventKind::Select, r#"{"ids":["a"]}"#, None).unwrap()).unwrap();
        queue.push(BoardOwnedEvent::from_payload(BoardEventKind::Hover, r#"{"id":"a"}"#, None).unwrap()).unwrap();
        assert!(!queue.close_step());
        assert!(!queue.close_step());
        assert!(queue.close_step());
        assert!(queue.terminal_is_empty());
    }

#[test]
fn extended_select_is_atomic_bounded_and_keeps_fifo_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("extended-selection.json")).unwrap();
    let count = fixture["count"].as_u64().unwrap() as usize;
    let stem = fixture["stem"].as_str().unwrap();
    let padding = fixture["padding"].as_u64().unwrap() as usize;
    let ids: Vec<_> = (0..count).map(|index| format!("{stem}{index:04}{}", "x".repeat(padding))).collect();
    let anchor = vec![fixture["anchor"][0].as_str().unwrap().to_owned()];
    let make = || BoardOwnedEvent::selection(BoardEventKind::Select, &ids, Some(&anchor), None, fixture["gesture"].as_str(), true).unwrap();
    let event = make();
    assert!(event.is_extended());
    assert!(event.owned_bytes() > 16 * 1024);
    let payload: serde_json::Value = serde_json::from_str(event.payload_json()).unwrap();
    assert_eq!(payload["ids"], serde_json::json!(ids));
    assert_eq!(payload["anchorIds"], serde_json::json!(anchor));
    assert_eq!(payload["gestureMergeMode"], fixture["gesture"]);
    let bytes = event.owned_bytes();
    let mut queue = BoardEventQueue::default();
    let first = BoardOwnedEvent::from_payload(BoardEventKind::Hover, "{}", None).unwrap();
    assert!(!first.is_extended());
    assert!(queue.push(first).is_ok());
    let pending = queue.reserve_event(event).ok().unwrap();
    let competing = queue.reserve_event(make()).ok().unwrap();
    assert!(queue.publish_reserved(pending).is_ok());
    assert!(queue.publish_reserved(competing).is_err());
    assert_eq!(queue.owned_bytes(), bytes + 2);
    assert!(queue.reserve_event(make()).is_err());
    assert_eq!(queue.pop().unwrap().kind(), BoardEventKind::Hover);
    let published = queue.pop().unwrap();
    let published_payload: serde_json::Value = serde_json::from_str(published.payload_json()).unwrap();
    assert_eq!(published_payload, payload);
    assert!(queue.terminal_is_empty());
    let mut malformed = make();
    malformed.kind = BoardEventKind::Hover;
    assert!(queue.reserve_event(malformed).is_err());
    let mut malformed_reservation = queue.reserve_event(make()).ok().unwrap();
    malformed_reservation.event.as_mut().unwrap().kind = BoardEventKind::Hover;
    assert!(queue.publish_reserved(malformed_reservation).is_err());
    assert!(queue.push(make()).is_err());
    assert!(queue.claim(1, 16 * 1024).is_ok());
    assert!(queue.push_claimed(make()).is_err());
    assert!(queue.release_claim(1, 16 * 1024));
    let batch = semio_os_infinite_board_normal_model::BoardEventBatchReservation::one(make());
    assert!(queue.reserve_batch(batch).is_err());
    let reservation = queue.reserve_event(make()).ok().unwrap();
    assert!(queue.claim(BOARD_EVENT_ITEM_CAPACITY, 0).is_ok());
    let reservation = queue.publish_reserved(reservation).err().unwrap();
    assert!(queue.release_claim(BOARD_EVENT_ITEM_CAPACITY, 0));
    assert!(queue.publish_reserved(reservation).is_ok());
    assert!(!queue.close_step());
    assert!(queue.close_step());
    assert!(queue.terminal_is_empty());
}

#[test]
fn extended_selection_refuses_census_and_keeps_other_events_fixed() {
    use semio_os_infinite_board_normal_model::{BoardEventFault, BOARD_DESCRIPTOR_BYTE_CAPACITY, BOARD_EVENT_PAYLOAD_BYTE_CAPACITY};
    let too_large = vec!["x".repeat(2 * BOARD_DESCRIPTOR_BYTE_CAPACITY + 1)];
    assert!(matches!(BoardOwnedEvent::selection(BoardEventKind::Select, &too_large, None, None, None, true), Err(BoardEventFault::ByteCredits)));
    let text = "x".repeat(BOARD_EVENT_PAYLOAD_BYTE_CAPACITY + 1);
    assert!(matches!(BoardOwnedEvent::from_payload(BoardEventKind::Select, &text, None), Err(BoardEventFault::ByteCredits)));
    assert!(matches!(BoardOwnedEvent::selection(BoardEventKind::Preselect, &[text], None, None, None, true), Err(BoardEventFault::ByteCredits)));
}
