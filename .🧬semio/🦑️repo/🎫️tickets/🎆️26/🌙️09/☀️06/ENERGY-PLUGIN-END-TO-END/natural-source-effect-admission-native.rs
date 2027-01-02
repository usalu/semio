#[test]
fn native_effect_receives_only_its_original_source_turn() {
    let stock = super::transport_tests::bank();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7686), Generation(3), stock, || Some(0), 1000000, 10000);
    caller.retain_dispatch().unwrap();
    let mut source = OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy { maximum_owned_bytes: 0 });
    for _ in 0..64 { if caller.turn(stock, |cx| source.admit_step(cx)).unwrap() { break; } }
    let received = caller.turn(stock, |cx| {
        let expected = cx.original_source_turn_identity().unwrap();
        source.receive_effect_step(cx, |_, effect| {
            assert_eq!(effect.work_source_turn(), Some(expected));
            assert!(effect.performed(1).unwrap());
            OriginalNativeDecodeIssued::<(), ValueError> { value: Ok(()), grant: effect.grant(), progress: Default::default(), work: 1 }
        })
    }).unwrap().unwrap();
    assert!(received.value.is_ok());
    assert!(received.receiving_refusal.is_none());
    assert_eq!(received.work, 1);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(7686), Generation(3), stock, || Some(0), 1000000, 10000);
    foreign.retain_dispatch().unwrap();
    assert!(foreign.turn(stock, |cx| source.receive_effect_step(cx, |_, _| -> OriginalNativeDecodeIssued<(), ValueError> { panic!("foreign Source reached effect") })).is_err());
    foreign.retire(stock);
    caller.cancel().cancel_now();
    assert!(caller.turn(stock, |cx| source.receive_effect_step(cx, |_, _| -> OriginalNativeDecodeIssued<(), ValueError> { panic!("cancelled Source reached effect") })).unwrap().is_none());
    for _ in 0..65536 { if source.terminal_is_empty() { break; } caller.turn(stock, |cx| cx.with_original_retirement(|cx| source.close_step(cx).map(|_| ()))).unwrap(); }
    assert!(source.terminal_is_empty());
    caller.retire(stock);
}
