#[test]
fn discovery_restarts_only_after_paid_acknowledgment_of_each_frontier() {
    with_source(|owner, read, cx| {
        let mut cursor = Some(Box::new(WorksheetAddressCursor { completed: false, count: 0 }));
        let birth = WorksheetCursorBirth { identity: std::ptr::from_ref(cursor.as_deref().unwrap()) as usize };
        let mut discovery = WorksheetDiscoveryWork { outcome: None, completed_revisions: 0 };
        let mut lane = ReservedWorksheetRevision::default();
        for count in 1..=2 {
            cursor.as_mut().unwrap().completed = false;
            discovery.outcome = Some(WorksheetLookupOutcome::Step(Status::Revision));
            let mut denied = false;
            let mut saw_loan = false;
            for _ in 0..50 {
                saw_loan |= cursor.is_none();
                if lane.result.is_some() && lane.session.is_none() && lane.source.is_none() && !denied {
                    let demand = WorksheetDiscoveryWork::revision_result_acknowledgement_demand();
                    cx.budget = demand.copy_bytes - 1;
                    assert_eq!(lane.advance(&mut cursor, &birth, &mut discovery, read, owner, cx).unwrap(), WorksheetDiscoveryStep::Waiting);
                    assert!(discovery.revision_pending());
                    assert!(lane.result.is_some());
                    assert_eq!(discovery.completed_revisions, count - 1);
                    cx.budget = usize::MAX;
                    denied = true;
                }
                lane.advance(&mut cursor, &birth, &mut discovery, read, owner, cx).unwrap();
                if !discovery.revision_pending() { break; }
            }
            assert!(saw_loan && denied && lane.empty());
            assert_eq!(discovery.completed_revisions, count);
            assert!(birth.published_cursor_matches(cursor.as_deref().unwrap()));
            assert_eq!(Arc::strong_count(owner), 1);
        }
    });
}

#[test]
fn retirement_drains_revision_loan_before_discovery_can_release_cursor() {
    with_source(|owner, read, cx| {
        let mut cursor = Some(Box::new(WorksheetAddressCursor { completed: false, count: 0 }));
        let birth = WorksheetCursorBirth { identity: std::ptr::from_ref(cursor.as_deref().unwrap()) as usize };
        let mut discovery = WorksheetDiscoveryWork { outcome: Some(WorksheetLookupOutcome::Step(Status::Revision)), completed_revisions: 0 };
        let mut lane = ReservedWorksheetRevision::default();
        for _ in 0..30 {
            lane.advance(&mut cursor, &birth, &mut discovery, read, owner, cx).unwrap();
            if cursor.is_none() { break; }
        }
        assert!(cursor.is_none() && !lane.empty());
        cx.cancelled = true;
        cx.retiring = true;
        for _ in 0..40 {
            if lane.empty() { break; }
            assert!(lane.close_demand(&cursor).unwrap().copy_bytes != 0);
            lane.close(&mut cursor, read, cx).unwrap();
        }
        assert!(lane.empty() && discovery.revision_pending());
        assert!(birth.published_cursor_matches(cursor.as_deref().unwrap()));
        assert_eq!(Arc::strong_count(owner), 1);
    });
}
