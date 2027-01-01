/// 🧵️ Drives the fixed original range and both receipts through the native worker-pool executor.
#[semio_framework_async_macros::async_test]
async fn worker_executor_parks_and_resumes_original_range_receipts() {
    use semio_framework::kernel::RequestId;
    use semio_plugin_host_shard::ShardFrame;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎟️grant/📨️event/range-source.json")).unwrap();
    for accepted in [false, true] {
        let mock = Arc::new(MockGuestRuntime::new().await);
        let actor = ActorId(if accepted { 181 } else { 182 });
        let package = PackageRef { package: PackageId("range-worker".into()), hash: PackageHash([29; 32]) };
        let compiled = mock.compile(&package, &[]).await.unwrap();
        let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 32768, maximum_capacity_bytes: 262144, maximum_release_bytes: 1048576, maximum_depth: 256 }, 100000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.unwrap();
        let mut turn = MockGuestRuntime::idle_turn(original_retained_turn()).await;
        turn.effects.push(Effect::CurrentByteRange { req: RequestId(fixture["request"].as_u64().unwrap()), operation: fixture["operation"].as_u64().unwrap(), generation: fixture["generation"].as_u64().unwrap(), revision: [fixture["revisionByte"].as_u64().unwrap() as u8; 32], url: fixture["url"].as_str().unwrap().into(), offset: fixture["offset"].as_u64().unwrap(), length: fixture["length"].as_u64().unwrap() as u32 });
        mock.script_turn(actor, turn).await;
        let pool = test_pool();
        let outcomes = OutcomeSink::new();
        let executor = ShardExecutor::new(Arc::clone(&pool), Arc::new(GuestRuntimes::Mock(mock)), vec![(actor, instance)], outcomes.clone(), semio_plugin_host_shard::test_identity_issuer()).await;
        assert!(executor.enable_test_original_range_capture());
        let mut kernel = KernelLedgers::new();
        let lane = semio_framework_actor::Lane::Interactive;
        let event = event_input(&mut kernel, actor, lane, 1, &semio_plugin_host_shard::fixture_instance_close_event()).await;
        assert!(matches!(executor.send_frame(event, lane).await, FrameIngress::Admitted));
        let deadline = Instant::now() + Duration::from_secs(10);
        let (raw, first) = loop {
            assert!(!matches!(executor.claim_native_range_frame(|view| view.actor() != actor.0), NativeRangeInspection::Current(_)));
            if let NativeRangeInspection::Current(lease) = executor.claim_native_range_frame(|view| view.actor() == actor.0) {
                assert!(matches!(executor.claim_native_range_frame(|_| true), NativeRangeInspection::Busy));
                let (owner, pointer, offset, source_length, first) = lease.inspect(|view| {
                    let mut cursor = 0;
                    let first = poll_drive_once(ShardOutcome::pack_decode(view.wire(), &mut cursor)).unwrap().unwrap();
                    assert_eq!(cursor, view.wire().len());
                    (view.actor(), view.wire().as_ptr() as usize, view.source().as_ptr() as usize - view.wire().as_ptr() as usize, view.source().len(), first)
                }).unwrap();
                assert_eq!(owner, actor.0);
                assert_eq!(source_length, semio_plugin_host_shard::ORIGINAL_RANGE_SOURCE_BYTES);
                assert!(executor.take_test_range_frame().is_none());
                let ShardOutcome::OriginalRange { actor: owner, input, receiving_sequence, bytes, .. } = &first else { panic!("expected a parked fixed range") };
                assert_eq!(*owner, actor.0);
                let expected = fixture["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
                assert_eq!(bytes.as_slice(), expected);
                let ack = encode_frame(ShardFrame::RangeReceived { actor, input: *input, receiving_sequence: *receiving_sequence, spent: Default::default(), work_units_spent: 0, accepted }).await;
                let mut foreign: [u8; 148] = ack.as_slice().try_into().unwrap();
                foreign[1] ^= 1;
                assert_eq!(lease.test_acknowledgement_status(), None);
                let lease = match lease.take_test_acknowledged() { Ok(_) => panic!("unapplied acknowledgement must retain its frame"), Err(lease) => lease };
                assert!(!lease.apply_test_acknowledgement(&foreign));
                assert_eq!(lease.test_acknowledgement_status(), None);
                assert!(lease.checkout_is_current());
                while !lease.apply_test_acknowledgement(ack.as_slice().try_into().unwrap()) {
                    assert!(Instant::now() < deadline, "exact acknowledgement was not admitted");
                    std::thread::yield_now();
                }
                assert_eq!(lease.test_acknowledgement_status(), Some(accepted));
                assert!(!lease.apply_test_acknowledgement(ack.as_slice().try_into().unwrap()));
                let raw = if accepted {
                    match lease.take_test_acknowledged() { Ok(raw) => raw, Err(_) => panic!("positive acknowledgement must transfer its exact frame") }
                } else {
                    let lease = match lease.take_test_acknowledged() { Ok(_) => panic!("refused acknowledgement must retain its frame"), Err(lease) => lease };
                    assert_eq!(lease.test_acknowledgement_status(), Some(false));
                    lease.return_to_executor();
                    executor.take_test_range_frame().unwrap()
                };
                assert_eq!(raw.as_ptr() as usize, pointer);
                assert_eq!(offset + source_length, raw.len());
                break (raw, first);
            }
            assert!(Instant::now() < deadline, "range frame did not reach the bounded receiver");
            for outcome in outcomes.wait_for(1, Duration::from_millis(10)) {
                let (grant_lane, grant) = kernel.observe(&outcome).await.expect("expected recipient grant");
                assert!(matches!(executor.send_frame(grant, grant_lane).await, FrameIngress::Admitted));
            }
        };
        assert!(!raw.is_empty());
        assert!(matches!(first, ShardOutcome::OriginalRange { .. }));
        let resumed = settle(&mut kernel, std::slice::from_ref(&executor), |_| 0, &outcomes, 1).await;
        let ShardOutcome::Turn { result, .. } = &resumed[0] else { panic!("expected completed original turn") };
        let effects: Vec<Effect> = serde_json::from_slice(&result.effects).unwrap();
        assert_eq!(effects.iter().filter(|effect| matches!(effect, Effect::CurrentByteRange { .. })).count(), usize::from(!accepted));
        pool.shutdown();
    }
}

