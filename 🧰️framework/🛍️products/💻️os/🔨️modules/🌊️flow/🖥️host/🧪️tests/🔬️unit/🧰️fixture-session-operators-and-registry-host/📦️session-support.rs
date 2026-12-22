const FIXTURE_SESSION_GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
/// 🧊️ Runs one turn-less fixture step inside an owner-less retirement-pump turn; a fixture grant that does not admit its quote is a test fault.
fn funded<R>(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{
    semio_os_flow_host_core::cold_effect(grant,run).expect("original fixture turn").expect("original fixture quote admitted")
}
/// 🎟️ One funded original job turn's Work loan snapshot, lent to the history of every fixture host that records edits; the snapshot aliases its caller's cancellation, so the fixture caller outlives it unretired for the test process.
fn original_history_work()->semio_framework_job::NativeEncoderWork{
    const FUEL:u64=1<<40;
    let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<31,maximum_release_bytes:1<<31,maximum_depth:256};
    let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(1),semio_framework_job::Generation(1),stock,||Some(0),FUEL,FUEL);
    let mut work=None;
    caller.turn(stock,|cx|{let(fuel,deadline)=(cx.fuel_remaining().min(FUEL),cx.original_absolute_deadline_us());cx.with_original_work_loan(fuel,deadline,|loaned|{work=Some(loaned.native_encoder_work());Ok(())})}).expect("funded original fixture turn");
    std::mem::forget(caller);
    work.expect("the fixture turn lent its Work")
}
fn with_history_work(mut host:FlowHost)->FlowHost{host.lend_history_work(original_history_work());host}
fn settle_baseline(host:&mut FlowHost){
    for _ in 0..1_000_000{
        if host.baseline_publication_terminal_is_empty(){return}
        let demand=host.next_baseline_publication_demands(FIXTURE_SESSION_GRANT.maximum_copy_bytes).unwrap();
        funded(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:FIXTURE_SESSION_GRANT.maximum_copy_bytes.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth},|effect|host.baseline_publication_step(effect)).unwrap();
    }
    panic!("original fixture baseline publication stalled");
}
fn prepare_fixture_window(session:&mut FlowEvalSession){
    for _ in 0..1000{let step=session.prepare_window_tick_latch("preview-1",FIXTURE_SESSION_GRANT).unwrap();if matches!(step,RetainedCloneStep::Complete(_)){return}}
    panic!("original fixture window preparation stalled");
}
