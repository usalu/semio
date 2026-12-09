/// 🎰️ Map host slot, foreign anchor and carrier laws: the fixed host slot and its cancellation, the foreign anchor refusal and the json and byte carrier preservation.

#[semio_framework_async_macros::async_test]
async fn durable_map_fixed_host_slot_retains_every_live_owner_across_request_error_until_terminal_handoff() {
    let (parent, drawing, value) = owned_three_stores().await;
    let coordinator = bound_three(&parent, &drawing, &value).begin_retained_commit().expect("Store creates one retained Map coordinator before mounting any request-facing turn");
    let state = Arc::new(std::sync::Mutex::new(FakeJournalState::default()));
    let sink = Box::new(FakeJournalSink { resolution: FakeJournalResolution::ErrorThenCommit, state: Arc::clone(&state) });
    let sink_identity = (&*sink as *const FakeJournalSink).cast::<()>() as usize;
    let mut host = coordinator.mount_map(parent, drawing, value, sink);
    let grant = copy_grant(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES);
    let mut observed_uncertain_error = false;
    let mut observed_committed = false;
    for _ in 0..4096 {
        let request_observation = receive_turn(|receiving| host.advance(grant, receiving));
        match request_observation {
            Err(DurableOwnedGroupDecisionError::Codec(error)) if error == "uncertain sync result" => {
                observed_uncertain_error = true;
                assert_eq!(host.phase(), Some(DurableOwnedThreeStoreCommitPhaseV1::Journal));
                let snapshot = host.capture_snapshot().expect("dropped request observation leaves the fixed host's coherent Map read retained");
                assert_eq!([snapshot.parent.n, snapshot.drawing.n, snapshot.value.n], [Some(0), Some(0), Some(0)]);
            }
            Ok(DurableOwnedThreeStoreCommitAdvanceV1::AwaitingAck) => {
                observed_committed = true;
                let snapshot = host.capture_snapshot().expect("mounted committed observation retains one coherent Map read");
                assert_eq!([snapshot.parent.n, snapshot.drawing.n, snapshot.value.n], [Some(7), Some(11), Some(13)]);
                let original = host.acknowledgement_receipt().expect("host retains its original receipt");
                let pointers = (original.anchor_sha256.as_ptr(), original.decision_sha256.as_ptr());
                let demand = semio_os_store_durable_group_commit::DurableOwnedMapCommitHostV1::<DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation>::acknowledgement_receipt_handoff_demand();
                let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant);
                let mut receipt = None;
                let short = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
                let denied = receiving.receive_with_work(|native| native.with_effect(short, 2, |_, effect| host.take_acknowledgement_receipt_into(&mut receipt, effect))).unwrap().unwrap().unwrap();
                assert!(denied.is_none() && receipt.is_none() && host.acknowledgement_receipt().is_some());
                let progress = receiving.receive_with_work(|native| native.with_effect(grant, 2, |_, effect| host.take_acknowledgement_receipt_into(&mut receipt, effect))).unwrap().unwrap().unwrap().unwrap();
                assert_eq!(progress.copied_bytes, demand.copy_bytes);
                assert_eq!((receipt.as_ref().unwrap().receipt().anchor_sha256.as_ptr(), receipt.as_ref().unwrap().receipt().decision_sha256.as_ptr()), pointers);
                assert!(host.acknowledgement_receipt().is_none());
                assert!(!host.acknowledge());
                let demand = semio_os_store_durable_group_commit::DurableOwnedMapCommitHostV1::<DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation>::acknowledgement_handoff_demand();
                let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant);
                let mut accepted = None;
                let short = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
                let denied = receiving.receive_with_work(|native| native.with_effect(short, 1, |_, effect| host.acknowledge_handoff_into(&mut receipt, &mut accepted, effect))).unwrap().unwrap().unwrap();
                assert!(denied.is_none() && receipt.is_some() && accepted.is_none());
                receiving.receive_with_work(|native| native.with_effect(grant, 1, |_, effect| host.acknowledge_handoff_into(&mut receipt, &mut accepted, effect))).unwrap().unwrap().unwrap().expect("paid original acknowledgement");
                let original = accepted.expect("acknowledgement writes the original receipt");
                assert_eq!((original.anchor_sha256.as_ptr(), original.decision_sha256.as_ptr()), pointers);
            }
            Ok(DurableOwnedThreeStoreCommitAdvanceV1::Complete) => break,
            Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(_) | DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(_, _) | DurableOwnedThreeStoreCommitAdvanceV1::Blocked) => {}
            Err(error) => panic!("mounted Map operation returned an unexpected terminal error: {error}"),
        }
    }
    assert!(observed_uncertain_error && observed_committed);
    let demand = semio_os_store_durable_group_commit::DurableOwnedMapCommitHostV1::<DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation>::terminal_owners_handoff_demand();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
    let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant);
    let mut output = None;
    let zero_work = receiving.receive_with_work(|native| native.with_effect(grant, 0, |_, effect| host.take_terminal_owners_into(&mut output, effect))).expect("original zero-Work quote").expect("physical effect").expect("zero-Work handoff");
    assert!(zero_work.is_none() && output.is_none() && !host.terminal_is_empty());
    let short = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
    let denied = receiving.receive_with_work(|native| native.with_effect(short, 1, |_, effect| host.take_terminal_owners_into(&mut output, effect))).expect("original Work quote").expect("physical effect").expect("short handoff");
    assert!(denied.is_none() && output.is_none() && !host.terminal_is_empty());
    let receipt = receiving.receive_with_work(|native| native.with_effect(grant, 1, |_, effect| host.take_terminal_owners_into(&mut output, effect))).expect("original Work quote").expect("physical effect").expect("funded handoff").expect("terminal handoff admitted");
    assert_eq!(receipt.copied_bytes, demand.copy_bytes);
    assert_eq!(receipt.retained_capacity_bytes, 0);
    assert_eq!(receipt.released_bytes, 0);
    let owners = output.expect("terminal Map host writes all original owners into the caller slot");
    assert_eq!((&*owners.sink as *const dyn DurableOwnedGroupJournalSinkV1).cast::<()>() as usize, sink_identity);
    assert!(host.terminal_is_empty());
    assert!(host.take_terminal_owners().is_none());
    let DurableOwnedMapCommitOwnersV1 { mut parent, mut drawing, mut value, sink } = owners;
    drop(sink);
    {
        let journal = state.lock().unwrap();
        assert_eq!((journal.begins, journal.advances, journal.close_count), (1, 3, 1));
    }
    close_demo_artifact_store(&mut value);
    close_demo_artifact_store(&mut drawing);
    close_demo_artifact_store(&mut parent);
}

