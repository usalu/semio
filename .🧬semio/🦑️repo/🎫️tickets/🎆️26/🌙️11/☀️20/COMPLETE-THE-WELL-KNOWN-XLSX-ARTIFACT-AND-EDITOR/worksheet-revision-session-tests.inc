use session::{ReservedWorksheetRevisionSession as Session, WorksheetRevisionSessionPhase as Phase};

#[test]
fn shared_session_returns_exact_cursor_and_drains_each_cancellation_frontier() {
    for cancel_at in [None, Some(Phase::Authority), Some(Phase::FuturePublish), Some(Phase::Poll), Some(Phase::DriverParts)] {
        with_source(|owner, read, cx| {
            let mut source = None;
            assert!(Source::receive(read, owner, &mut source, cx).unwrap());
            let mut cursor = Some(Box::new(WorksheetAddressCursor { completed: false }));
            let identity = std::ptr::from_ref(cursor.as_deref().unwrap());
            let mut slot = None;
            assert!(Session::receive_borrowed(source.as_ref().unwrap(), read, &mut slot, cx).unwrap());
            let session = slot.as_mut().unwrap();
            let foreign = WorksheetReadView { lease: Some((17, 29, 62)), ..read };
            let mut result = None;
            assert!(session.advance_borrowed(&mut cursor, &mut source, &mut result, foreign, owner, cx).is_err());
            let mut complete = false;
            let mut cancelled = false;
            let mut saw_loan = false;
            for _ in 0..48 {
                let phase = session.phase(&cursor, &source);
                if cancel_at == Some(phase) { cancelled = true; }
                saw_loan |= cursor.is_none();
                if cancelled {
                    cx.cancelled = true;
                    cx.retiring = true;
                    assert!(session.close_step_borrowed(&mut cursor, &mut source, &mut result, foreign, cx).is_err());
                    complete = session.close_step_borrowed(&mut cursor, &mut source, &mut result, read, cx).unwrap();
                } else {
                    cx.retiring = session.demand(&cursor, &source).unwrap().1;
                    complete = session.advance_borrowed(&mut cursor, &mut source, &mut result, read, owner, cx).unwrap();
                }
                if complete { break; }
            }
            assert!(complete);
            assert_eq!(std::ptr::from_ref(cursor.as_deref().unwrap()), identity);
            cx.retiring = true;
            assert!(Session::retire_borrowed(&mut slot, &cursor, &source, read, cx).unwrap());
            assert!(Source::release(read, &mut source, cx).unwrap());
            assert_eq!(Arc::strong_count(owner), 1);
            if cancel_at.is_none() {
                assert!(saw_loan);
                assert_eq!(result, Some(Ok(())));
            } else {
                assert!(cancelled);
            }
        });
    }
}