#[test]
fn received_range_slot_is_bounded_and_returns_the_exact_owner() {
    let mut slot = NativeRangeFrameSlot::default();
    let mut first = Vec::with_capacity(256);
    first.extend_from_slice(&[42; semio_plugin_host_shard::ORIGINAL_RANGE_SOURCE_BYTES]);
    let pointer = first.as_ptr();
    let capacity = first.capacity();
    assert!(slot.offer(first, 7, 11, None).is_ok());
    slot.claimed = true;
    assert!(slot.take().is_none());
    let second = vec![7, 8, 9];
    let rejected_pointer = second.as_ptr();
    let rejected = slot.offer(second, 8, 12, None).unwrap_err();
    assert_eq!(rejected.as_ptr(), rejected_pointer);
    slot.release();
    let frame = slot.take().unwrap();
    assert_eq!(frame.bytes.as_ptr(), pointer);
    assert_eq!(frame.bytes.capacity(), capacity);
    assert_eq!(frame.actor, 7);
    assert_eq!(frame.sequence, 11);
    assert!(slot.take().is_none());
    assert!(slot.offer(rejected, 8, 12, None).is_ok());
}

#[semio_framework_async_macros::async_test]
async fn shared_native_range_fixture_reaches_the_issued_checkout() {
    let mut fixture = crate::testkit::NativeRangeTestFixture::new().await;
    let lease = fixture.claim_range().await.expect("test actor must yield its retained range");
    assert!(lease.checkout_is_current());
    assert_eq!(lease.inspect(|view| view.actor()), Some(fixture.actor().0));
    assert_eq!(lease.issued_input(), Some(fixture.issued_input()));
    let fixture_law: serde_json::Value = serde_json::from_str(include_str!("../../range-testkit.json")).unwrap();
    let expected = fixture_law["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    assert_eq!(lease.inspect(|view| view.source() == expected.as_slice()), Some(true));
    let pointer = lease.inspect(|view| view.wire().as_ptr() as usize);
    drop(lease);
    let lease = fixture.claim_range().await.expect("returning a lease must wake the next receiver");
    assert_eq!(lease.inspect(|view| view.wire().as_ptr() as usize), pointer);
    let input = lease.issued_input().unwrap();
    let sequence = lease.inspect(|view| view.sequence()).unwrap();
    let receipt = encode_frame(semio_plugin_host_shard::ShardFrame::RangeReceived { actor: fixture.actor(), input, receiving_sequence: sequence, spent: Default::default(), work_units_spent: 0, accepted: true }).await;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !lease.apply_test_acknowledgement(receipt.as_slice().try_into().unwrap()) {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    let raw = match lease.take_test_acknowledged() { Ok(raw) => raw, Err(_) => panic!("acknowledged frame") };
    assert!(!raw.is_empty());
    assert!(matches!(fixture.finish().await, ShardOutcome::Turn { .. }));
}

/// 🧷 Drives the direct slot and both receipt dispositions with the fixture's live actor clock.
#[semio_framework_async_macros::async_test]
async fn fixed_native_wire_retires_both_dispositions() {
    for accepted in [false, true] {
        let mut fixture = crate::testkit::NativeRangeTestFixture::new_fixed().await;
        let lease = fixture.claim_range().await.expect("test actor must yield its fixed resident range");
        assert!(lease.test_is_fixed());
        assert_eq!(lease.inspect(|view| view.actor()), Some(fixture.actor().0));
        let input = lease.issued_input().unwrap();
        assert_eq!(input.work.clock_binding, fixture.issued_input().work.clock_binding);
        let sequence = lease.inspect(|view| view.sequence()).unwrap();
        let receipt = encode_frame(semio_plugin_host_shard::ShardFrame::RangeReceived {
            actor: fixture.actor(), input, receiving_sequence: sequence,
            spent: Default::default(), work_units_spent: 0, accepted,
        }).await;
        let deadline = Instant::now() + Duration::from_secs(10);
        while !lease.apply_test_acknowledgement(receipt.as_slice().try_into().unwrap()) {
            assert!(Instant::now() < deadline, "the current fixed Source must receive its receipt");
            assert!(!lease.test_fixed_receipt_failed(), "the fixed Source must preserve receipt conservation");
            std::thread::yield_now();
        }
        assert_eq!(lease.test_acknowledgement_status(), Some(accepted));
        assert!(!lease.apply_test_acknowledgement(receipt.as_slice().try_into().unwrap()));
        assert!(lease.inspect(|view| view.wire().len()).is_none());
        let mut lease = lease;
        loop {
            match lease.release_test_fixed_for_retirement() {
                Ok(()) => break,
                Err(held) => {
                    assert!(Instant::now() < deadline, "the same fixed lease must remain returnable");
                    lease = held;
                    std::thread::yield_now();
                }
            }
        }
        let ShardOutcome::Turn { result, .. } = fixture.finish().await else {
            panic!("fixed retirement must resume the original actor");
        };
        let effects: Vec<Effect> = serde_json::from_slice(&result.effects).unwrap();
        assert_eq!(effects.iter().filter(|effect| matches!(effect, Effect::CurrentByteRange { .. })).count(), usize::from(!accepted));
    }
}


/// ⏳ Keeps the original range effect when the direct producer has no Source clock.
#[semio_framework_async_macros::async_test]
async fn fixed_native_wire_unbound_clock_returns_the_original_effect() {
    let fixture = crate::testkit::NativeRangeTestFixture::new_fixed_without_clock().await;
    let expected_actor = fixture.actor();
    let ShardOutcome::Turn { actor, result, .. } = fixture.finish().await else {
        panic!("the unbound clock must allow the original actor turn to finish");
    };
    assert_eq!(actor, expected_actor);
    let effects: Vec<Effect> = serde_json::from_slice(&result.effects).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("../../range-testkit.json")).unwrap();
    let expected = Effect::CurrentByteRange {
        req: semio_framework::kernel::RequestId(law["request"].as_u64().unwrap()),
        operation: law["operation"].as_u64().unwrap(),
        generation: law["generation"].as_u64().unwrap(),
        revision: [law["revisionByte"].as_u64().unwrap() as u8; 32],
        url: law["url"].as_str().unwrap().into(),
        offset: law["offset"].as_u64().unwrap(),
        length: law["length"].as_u64().unwrap() as u32,
    };
    let mut ranges = effects.iter().filter(|effect| matches!(effect, Effect::CurrentByteRange { .. }));
    assert_eq!(serde_json::to_value(ranges.next().unwrap()).unwrap(), serde_json::to_value(expected).unwrap());
    assert!(ranges.next().is_none());
}
