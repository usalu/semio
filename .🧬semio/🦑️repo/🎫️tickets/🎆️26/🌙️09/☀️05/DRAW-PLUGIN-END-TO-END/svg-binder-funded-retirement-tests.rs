
#[test]
fn binder_retirement_is_funded_for_cancelled_failed_and_taken() {
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("retirement.json")).unwrap();
    let body=fixture["bodyBytes"].as_u64().unwrap() as usize;
    for (source,cutoff,take) in [
        ("<svg><g><path d=\"M0 0 L1 1\"/></g></svg>",0,false),
        ("<svg><g><path d=\"M0 0 L1 1\"/></g></svg>",4,false),
        ("<svg><g><path d=\"M0 0 L1 1\"/></g></svg>",usize::MAX,true),
        ("<other/>",usize::MAX,false),
    ] {
        let mut input=super::SvgXmlInput::new(source.into());
        while !input.advance(8).unwrap().ready {} input.begin_binding().unwrap();
        let mut failure=false;for _ in 0..cutoff {match input.advance_binding(1){Ok(true)=>break,Ok(false)=>{},Err(_)=>{failure=true;break}}}
        let output=if take{Some(input.take_bound().unwrap())}else{if !failure{input.cancel();}None};
        let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};
        let mut wallet=AuthoringWallet::new(stock,1<<28);let mut retirement=None;
        let denied=RetainedCloneGrant::default();
        if let Some(turn)=wallet.run_invoked(denied,1<<20,|effect|input.begin_binding_retirement(&mut retirement,effect)).unwrap(){assert_eq!(turn.output.unwrap(),Default::default());}
        assert!(retirement.is_none());assert!(input.binding.is_some());
        let demand=super::SvgXmlInput::binding_retirement_demand();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:demand.depth};
        let turn=wallet.run_invoked(grant,1<<20,|effect|input.begin_binding_retirement(&mut retirement,effect)).unwrap().unwrap();
        let receipt=turn.output.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();assert!(input.binding.is_none());
        let mut owner=retirement.take().unwrap();let mut turns=0;
        while !owner.terminal_is_empty(){let demand=owner.next_demand(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let (turn,_)=wallet.run_settled(grant,1<<20,|effect|owner.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap().progress();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();turns+=1;assert!(turns<fixture["maximumTurns"].as_u64().unwrap() as usize);}
        assert!(turns>0);if let Some(output)=output{assert!(output.root.is_some());}
        let _type_check:Option<ControlledRetirement<super::SvgBindingRetirement>>=None;
    }
}
