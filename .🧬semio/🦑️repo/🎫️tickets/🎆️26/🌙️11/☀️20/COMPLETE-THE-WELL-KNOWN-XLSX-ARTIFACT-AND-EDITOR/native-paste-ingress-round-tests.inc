#[test]
fn round_preserves_success_and_typed_failure_through_original_paid_exchange() {
    with_source(|_, _, cx| {
        for failed in [false,true] {
            let mut request=Request{source_binding:OriginalSourceBinding(cx.binding)};
            let identity=std::ptr::from_ref(&request) as usize;
            let mut context=AdvanceContext::<App>{request:&mut request,decoder:(3,7),turn:11,status:None,failure:None,marker:std::marker::PhantomData};
            let mut round=round::AdvanceRound::<App>::default();
            *round.bootstrap_output().unwrap()=Some(OriginalEffectAuthority(AdvanceProducer(identity,std::marker::PhantomData)));
            let (grant,body,maximum)=round.receiving_offer(&context).unwrap();
            let mut control=native_decoding::NativeDecodeControl(std::marker::PhantomData);
            assert!(matches!(round.receive(&mut context,&mut control,grant,body,maximum+1),RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(_),work:0})));
            assert!(matches!(round.receive(&mut context,&mut control,grant,body,maximum),RetainedWorkPoll::Pending{work:2}));
            assert_eq!(round.receiving_offer(&context).unwrap(),(grant,body,maximum));
            assert!(round.bootstrap_output().is_err());
            if failed { context.failure=Some(action_packet::ActionPacketFailure("typed packet failure")); }
            round.recover(&mut context,cx).unwrap();
            assert!(round.receiving_offer(&context).is_err());
            assert!(round.settlement_demand(&context).unwrap().is_some());
            cx.budget=15;
            assert!(!round.settle(&mut context,cx).unwrap());
            assert!(round.accepted().is_none()&&round.refused().is_none());
            cx.budget=usize::MAX;
            assert!(round.settle(&mut context,cx).unwrap());
            assert_eq!(round.refused().is_some(),failed);
            assert!(round.release_authority(&context,cx).unwrap());
            if failed {
                assert!(round.close_failure(&context,cx).is_err());
                let mut out=None;
                assert!(round.return_failure(&context,&mut out,cx).unwrap());
                assert_eq!(out.unwrap().0,"typed packet failure");
                assert!(round.close_failure(&context,cx).unwrap());
            } else {
                assert!(round.accepted_slot().unwrap().is_some());
                cx.retiring=true;
                assert!(round.close_accepted(&context,cx).unwrap());
                cx.retiring=false;
            }
            assert!(round.terminal_is_empty());
        }
    });
}
