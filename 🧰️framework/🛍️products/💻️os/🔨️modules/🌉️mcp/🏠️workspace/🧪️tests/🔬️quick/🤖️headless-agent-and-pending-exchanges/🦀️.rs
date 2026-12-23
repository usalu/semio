/// 🤖️ Headless agent and pending exchanges: the headless agent operations, abandoned exchange close, pending response grants and faults, the guest fault wire and the probe codec.

/// 🪟️ LAW: a headless agent keeps every lane of a previewed verb, and a verb whose whole effect is view state is marked
/// for the headless view session instead of being refused.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_headless_agent_keeps_every_lane_and_marks_view_only_verbs() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/view-lane-split.json")).expect("fixture");
    let ops = |lanes: &serde_json::Value| {
        let count = |lane: &str| usize::try_from(lanes[lane].as_u64().expect("lane count")).expect("lane count");
        PreparedOps { document: vec![vec![1]; count("document")], config: vec![vec![2]; count("config")], draft: vec![vec![3]; count("draft")], children: vec![9; count("children")] }
    };
    for row in rows.as_array().expect("rows") {
        let (kept, warnings) = headless_agent_ops(ops(&row["lanes"]));
        assert_eq!(kept, ops(&row["kept"]), "{}", row["id"]);
        let marked: Vec<&str> = warnings.iter().map(|warning| warning.split(':').next().unwrap_or_default()).collect();
        assert_eq!(marked, row["warning"].as_str().into_iter().collect::<Vec<_>>(), "{}", row["id"]);
    }
}

/// 🧹️ LAW: the exchange an abandoned command left on an instance (its wall budget ran out, or its turn faulted and the
/// instance was discarded) is closed before the next command on that instance is admitted — never met by the next
/// command's own turn, which asserted on the seq and took the whole gateway down (live hub coverage, 7800/p33); the
/// command's own exchange is never touched.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn an_abandoned_commands_exchange_is_closed_before_the_next_command_on_its_instance() {
    let driver = |seq: u64| {
        let mut owners = semio_framework::kernel::CommandEnvelopeSet::try_new().expect("envelope set");
        let command = ::semio_framework_async::poll::resolve_ready(store::encode_app_command(&store::AppCommand::ReadDocument { seq })).expect("the command encodes");
        assert!(owners.try_push(semio_framework::kernel::CommandEnvelope { instance: 3, seq, command }).is_ok());
        let Ok(batch) = semio_framework::kernel::CommandBatch::try_new(seq, owners) else { panic!("command batch") };
        semio_framework::kernel::CommandBatchDriver::new(seq, batch)
    };
    let mut exchanges = PendingExchangeRegistry::<1>::new();
    let mut closes = semio_framework::kernel::CommandDriverRegistry::<1>::new();
    closes.insert_admitted(3, 5, driver(5));
    exchanges.insert_admitted(PendingExchange { instance: 3, seq: 5, response: PendingResponsePage::Empty, ingress_fault: None });
    begin_closing_abandoned_exchange(&exchanges, &mut closes, 3, 5).expect("the command's own exchange");
    assert!(closes.is_active(3, 5), "a command's own exchange is never closed");
    begin_closing_abandoned_exchange(&exchanges, &mut closes, 3, 6).expect("an abandoned exchange");
    assert!(!closes.is_active(3, 5), "the abandoned exchange is closing");
    let mut retired = false;
    for _ in 0..64 {
        let (response_complete, _) = exchanges.close_response_step(3, semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
        if !response_complete {
            continue;
        }
        let (complete, _, _) = closes.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
        if complete {
            exchanges.remove(3).expect("the abandoned exchange");
            retired = true;
            break;
        }
    }
    assert!(retired && exchanges.can_insert(3) && closes.can_insert(3), "the next command on the instance is admitted");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn pending_response_close_releases_one_grant_at_a_time() {
    let mut response = PendingResponsePage::Empty;
    response.admit_frame(&vec![7; semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES]);
    assert_eq!(response.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES - 1), (false, semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES - 1));
    assert_eq!(response.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES), (true, 1));
    assert!(response.terminal_is_empty());
}