#[semio_framework_async_macros::async_test]
async fn durable_map_fixed_host_slot_cancellation_after_uncertain_io_waits_for_trusted_absence() {
    let (parent, drawing, value) = owned_three_stores().await;
    let coordinator = bound_three(&parent, &drawing, &value).begin_retained_commit().expect("Store creates one retained Map coordinator before mounting any request-facing turn");
    let state = Arc::new(std::sync::Mutex::new(FakeJournalState::default()));
    let sink = Box::new(FakeJournalSink { resolution: FakeJournalResolution::ErrorThenAbsentAfterCancel, state: Arc::clone(&state) });
    let mut host = coordinator.mount_map(parent, drawing, value, sink);
    let grant = copy_grant(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES);
    let mut dropped_uncertain_request = false;
    for _ in 0..4096 {
        match receive_turn(|receiving| host.advance(grant, receiving)) {
            Err(DurableOwnedGroupDecisionError::Codec(error)) if error == "uncertain sync result" => {
                dropped_uncertain_request = true;
                assert_eq!(host.phase(), Some(DurableOwnedThreeStoreCommitPhaseV1::Journal));
                assert!(host.cancel());
                let snapshot = host.capture_snapshot().expect("uncertain cancellation retains one all-old Map snapshot");
                assert_eq!([snapshot.parent.n, snapshot.drawing.n, snapshot.value.n], [Some(0), Some(0), Some(0)]);
            }
            Ok(DurableOwnedThreeStoreCommitAdvanceV1::Complete) => break,
            Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(_) | DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(_, _) | DurableOwnedThreeStoreCommitAdvanceV1::Blocked) => {}
            Ok(DurableOwnedThreeStoreCommitAdvanceV1::AwaitingAck) => panic!("trusted absence cannot produce a commit acknowledgement"),
            Err(error) => panic!("fixed Map host returned an unexpected cancellation error: {error}"),
        }
    }
    assert!(dropped_uncertain_request);
    let owners = host.take_terminal_owners().expect("trusted absence terminates the fixed host before owner handoff");
    assert!(host.terminal_is_empty());
    let DurableOwnedMapCommitOwnersV1 { mut parent, mut drawing, mut value, sink } = owners;
    drop(sink);
    assert_eq!([parent.generation(), drawing.generation(), value.generation()], [0, 0, 0]);
    assert_eq!([parent.applied_edit_ids().len(), drawing.applied_edit_ids().len(), value.applied_edit_ids().len()], [0, 0, 0]);
    {
        let journal = state.lock().unwrap();
        assert_eq!((journal.begins, journal.advances, journal.close_count), (1, 3, 1));
        assert!(journal.cancelled);
    }
    close_demo_artifact_store(&mut value);
    close_demo_artifact_store(&mut drawing);
    close_demo_artifact_store(&mut parent);
}

