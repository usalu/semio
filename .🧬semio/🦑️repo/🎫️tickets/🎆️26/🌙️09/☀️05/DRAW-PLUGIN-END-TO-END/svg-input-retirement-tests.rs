
#[test]
fn full_input_retirement_preserves_prefixes_and_error_owners() {
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("input-retirement.json")).unwrap();
    let body=fixture["bodyBytes"].as_u64().unwrap() as usize;
    for row in fixture["cases"].as_array().unwrap() {
        let source=row["source"].as_str().unwrap();let mode=row["mode"].as_str().unwrap();
        let mut input=Some(super::SvgXmlInput::new(source.into()));let mut output=None;let mut retirement=None;
        if mode=="parse" {input.as_mut().unwrap().advance(1).unwrap();input.as_mut().unwrap().cancel();}
        else {
            while !input.as_mut().unwrap().advance(8).unwrap().ready {}
            if mode=="pending" {input.as_mut().unwrap().cancel();assert!(input.as_ref().unwrap().pending.is_some());}
            else {
                input.as_mut().unwrap().begin_binding().unwrap();
                if mode=="binding" {assert!(!input.as_mut().unwrap().advance_binding(1).unwrap());input.as_mut().unwrap().cancel();}
                else if mode=="failure" {
                    loop {match input.as_mut().unwrap().advance_binding(1){Ok(false)=>{},Ok(true)=>panic!("invalid opacity was accepted"),Err(error)=>{assert!(error.contains("opacity"));break;}}}
                    let owner=input.as_ref().unwrap();assert!(owner.failure.is_some());
                    assert_eq!(owner.binding.as_ref().unwrap().front_attribute_for_test(),Some(("opacity","not-a-number")));
                } else {while !input.as_mut().unwrap().advance_binding(1).unwrap() {} output=Some(input.as_mut().unwrap().take_bound().unwrap());}
            }
        }
        assert_eq!(input.as_ref().unwrap().cursor.total(),source.len());
        let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};
        let mut wallet=AuthoringWallet::new(stock,1<<28);
        if let Some(turn)=wallet.run_invoked(RetainedCloneGrant::default(),1<<20,|effect|super::SvgXmlInput::begin_retirement(&mut input,&mut output,&mut retirement,effect)).unwrap(){assert_eq!(turn.output.unwrap(),Default::default());}
        assert!(input.is_some());assert!(retirement.is_none());if mode=="completed"{assert!(output.is_some());}
        let demand=super::SvgXmlInput::retirement_demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:demand.depth};
        let turn=wallet.run_invoked(grant,1<<20,|effect|super::SvgXmlInput::begin_retirement(&mut input,&mut output,&mut retirement,effect)).unwrap().unwrap();
        let receipt=turn.output.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();assert!(input.is_none());assert!(output.is_none());
        let mut owner=retirement.take().unwrap();let mut turns=0;
        while !owner.terminal_is_empty(){let demand=owner.next_demand(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let (turn,_)=wallet.run_settled(grant,1<<20,|effect|owner.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap().progress();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();turns+=1;assert!(turns<fixture["maximumTurns"].as_u64().unwrap() as usize);}
        assert!(turns>0,"{}",row["name"]);
    }
}
