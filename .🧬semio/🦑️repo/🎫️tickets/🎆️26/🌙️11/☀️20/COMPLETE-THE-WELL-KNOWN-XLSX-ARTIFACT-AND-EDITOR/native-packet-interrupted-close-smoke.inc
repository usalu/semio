
#[test]
fn original_packet_cancellation_returns_each_quoted_owner() {
    use semio_framework_value::retained_clone::OriginalEffectProducer;
    use semio_s_artifact_stdio_xlsx_base_native_packet::{
        action_packet::{ActionPacket, ActionPacketStatus},
        action_source::OwnedArgumentSource,
        close_producer::{ClipboardCloseContext, ClipboardCloseProducer, ClipboardCloseTarget},
    };

    for schema in ["stdio.xlsx.clipboard.typed-range", "text/plain"] {
        let native = schema == "stdio.xlsx.clipboard.typed-range";
        let cuts = if native { 224 } else { 96 };
        for cut in 0..cuts {
            let mut bank = test_bank();
            let mut arguments = None;
            let mut packet = None;
            let mut argument = Some(DslValue::from(&serde_json::json!({
                "anchor": "original",
                "fragment": { "schema": schema, "packBytes": PACKET, "dslText": "A\tB\nC\tD" },
            })));
            assert!(paid(&mut bank, 1, |effect| OwnedArgumentSource::receive(&mut argument, &mut arguments, effect),
                |step| step.unwrap_or_default()).is_some());
            assert!(paid(&mut bank, 1, |effect| ActionPacket::receive(&mut arguments, &mut packet, effect),
                |step| step.unwrap_or_default()).is_some());
            assert!(argument.is_none() && arguments.is_none());
            let packet = packet.as_mut().unwrap();

            let mut status = ActionPacketStatus::Pending;
            let admitting = if cut < 96 { cut } else { 8192 };
            for _ in 0..admitting {
                (status, _) = paid(&mut bank, 128, |effect| packet.advance(128, effect), |next| next.1);
                if status != ActionPacketStatus::Pending { break; }
            }
            if cut >= 96 {
                assert_eq!(status, ActionPacketStatus::NativeReady);
                assert_eq!(paid(&mut bank, 128, |effect| packet.admit_coordinator(128, effect), |step| step.1).0, Some(true));
                for _ in 0..cut-96 {
                    let step = paid(&mut bank, 128, |effect| packet.advance_coordinator(effect), |step| step.1).0;
                    if step == Some(PacketCoordinatorStep::ArrayReady) {
                        assert_eq!(paid(&mut bank, 128, |effect| packet.take_array(effect), |step| step.1).0, Some(true));
                        break;
                    }
                    if step == Some(PacketCoordinatorStep::Complete) { break; }
                }
            }

            let mut producer = None;
            for step in 0..2048 {
                if packet.terminal_is_empty() { break; }
                let (demand, work, maximum_items) = packet.close_quote(BODY).unwrap().unwrap_or_else(|| {
                    panic!("schema {schema}, interruption {cut}, step {step}: a retained packet child has no quote")
                });
                assert!(work > 0 && maximum_items > 0 && demand.depth > 0);
                let grant = RetainedCloneGrant { maximum_items, ..demand_grant(demand) };
                let ((poll, _), heap) = observe(|| driven(&mut bank, grant, work, |effect, reply, recover| {
                    let mut context = ClipboardCloseContext {
                        target: ClipboardCloseTarget::Native(&mut *packet),
                        body: BODY,
                        turn: effect.work_source_turn().unwrap(),
                    };
                    if !recover { producer = Some(ClipboardCloseProducer::select(&context).unwrap()); }
                    let owner = producer.as_mut().unwrap();
                    if recover { owner.recover(&mut context, effect, reply) }
                    else { owner.receive(&mut context, effect, reply) }
                }));
                assert!(matches!(bank.take_admitted(), None | Some(true)));
                match poll {
                    RetainedWorkPoll::Complete(result) => {
                        assert!(result.work <= u128::from(work));
                        let progress = result.result.unwrap().progress();
                        assert!(progress.fits(grant), "schema {schema}, interruption {cut}, step {step}");
                        assert_ne!(progress, RetainedCloneProgress::default(),
                            "schema {schema}, interruption {cut}, step {step}: a full quote made no progress");
                        bank.post(progress, grant, heap);
                    }
                    RetainedWorkPoll::Pending { .. } => assert_eq!(heap, (0, 0)),
                }
            }
            assert!(packet.terminal_is_empty(), "schema {schema}, interruption {cut}");
            assert!(packet.close_quote(BODY).unwrap().is_none());
        }
    }
}