/// ⚖️ LAW: an answer past the declared host-answer ceiling is a typed fault, a second answer for the
/// same sequence is a typed fault, and a command that settled silently answers a stamped `Done` —
/// the reply-stamp rule the React host applies (`commandIngressNeedsReplyStampV1`), without which
/// every verb whose guest has nothing to say would hang on an answer that is never coming.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn pending_response_faults_oversize_and_duplicate_and_stamps_a_silent_settlement() {
    let mut oversized = PendingResponsePage::Empty;
    oversized.admit_frame(&vec![1; semio_framework::kernel::COMMAND_MAXIMUM_BYTES + 1]);
    let refused = semio_os_mcp_port::channel_port::map_fault(&oversized.take(9).unwrap_err());
    assert_eq!(refused.code, semio_os_mcp_foundation::errors::GatewayErrorCode::BudgetExceeded);
    assert_eq!(refused.details["limitBytes"], semio_framework::kernel::COMMAND_MAXIMUM_BYTES);
    let mut duplicate = PendingResponsePage::Empty;
    duplicate.admit_frame(&[2]);
    duplicate.admit_frame(&[3]);
    assert!(duplicate.take(10).unwrap_err().message.contains("more than one frame"));
    let mut silent = PendingResponsePage::Empty;
    silent.stamp_settled();
    assert_eq!(silent.take(11).expect("a settled command answers"), store::AppFrame::Done { in_reply_to: 11 });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_fault_wire_decodes_through_the_first_party_value_codec() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️first-party-codecs.json")).expect("language-neutral codec fixture parses");
    let wire = semio_framework_value::DslValue::from(&fixture["guestFault"]["wire"]);
    let fault = decode_guest_fault(&store::pack_rt::encode_wire_value(&wire));
    assert_eq!(fault.code, fixture["guestFault"]["expected"]["code"].as_str().expect("fixture fault code"));
    assert_eq!(fault.message, fixture["guestFault"]["expected"]["message"].as_str().expect("fixture fault message"));
}

