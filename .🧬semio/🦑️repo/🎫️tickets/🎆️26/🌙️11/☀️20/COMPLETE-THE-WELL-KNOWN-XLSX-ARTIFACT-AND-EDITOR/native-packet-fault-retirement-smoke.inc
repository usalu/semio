
#[test]
fn original_packet_fault_text_returns_through_funded_retirement() {
    use semio_framework_pack_json::{JsonError, JsonSpanFailure};
    use semio_framework_value::{ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
    use semio_s_artifact_stdio_xlsx_base_native_packet::action_packet::ActionPacketFailure;

    for duplicate in [false, true] {
        let mut text = String::with_capacity(257);
        text.push_str("original malformed clipboard value");
        let text_capacity = text.capacity();
        let progress = RetainedCloneProgress { copied_items: 3, copied_bytes: 97, ..Default::default() };
        let error = if duplicate {
            ActionPacketFailure::Packet(JsonSpanFailure {
                error: JsonError::DuplicateMember { name: text, offset: 13 },
                progress,
            })
        } else {
            ActionPacketFailure::Value(
                ValueError::new(ValueRefusalKind::InvalidValue, text).with_retained_progress(progress)
            )
        };
        assert_eq!(error.retained_progress(), progress);
        if duplicate {
            assert!(matches!(&error, ActionPacketFailure::Packet(JsonSpanFailure {
                error: JsonError::DuplicateMember { name, offset: 13 },
                ..
            }) if name == "original malformed clipboard value"));
        }

        let mut slot = Some(error);
        let mut close = RetainedCloneClose::default();
        let mut bank = test_bank();
        let mut allocated = 0;
        let mut released = 0;
        for _ in 0..128 {
            if slot.is_none() && close.is_empty() { break; }
            let demand = close.next_owner_demands::<ActionPacketFailure>(slot.is_some(), &None, BODY).unwrap();
            let work = close.next_owner_work::<ActionPacketFailure>(slot.is_some(), &None, BODY).unwrap();
            let grant = demand_grant(demand);
            let ((turn, _), heap) = observe(|| bank.run(grant, work, |effect| {
                if close.is_empty() {
                    let birth = close.begin_granted(&mut slot, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome {
                        result: birth.result.map_err(Into::into).map(|step| {
                            step.unwrap_or_else(|| RetainedCloneStep::Progress(Default::default()))
                        }),
                        work: birth.work,
                    })
                } else {
                    close.step_granted(BODY, effect)
                }
            }));
            assert!(matches!(bank.take_admitted(), None | Some(true)));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("fault retirement stayed pending") };
            assert!(turn.work <= u128::from(work));
            let completed = turn.result.unwrap().progress();
            allocated += completed.retained_capacity_bytes;
            released += completed.released_bytes;
            bank.post(completed, grant, heap);
        }
        assert!(slot.is_none() && close.is_empty());
        assert_eq!(released, allocated + text_capacity);
    }
}