#[semio_framework_async_macros::async_test]
async fn durable_store_group_rejects_foreign_anchor_receipt_before_visibility_and_aborts_only_after_absence() {
    let (mut parent, mut drawing, mut value) = owned_three_stores().await;
    let mut coordinator = bound_three(&parent, &drawing, &value).begin_retained_commit().expect("Store creates one retained group coordinator");
    let state = Arc::new(std::sync::Mutex::new(FakeJournalState::default()));
    let mut sink = FakeJournalSink { resolution: FakeJournalResolution::WrongAnchorThenAbsentAfterCancel, state: Arc::clone(&state) };
    let grant = copy_grant(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES);
    while coordinator.phase() != DurableOwnedThreeStoreCommitPhaseV1::Journal {
        receive_turn(|receiving| coordinator.advance(&mut parent, &mut drawing, &mut value, &mut sink, grant, receiving)).expect("pre-journal stage");
    }
    receive_turn(|receiving| coordinator.advance(&mut parent, &mut drawing, &mut value, &mut sink, grant, receiving)).expect("journal first pending turn");
    receive_turn(|receiving| coordinator.advance(&mut parent, &mut drawing, &mut value, &mut sink, grant, receiving)).expect("foreign receipt remains resident before paid validation");
    let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant.retained_grant());
    assert!(matches!(receiving.receive_with_work(|receiving| coordinator.advance(&mut parent, &mut drawing, &mut value, &mut sink, grant, receiving)), Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(DurableOwnedThreeStoreCommitPhaseV1::Journal, _))));
    assert_eq!(receiving.receive_with_work(|receiving| coordinator.advance(&mut parent, &mut drawing, &mut value, &mut sink, grant, receiving)), Err(DurableOwnedGroupDecisionError::InvalidHash));
    assert_eq!(coordinator.phase(), DurableOwnedThreeStoreCommitPhaseV1::Journal);
    let pending = capture_store_owned_three_snapshot(&parent, &drawing, &value).expect("foreign receipt cannot flip visibility");
    assert_eq!([pending.parent.n, pending.drawing.n, pending.value.n], [Some(0), Some(0), Some(0)]);
    assert!(coordinator.cancel());
    let mut invalid_receipt_released = 0;
    for _ in 0..4096 {
        let step = receiving.receive_with_work(|receiving| coordinator.advance(&mut parent, &mut drawing, &mut value, &mut sink, grant, receiving)).expect("trusted absence cleanup turn");
        if let DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(DurableOwnedThreeStoreCommitPhaseV1::Journal, progress) = step { invalid_receipt_released += progress.released_bytes; }
        if coordinator.terminal_is_empty() {
            break;
        }
    }
    assert!(coordinator.terminal_is_empty());
    assert_eq!(invalid_receipt_released, 128, "both original invalid receipt digest allocations retire exactly once");
    let journal = state.lock().unwrap();
    assert_eq!((journal.begins, journal.advances, journal.close_count), (1, 3, 1));
    drop(journal);
    close_demo_artifact_store(&mut value);
    close_demo_artifact_store(&mut drawing);
    close_demo_artifact_store(&mut parent);
}

