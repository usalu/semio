#[test]
fn cooperative_maintenance_retains_deficit_until_later_host_turn() {
    let fixture: Fixture = serde_json::from_str(crate::text("🤝️cooperative/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture.cases {
        let pool = WorkerPool::new(WorkerPoolConfig::new(ProcessKind::InteractiveNative, 2));
        let ran = Arc::new(AtomicU32::new(0));
        let captured = ran.clone();
        pool.submit(case.lane, Box::new(move || { captured.fetch_add(1, Ordering::SeqCst); }));
        assert_eq!(case.lane.weight(), case.weight);
        for (turn, selected) in case.selected.iter().enumerate() {
            assert_eq!(pool.pump(turn as u64), !selected);
            assert_eq!(ran.load(Ordering::SeqCst), u32::from(*selected));
            let snapshot = pool.try_cooperative_snapshot().unwrap();
            assert_eq!(snapshot.pump_calls, turn as u64 + 1);
            assert_eq!(snapshot.deficits[case.lane.index()], case.deficits[turn]);
            assert_eq!(snapshot.queued_by_lane[case.lane.index()], usize::from(!selected));
            assert_eq!(snapshot.selected_by_lane[case.lane.index()], u64::from(*selected));
            assert_eq!(snapshot.selections + snapshot.no_selection, snapshot.pump_calls);
        }
        assert!(!pool.has_pending_work());
        assert_eq!(pool.occupancy(), 0);
        pool.shutdown();
    }
}

#[test]
fn cooperative_maintenance_snapshot_contention_preserves_queued_job() {
    let pool = WorkerPool::new(WorkerPoolConfig::new(ProcessKind::InteractiveNative, 2));
    let ran = Arc::new(AtomicU32::new(0));
    let captured = ran.clone();
    pool.submit(Lane::Maintenance, Box::new(move || { captured.fetch_add(1, Ordering::SeqCst); }));
    with_contended_scheduler(&pool, || assert!(pool.try_cooperative_snapshot().is_none()));
    assert_eq!(pool.try_cooperative_snapshot().unwrap().queued_by_lane[Lane::Maintenance.index()], 1);
    for turn in 0..8 { pool.pump(turn); }
    assert_eq!(ran.load(Ordering::SeqCst), 1);
    assert_eq!(pool.try_cooperative_snapshot().unwrap().selected_by_lane[Lane::Maintenance.index()], 1);
    pool.shutdown();
}