/// 🧯️ LAW: the canonical Diagnostic fault JSON a guest reports decodes to its own code and message, and bytes that are neither it
/// nor a pack value surface their length and head, never a bare byte count.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_fault_decodes_the_canonical_diagnostic_json_and_names_undecodable_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️first-party-codecs.json")).expect("language-neutral codec fixture parses");
    let canonical = &fixture["guestFault"]["canonical"];
    let code = canonical["code"].as_str().expect("fixture fault code");
    let message = canonical["message"].as_str().expect("fixture fault message");
    let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    let fault = decode_guest_fault(&wire);
    assert_eq!((fault.code.as_str(), fault.message.as_str()), (code, message));
    let undecodable = &fixture["guestFault"]["undecodable"];
    let bytes: Vec<u8> = (0..undecodable["bytesHex"].as_str().expect("fixture bytes").len()).step_by(2).map(|at| u8::from_str_radix(&undecodable["bytesHex"].as_str().expect("fixture bytes")[at..at + 2], 16).expect("hex byte")).collect();
    let fault = decode_guest_fault(&bytes);
    assert_eq!(fault.code, undecodable["expectedCode"].as_str().expect("fixture code"));
    for needle in undecodable["expectedMessageContains"].as_array().expect("fixture needles") {
        assert!(fault.message.contains(needle.as_str().expect("needle")), "{}", fault.message);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn activation_preserves_the_channel_fault_on_the_gateway_wire() {
    use semio_framework_value::ToValue as _;
    use semio_os_mcp_plugin_runtime::compiled_components::activation_fault;

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️first-party-codecs.json")).expect("language-neutral fault fixture parses");
    for case in fixture["activationFaults"].as_array().expect("activation fault cases") {
        let fault = Fault {
            code: case["fault"]["code"].as_str().expect("channel fault code").to_string(),
            message: case["fault"]["message"].as_str().expect("channel fault message").to_string(),
        };
        let actual = activation_fault(fault);
        assert_eq!(serde_json::Value::from(actual.to_value()), case["wire"]);
        assert_eq!(serde_json::to_value(actual).expect("serde fault oracle"), case["wire"]);
    }
}

/// 🪲️ Regression law for the two-frame `to_value` → `to_dsl_value` → `to_value` recursion that
/// aborted every probe-committing test with `fatal runtime error: stack overflow`: reaching an
/// assertion at all proves the cycle is gone, and the fixture pins the exact wire shape so the
/// cure cannot silently change the encoding. `serde_json` is the independent third-party oracle
/// — the first-party `ToValue` tree must equal what it serializes for the same values.
#[test]
fn probe_codec_encodes_the_fixture_shape_and_agrees_with_the_third_party_serializer() {
    use semio_framework_value::{FromValue as _, ToValue as _};
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️first-party-codecs.json")).expect("language-neutral codec fixture parses");
    let probe = &fixture["probeCodec"];
    let value = probe["value"].clone();
    let snapshot = ProbeSnapshot(value.clone().into());
    let diff = ProbeDiff(value.clone().into());
    let mutation = ProbeMutation::SetValue(value.clone().into());

    assert_eq!(serde_json::Value::from(snapshot.to_value()), probe["snapshotEncoding"]);
    assert_eq!(serde_json::Value::from(diff.to_value()), probe["diffEncoding"]);
    assert_eq!(serde_json::Value::from(mutation.to_value()), probe["mutationEncoding"]);
    assert_eq!(serde_json::to_value(&snapshot).expect("serde oracle"), probe["snapshotEncoding"]);
    assert_eq!(serde_json::to_value(&diff).expect("serde oracle"), probe["diffEncoding"]);
    assert_eq!(serde_json::to_value(&mutation).expect("serde oracle"), probe["mutationEncoding"]);

    assert_eq!(ProbeSnapshot::from_value(snapshot.to_value()).expect("snapshot round trip"), snapshot);
    assert_eq!(ProbeDiff::from_value(diff.to_value()).expect("diff round trip"), diff);
    assert_eq!(ProbeMutation::from_value(mutation.to_value()).expect("mutation round trip"), mutation);

    for rejected in probe["rejectedMutationEncodings"].as_array().expect("fixture rejection cases") {
        assert!(ProbeMutation::from_value(semio_framework_value::DslValue::from(rejected)).is_err(), "must reject {rejected}");
    }
}

/// 🔚️ LAW: however a command ends (its turn refused or trapped, the call cancelled or out of time, its guest dropped), the
/// one command slot is free again for the next command, on the same instance and on another one, 100 times each in a row.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn every_ending_frees_the_one_command_slot() {
    let driver = |instance: u32, seq: u64| {
        let mut owners = semio_framework::kernel::CommandEnvelopeSet::try_new().expect("envelope set");
        let command = ::semio_framework_async::poll::resolve_ready(store::encode_app_command(&store::AppCommand::ReadDocument { seq })).expect("the command encodes");
        assert!(owners.try_push(semio_framework::kernel::CommandEnvelope { instance, seq, command }).is_ok());
        let Ok(batch) = semio_framework::kernel::CommandBatch::try_new(seq, owners) else { panic!("command batch") };
        semio_framework::kernel::CommandBatchDriver::new(seq, batch)
    };
    let endings: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/command-endings.json")).expect("fixture");
    let mut exchanges = PendingExchangeRegistry::<1>::new();
    let mut closes = semio_framework::kernel::CommandDriverRegistry::<1>::new();
    let page = semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES;
    let mut seq = 0_u64;
    for ending in endings.as_array().expect("endings") {
        for round in 0..100 {
            let ended = if ending["nextInstance"] == "same" { 3 } else { 4 };
            seq += 1;
            assert!(exchanges.can_insert(ended) && closes.can_insert(u64::from(ended)), "{ending} round {round}: the slot was left taken");
            closes.insert_admitted(u64::from(ended), seq, driver(ended, seq));
            exchanges.insert_admitted(PendingExchange { instance: ended, seq, response: PendingResponsePage::Empty, ingress_fault: None });
            if let Some(bytes) = ending["answerBytes"].as_u64() {
                exchanges.get_mut(ended).expect("pending").response.admit_frame(&vec![7; usize::try_from(bytes).expect("size")]);
            }
            assert!(!exchanges.can_insert(3), "a taken slot admits nothing, the caller is told the gateway is busy");
            let abandoned = seq;
            seq += 1;
            begin_closing_abandoned_exchange(&exchanges, &mut closes, ended, seq).expect("the abandoned exchange");
            assert!(!closes.is_active(u64::from(ended), abandoned), "{ending} round {round}: the abandoned exchange is closing");
            let retired = (0..64).any(|_| {
                if !exchanges.close_response_step(ended, page).0 {
                    return false;
                }
                let (complete, _, _) = closes.close_step(page);
                complete && exchanges.remove(ended).is_some()
            });
            assert!(retired && exchanges.can_insert(3) && closes.can_insert(3), "{ending} round {round}: the next command is admitted");
        }
    }
}