#[test]
fn durable_json_carriers_preserve_numeric_kinds_and_reject_control_and_resource_excess() {
    let fixture = fixture();
    let numeric = DslValue::Object(vec![("u64".into(), DslValue::uint(u64::MAX)), ("i64".into(), DslValue::int(i64::MIN)), ("float".into(), DslValue::float(1.5))]);
    let encoded = semio_framework_pack_json::to_json_string(&numeric);
    for row in fixture["carrier"]["numericCases"].as_array().unwrap() {
        assert!(encoded.contains(row["canonical"].as_str().unwrap()));
    }
    let decoded: DslValue = parse_canonical_json_value(encoded.as_bytes()).expect("typed canonical JSON preserves numeric tags and extrema");
    assert_eq!(decoded, numeric);
    let clock = HybridLogicalTimestamp { actor: u64::MAX, physical_ms: u64::MAX, logical: u64::MAX };
    let clock_json = semio_framework_pack_json::to_json_string(&clock);
    assert!(clock_json.matches("18446744073709551615").count() == 3);
    assert_eq!(parse_canonical_json_value::<HybridLogicalTimestamp>(clock_json.as_bytes()).unwrap(), clock);

    let control = fixture["carrier"]["escapedControlIdentity"].as_str().unwrap();
    assert!(!valid_identity(control));
    let raw_control = b"\"map\0x\"";
    assert_eq!(validate_json_budget(raw_control), Err(DurableOwnedGroupDecisionError::NonCanonical));
    let over_depth = format!("{}0{}", "[".repeat(DURABLE_OWNED_GROUP_JSON_MAX_DEPTH + 1), "]".repeat(DURABLE_OWNED_GROUP_JSON_MAX_DEPTH + 1));
    assert_eq!(validate_json_budget(over_depth.as_bytes()), Err(DurableOwnedGroupDecisionError::InvalidOutcome));
    let over_items = format!("[{}]", std::iter::repeat_n("0", DURABLE_OWNED_GROUP_JSON_MAX_ITEMS + 1).collect::<Vec<_>>().join(","));
    assert!(over_items.len() <= DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES);
    assert_eq!(validate_json_budget(over_items.as_bytes()), Err(DurableOwnedGroupDecisionError::InvalidOutcome));
}

#[test]
fn durable_decision_rejects_deflate_expansion_before_document_body_allocation() {
    let decision = decision();
    let envelope = semio_os_semio::SemioEnvelope::from_envelope_id(<DurableOwnedThreeMemberDecisionV1 as ArtifactDsl>::envelope_id(), semio_os_semio::Component::Pack, 1).unwrap();
    let mut expanded_record = decision.__dsl_to_record();
    expanded_record.fields.insert(u16::MAX, FieldValue::Bytes64(semio_framework_dsl_record::RecordBytes::try_from_slice(&vec![0u8; DURABLE_OWNED_GROUP_EVENT_MAX_BYTES + 1]).unwrap()));
    let mut expanded_options = PackEncodeOptions::default();
    expanded_options.chunk_threshold = u64::MAX;
    expanded_options.frame_size = u64::MAX;
    let expanded_inner = pack_rt::encode_document(&DurableOwnedThreeMemberDecisionV1::__dsl_spec(), &expanded_record, &expanded_options).unwrap();
    let expanded = semio_os_semio::wrap_binary(&envelope, &expanded_inner);
    assert!(expanded.len() <= DURABLE_OWNED_GROUP_EVENT_MAX_BYTES);
    assert_eq!(DurableOwnedThreeMemberDecisionV1::decode_canonical_pack(&expanded), Err(DurableOwnedGroupDecisionError::EventTooLarge));

    let mut framed_options = PackEncodeOptions::default();
    framed_options.frame_size = 64;
    let framed_inner = pack_rt::encode_document(&DurableOwnedThreeMemberDecisionV1::__dsl_spec(), &decision.__dsl_to_record(), &framed_options).unwrap();
    let framed = semio_os_semio::wrap_binary(&envelope, &framed_inner);
    assert!(framed.len() <= DURABLE_OWNED_GROUP_EVENT_MAX_BYTES);
    assert_eq!(DurableOwnedThreeMemberDecisionV1::decode_canonical_pack(&framed), Err(DurableOwnedGroupDecisionError::NonCanonical));
}

