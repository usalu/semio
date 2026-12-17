use action_packet::{ActionPacketStatus, Packet};
use advance_producer::AdvanceContext;
use ingress_transition::{PastePhase, accept_ingress_handoff};
use worksheet_work::{NativePasteWorksheetWork, NativeWorksheetStep};

#[test]
fn original_terminal_handoff_survives_scalar_and_array_preparation() {
    with_source(|owner, _, cx| {
        for array in [false, true] {
            let mut request = ArtifactReservedToolJobRequest::<App> { snapshot: Arc::clone(owner) };
            let mut source = None;
            let mut packet = Some(Packet { array });
            let packet_slot = std::ptr::from_ref(&packet) as usize;
            let mut context = AdvanceContext { request: &mut request, packet: &mut packet, source: &mut source };
            let mut guard = ArtifactReservedSnapshotGuard;
            let mut handoff = Some(success::AdvanceHandoff { status: Some(ActionPacketStatus::NativeReady), binding: cx.binding, slot: packet_slot });
            let mut phase = PastePhase::Ingress;
            let mut effect = Effect(true, None, usize::MAX, 1, 0);
            let accepted = accept_ingress_handoff(&mut phase, &mut handoff, &context, cx, &mut effect);
            assert!(accepted.result.is_ok());
            assert_eq!(effect.4, 1);
            assert_eq!(phase, PastePhase::Geometry);
            let handoff = handoff.as_ref().unwrap();
            let foreign = success::AdvanceHandoff { slot: packet_slot + 1, status: handoff.status, binding: cx.binding };
            let mut work = NativePasteWorksheetWork::default();
            assert!(work.advance(&foreign, &mut context, &mut guard, cx).is_err());
            let mut last = NativeWorksheetStep::Pending;
            for _ in 0..12 {
                if let Some(step) = work.advance(handoff, &mut context, &mut guard, cx).unwrap() {
                    last = step.unwrap();
                }
                if last != NativeWorksheetStep::Pending { break; }
            }
            assert_eq!(last, if array { NativeWorksheetStep::ArrayReady } else { NativeWorksheetStep::Indexed });
            assert_eq!(work.index_mut().is_some(), !array);
            cx.retiring = true;
            let mut complete = false;
            for _ in 0..12 {
                if matches!(work.close(handoff, &mut context, &guard, cx).unwrap(), InteractiveJobCloseStep::Complete { .. }) {
                    complete = true;
                    break;
                }
            }
            assert!(complete && work.terminal_is_empty());
            assert!(context.packet.is_some());
            cx.retiring = false;
        }
    });
}

#[test]
fn interim_ingress_handoff_consumes_only_transient_receipt() {
    with_source(|owner, _, cx| {
        let mut request = ArtifactReservedToolJobRequest::<App> { snapshot: Arc::clone(owner) };
        let mut packet = None;
        let mut source = None;
        let mut phase = PastePhase::Ingress;
        let slot = std::ptr::from_ref(&packet) as usize;
        let mut handoff = Some(success::AdvanceHandoff { status: Some(ActionPacketStatus::Pending), binding: cx.binding, slot });
        let context = AdvanceContext { request: &mut request, packet: &mut packet, source: &mut source };
        let mut effect = Effect(true, None, usize::MAX, 1, 0);
        assert!(accept_ingress_handoff(&mut phase, &mut handoff, &context, cx, &mut effect).result.is_ok());
        assert!(handoff.is_none());
        assert_eq!(phase, PastePhase::Ingress);
    });
}
