
#[test]
fn bound_svg_root_retires_through_funded_original_owner() {
    use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
    use crate::schema::snapshot::SvgNode;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("retirement.json")).unwrap();
    let depth=fixture["depth"].as_u64().unwrap() as usize;
    let siblings=fixture["siblings"].as_u64().unwrap() as usize;
    let source=format!("<svg>{}{}{}</svg>","<g>".repeat(depth),"<rect/>".repeat(siblings),"</g>".repeat(depth));
    let mut input=super::SvgXmlInput::new(source);
    while !input.advance(64).unwrap().ready {} input.begin_binding().unwrap();
    while !input.advance_binding(1).unwrap() {}
    let mut document=input.take_bound().unwrap();let root=document.root.take().unwrap();
    assert!(SvgNode::controlled_retirement_supported());assert!(root.retirement_ready());assert!(root.retirement_cold_bytes().is_none());
    let stock=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};
    let mut wallet=AuthoringWallet::new(stock,1<<28);let mut close=ControlledRetirement::retain(root);
    let mut turns=0;let body=fixture["bodyBytes"].as_u64().unwrap() as usize;
    while !close.terminal_is_empty(){
        let demand=close.next_demand(body).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
        let (turn,_)=wallet.run_settled(grant,1<<20,|effect|close.step(body,effect)).unwrap().unwrap();
        let receipt=turn.result.unwrap().progress();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();
        turns+=1;assert!(turns<fixture["maximumTurns"].as_u64().unwrap() as usize);
    }
    assert!(turns>siblings);
}
