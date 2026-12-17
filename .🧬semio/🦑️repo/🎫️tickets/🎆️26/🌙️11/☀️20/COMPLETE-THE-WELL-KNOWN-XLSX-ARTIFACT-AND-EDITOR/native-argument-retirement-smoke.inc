
#[test]
fn original_close_producer_retires_partial_clipboard_arguments() {
    use semio_framework_value::retained_clone::OriginalEffectProducer;
    use semio_s_artifact_stdio_xlsx_base_native_packet::{
        action_source::OwnedArgumentSource,
        close_producer::{ClipboardCloseContext, ClipboardCloseProducer, ClipboardCloseTarget},
    };

    for cut in 0..20 {
        let mut bank = test_bank();
        let mut slot = None;
        let mut input = Some(DslValue::from(&serde_json::json!({"fragment": {"dslText": "one"}})));
        assert!(paid(&mut bank, 1, |effect| OwnedArgumentSource::receive(&mut input, &mut slot, effect),
            |step| step.unwrap_or_default()).is_some());
        assert!(input.is_none());
        let source = slot.as_mut().unwrap();

        for _ in 0..cut {
            let Some((demand, work)) = source.advance_quote().unwrap() else { break; };
            let grant = demand_grant(demand);
            let (turn, heap) = observe(|| bank.run_outcome(grant, work, |effect| source.advance(effect)));
            assert_eq!(turn.work, u128::from(work));
            assert!(matches!(bank.take_admitted(), None | Some(true)));
            bank.post(turn.result.unwrap().progress(), grant, heap);
        }

        let mut producer = None;
        for _ in 0..256 {
            if source.terminal_is_empty() { break; }
            let (demand, work) = source.close_quote(BODY).unwrap();
            let grant = demand_grant(demand);
            let ((turn, _), heap) = observe(|| driven(&mut bank, grant, work, |effect, reply, recover| {
                let mut context = ClipboardCloseContext {
                    target: ClipboardCloseTarget::Arguments(&mut *source),
                    body: BODY,
                    turn: effect.work_source_turn().unwrap(),
                };
                if !recover {
                    let close = ClipboardCloseProducer::select(&context).unwrap();
                    context.body -= 1;
                    assert!(close.validate_context(&context).is_err());
                    context.body = BODY;
                    producer = Some(close);
                }
                let close = producer.as_mut().unwrap();
                if recover { close.recover(&mut context, effect, reply) }
                else { close.receive(&mut context, effect, reply) }
            }));
            assert!(matches!(bank.take_admitted(), None | Some(true)));
            match turn {
                RetainedWorkPoll::Complete(output) => {
                    assert!(output.work <= u128::from(work));
                    bank.post(output.result.unwrap().progress(), grant, heap);
                }
                RetainedWorkPoll::Pending { .. } => assert_eq!(heap, (0, 0)),
            }
        }
        assert!(source.terminal_is_empty(), "argument owner stayed resident after interruption at turn {cut}");
    }
}
