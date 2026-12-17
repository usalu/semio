#[test]
fn actual_input_owned_binding_and_retirement() {
 use svg_paged_input_real::component::xml_input::SvgXmlInput;
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,PagedListReservationOutcome};
 let stock=RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};
 let zero=RetainedCloneGrant::default();let mut wallet=AuthoringWallet::new(stock,1<<28);
 let mut source=Some(format!("<svg>{}</svg>",(0..128).map(|i|format!("<g{i}/>" )).collect::<String>()));let mut input=None;
 let t=wallet.run_invoked(zero,0,|e|SvgXmlInput::begin_from_source(&mut source,&mut input,e)).unwrap().unwrap();assert_eq!(t.output.unwrap().copied_items,0);assert!(source.is_some());
 let t=wallet.run_invoked(grant,32768,|e|SvgXmlInput::begin_from_source(&mut source,&mut input,e)).unwrap().unwrap();wallet.post(t.output.unwrap()).unwrap();let owner=input.as_mut().unwrap();
 while !owner.advance(8).unwrap().ready {} let t=wallet.run_invoked(grant,32768,|e|owner.begin_funded_binding(e)).unwrap().unwrap();wallet.post(t.output.unwrap()).unwrap();
 loop { if owner.advance_binding_until_child(1).unwrap(){break;} if owner.binding_has_pending_child(){ while !owner.binding_pending_child_has_slot(){let t=wallet.run_invoked(grant,32768,|e|owner.reserve_binding_pending_child(e)).unwrap().unwrap();match t.output.unwrap().result.unwrap(){PagedListReservationOutcome::Denied=>panic!("reserve denied"),PagedListReservationOutcome::Ready(r)=>wallet.post(r).unwrap()};} let t=wallet.run_invoked(grant,32768,|e|owner.append_binding_pending_child(e)).unwrap().unwrap();wallet.post(t.output.unwrap().result.unwrap().progress()).unwrap();} }
 let doc=owner.take_bound().unwrap();let SvgNode::Element{children,..}=doc.root.as_ref().unwrap() else {panic!("missing root")};assert_eq!(children.len(),128);for (i,child) in children.iter().enumerate(){let SvgNode::Element{name,..}=child else{panic!("missing child")};assert_eq!(name,&format!("g{i}"));}
 let mut output=Some(doc);let mut retirement=None;let t=wallet.run_invoked(zero,0,|e|SvgXmlInput::begin_retirement(&mut input,&mut output,&mut retirement,e)).unwrap().unwrap();assert_eq!(t.output.unwrap().copied_items,0);assert!(input.is_some());assert!(output.is_some());
 let t=wallet.run_invoked(grant,32768,|e|SvgXmlInput::begin_retirement(&mut input,&mut output,&mut retirement,e)).unwrap().unwrap();wallet.post(t.output.unwrap()).unwrap();let mut owner=retirement.unwrap();while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();assert!(d.release_bytes<=1<<20);let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let(t,_)=wallet.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
}