#[test]
fn durable_byte_carriers_preserve_octets_under_the_declared_ownership_ceiling() {
    let fixture = fixture();
    let contract = &fixture["recoveryOctets"];
    for binding in contract["bindings"].as_array().unwrap() {
        let spec = match binding["record"].as_str().unwrap() {
            "unbound" => DurableUnboundOneItemOutcomeV1::__dsl_spec(),
            "bound" => DurableBoundOneItemOutcomeV1::__dsl_spec(),
            _ => panic!("unknown recovery record"),
        };
        for key in binding["fields"].as_array().unwrap() {
            let field = spec.fields.iter().find(|field| field.key == key.as_str().unwrap()).unwrap();
            assert!(matches!(field.shape, Shape::Bytes64), "{} must retain octets", field.key);
        }
    }
    let options = PackDecodeOptions {
        verification: PackVerificationLevel::Full,
        preserve_unknown: false,
        limits: semio_os_pack::PackLimits {
            max_file_len: DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES as u64,
            max_segment_len: DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES as u64,
            max_symbols: 128,
            max_depth: 32,
            max_items: DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES as u64,
            max_total_alloc: contract["ownershipBytes"].as_u64().unwrap(),
        },
    };
    for case in contract["cases"].as_array().unwrap() {
        let octets: Vec<u8> = case["octets"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let bytes = octets.repeat(case["repeat"].as_u64().unwrap() as usize);
        assert_eq!(bytes.len() as u64, case["length"].as_u64().unwrap());
        assert_eq!(semio_framework_hash::sha256_hex(&bytes), case["sha256"].as_str().unwrap());
        assert_eq!(semio_framework_value::bytes::encode_base64(&bytes), case["base64"].as_str().unwrap());
                let mut member = decision().parent;
        member.recovery_pack = bytes.clone();
        let value = ValueToValue::to_value(&member);
        let DslValue::Object(fields) = &value else { panic!("member retains its finite original fields"); };
        let recovery = fields.iter().find(|(key, _)| key == "recoveryPack").unwrap();
        assert!(matches!(&recovery.1, DslValue::Bytes(octets) if octets == &bytes));
        let (view, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| DslField::projection_view(&member, &[6]).unwrap());
        assert!(matches!(view, semio_framework_dsl_record::native_encoding::FieldProjectionView::IntrinsicBytes(octets) if octets.as_ptr() == member.recovery_pack.as_ptr() && octets.len() == bytes.len()));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert_eq!(<DurableOwnedGroupMemberV1 as semio_framework_value::FromValue>::from_value(value).unwrap(), member);
let unbound = DurableUnboundOneItemOutcomeV1 {
            schema: DURABLE_OWNED_GROUP_UNBOUND_OUTCOME_SCHEMA_V1.into(),
            recovery_schema: PARENT_RECOVERY_SCHEMA.into(),
            operation: 101,
            base_generation: 7,
            base_revision: [0; 32],
            base_applied_edit_count: 1,
            next_sequence_number: 11,
            next_clock_canonical_json: bytes.clone(),
            actor: "owner".into(),
            edit_without_group_canonical_json: bytes.clone(),
            post_snapshot_pack: bytes.clone(),
        };
        let bound = DurableBoundOneItemOutcomeV1 {
            schema: DURABLE_OWNED_GROUP_BOUND_OUTCOME_SCHEMA_V1.into(),
            recovery_schema: PARENT_RECOVERY_SCHEMA.into(),
            operation: 101,
            base_generation: 7,
            base_revision: [0; 32],
            base_applied_edit_count: 1,
            next_sequence_number: 11,
            next_clock_canonical_json: bytes.clone(),
            actor: "owner".into(),
            group_id: "0".repeat(64),
            edit_canonical_json: bytes.clone(),
            post_snapshot_pack: bytes.clone(),
            edit_digest: [0; 32],
            post_generation: 8,
            post_revision: [0; 32],
        };
        for (binding, spec, record) in [(&contract["bindings"][0], DurableUnboundOneItemOutcomeV1::__dsl_spec(), unbound.__dsl_to_record()), (&contract["bindings"][1], DurableBoundOneItemOutcomeV1::__dsl_spec(), bound.__dsl_to_record())] {
            for key in binding["fields"].as_array().unwrap() {
                let field = spec.fields.iter().find(|field| field.key == key.as_str().unwrap()).unwrap();
                assert_eq!(record.get(field.id), Some(&FieldValue::Bytes64(semio_framework_dsl_record::RecordBytes::try_from_slice(&bytes).unwrap())));
            }
        }
        let unbound_pack = unbound.encode_pack();
        let bound_pack = bound.encode_pack();
        let (decoded_unbound, unbound_requested) = semio_framework_trace_memory_testing::observe(|| DurableUnboundOneItemOutcomeV1::decode_pack_with(&unbound_pack, &options).unwrap());
        let (decoded_bound, bound_requested) = semio_framework_trace_memory_testing::observe(|| DurableBoundOneItemOutcomeV1::decode_pack_with(&bound_pack, &options).unwrap());
        assert_eq!(decoded_unbound, unbound);
        assert_eq!(decoded_bound, bound);
        assert!(unbound_requested <= options.limits.max_total_alloc as usize);
        assert!(bound_requested <= options.limits.max_total_alloc as usize);
    }
}
