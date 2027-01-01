/// 📏️ The real shard parks one original range and resumes only on its exact receipt.
#[semio_framework_async_macros::async_test]
async fn original_range_receipts_resume_the_real_shard_without_duplicate_effects() {
    use semio_framework::kernel::RequestId;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎟️grant/📨️event/range-source.json")).unwrap();
    for accepted in [false, true] {
        let mock = Arc::new(MockGuestRuntime::new().await);
        let actor = ActorId(if accepted { 81 } else { 82 });
        let package = PackageRef { package: PackageId("range-test".to_string()), hash: PackageHash([9; 32]) };
        let compiled = mock.compile(&package, &[]).await.unwrap();
        let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 262144, maximum_release_bytes: 1048576, maximum_depth: 256 }, 100000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.unwrap();
        let mut turn = MockGuestRuntime::idle_turn(original_retained_turn()).await;
        turn.effects.push(Effect::CurrentByteRange { req: RequestId(fixture["request"].as_u64().unwrap()), operation: fixture["operation"].as_u64().unwrap(), generation: fixture["generation"].as_u64().unwrap(), revision: [fixture["revisionByte"].as_u64().unwrap() as u8; 32], url: fixture["url"].as_str().unwrap().into(), offset: fixture["offset"].as_u64().unwrap(), length: fixture["length"].as_u64().unwrap() as u32 });
        mock.script_turn(actor, turn).await;
        let (transport, probe) = LoopbackTransport::paired().await;
        let mut kernel = KernelDriver::new(probe);
        kernel.event(actor, 1, &fixture_instance_close_event()).await;
        let mut shard = ShardLoop::new(Arc::new(GuestRuntimes::Mock(mock)), ShardTransports::Loopback(transport), semio_plugin_host_shard::test_identity_issuer()).await;
        shard.enable_test_original_range();
        shard.register(actor, instance);
        let first = kernel.pump(&mut shard).await.expect("range reaches its fixed packet");
        let ShardOutcome::OriginalRange { actor: owner, input, receiving_sequence, bytes, .. } = first.terminal() else { panic!("expected a parked range") };
        assert_eq!(*owner, actor.0);
        let expected = fixture["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
        assert_eq!(bytes.as_slice(), expected);
        let receipt = ShardFrame::RangeReceived { actor, input: *input, receiving_sequence: *receiving_sequence, spent: Default::default(), work_units_spent: 0, accepted };
        let mut wire = Vec::new(); receipt.pack_encode(&mut wire).await.unwrap(); kernel.push(wire).await;
        let resumed = kernel.pump(&mut shard).await.expect("receipt resumes the actor");
        let ShardOutcome::Turn { result, .. } = resumed.terminal() else { panic!("expected the completed original turn") };
        let effects: Vec<Effect> = serde_json::from_slice(&result.effects).unwrap();
        assert_eq!(effects.iter().filter(|effect| matches!(effect, Effect::CurrentByteRange { .. })).count(), usize::from(!accepted));
        assert!(!resumed.outcomes.iter().any(|outcome| matches!(outcome, ShardOutcome::OriginalRange { .. })));
    }
}

/// 📏 Refuses a positive test receipt when no exact fixed owner is parked.
#[semio_framework_async_macros::async_test]
async fn fixed_range_receipt_requires_the_exact_parked_wire() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let (transport, _) = LoopbackTransport::paired().await;
    let mut shard = ShardLoop::new(Arc::new(GuestRuntimes::Mock(mock)), ShardTransports::Loopback(transport), semio_plugin_host_shard::test_identity_issuer()).await;
    assert!(!shard.fixed_native_range_occupied());
    assert!(shard.fixed_native_range_resumable());
    assert!(!shard.apply_test_fixed_native_range_receipt(ActorId(41), original_retained_turn(), 1, Default::default(), 0, true));
    assert!(!shard.fixed_native_range_occupied());
    assert!(shard.fixed_native_range_resumable());
}
