#[test]
fn raw_bootstrap_failure_and_scope_refusal_survive_together() {
    with_source(|_,_,cx|{
        let mut r=Request{source_binding:OriginalSourceBinding(cx.binding)};
        let mut context=birth::BirthContext { ingress: AdvanceContext::<App> {
            request:&mut r, decoder:(3,7), turn:11, status:None, failure:None, marker:std::marker::PhantomData,
        }};
        let mut owner=std::pin::pin!(bootstrap_owner::BootstrapOwner::<App>{polls:0,marker:std::marker::PhantomData});
        let mut out=None;
        cx.fuel=7;
        assert!(!decoder_scope::receive_bootstrap(owner.as_mut(),&mut context,16,8,&mut out,cx).unwrap());
        assert_eq!(owner.polls,0);
        cx.fuel=8;
        assert!(decoder_scope::receive_bootstrap(owner.as_mut(),&mut context,16,8,&mut out,cx).unwrap());
        assert!(decoder_scope::receive_bootstrap(owner.as_mut(),&mut context,16,8,&mut out,cx).is_err());
        assert_eq!(owner.polls,1);
        let receipt=out.take().unwrap();
        assert!(matches!(receipt.call,Ok(Err(_))));
        assert!(receipt.source_refusal.is_some());
    });
}

#[test]
fn packet_scope_requires_original_decoder_and_keeps_scope_refusal() {
    with_source(|_,_,cx|{
        let mut r=Request{source_binding:OriginalSourceBinding(cx.binding)};
        let addr=std::ptr::from_ref(&r) as usize;
        let mut context=AdvanceContext::<App>{request:&mut r,decoder:(3,8),turn:11,status:None,failure:None,marker:std::marker::PhantomData};
        let mut round=round::AdvanceRound::<App>::default();
        *round.bootstrap_output().unwrap()=Some(OriginalEffectAuthority(AdvanceProducer(addr,std::marker::PhantomData)));
        let mut out=None;
        cx.fuel=8;
        assert!(decoder_scope::receive_packet(&mut round,&mut context,&mut out,cx).is_err());
        assert!(out.is_none());
        context.decoder=(3,7);
        assert!(decoder_scope::receive_packet(&mut round,&mut context,&mut out,cx).unwrap());
        let receipt=out.take().unwrap();
        assert!(matches!(receipt.call,Ok(Ok(()))));
        assert!(receipt.source_refusal.is_some());
        round.recover(&mut context,cx).unwrap();
        assert!(round.settle(&mut context,cx).unwrap());
        assert!(round.release_authority(&context,cx).unwrap());
        cx.retiring=true;
        assert!(round.close_accepted(&context,cx).unwrap());
    });
}
