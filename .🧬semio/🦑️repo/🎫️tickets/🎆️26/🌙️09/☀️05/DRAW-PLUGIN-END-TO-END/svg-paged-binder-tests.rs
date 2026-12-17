#[test]
fn actual_binder_places_original_children_under_wallet_and_retires_pages(){
    use crate::schema::snapshot::{XmlDocument,XmlNode,SvgNode};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,PagedListReservationOutcome};use semio_framework_value::retirement::controlled::ControlledRetirement;
    let children=(0..128).map(|i|XmlNode::Element{name:format!("g{i}"),attrs:Vec::new(),children:Vec::new()}).collect();let native=XmlDocument{root:Some(XmlNode::Element{name:"svg".into(),attrs:Vec::new(),children}),..Default::default()};
    let mut binder=crate::svg::SvgTreeBinding::new(native);let stock=RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};let mut wallet=AuthoringWallet::new(stock,1<<28);let mut turns=0;
    loop {if binder.advance_until_child(1).unwrap(){break;}if binder.has_pending_child(){
        while !binder.pending_child_has_slot(){let t=wallet.run_invoked(grant,32768,|effect|binder.reserve_pending_child(effect)).unwrap().unwrap();match t.output.unwrap().result.unwrap(){PagedListReservationOutcome::Denied=>panic!("reserve denied"),PagedListReservationOutcome::Ready(receipt)=>wallet.post(receipt).unwrap()};}
        if let Some(t)=wallet.run_invoked(RetainedCloneGrant::default(),32768,|effect|binder.append_pending_child(effect)).unwrap(){assert_eq!(t.output.unwrap().result.unwrap().progress(),Default::default());}assert!(binder.has_pending_child());
        let t=wallet.run_invoked(grant,32768,|effect|binder.append_pending_child(effect)).unwrap().unwrap();wallet.post(t.output.unwrap().result.unwrap().progress()).unwrap();assert!(!binder.has_pending_child());
    } turns+=1;assert!(turns<100000);}
    let document=binder.take().unwrap();let Some(SvgNode::Element{children,..})=&document.root else{panic!("missing root")};assert_eq!(children.len(),128);for (i,child) in children.iter().enumerate(){let SvgNode::Element{name,..}=child else{panic!("missing child")};assert_eq!(name,&format!("g{i}"));}
    macro_rules! retire {($v:expr)=>{{let mut owner=ControlledRetirement::retain($v);while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();assert!(d.release_bytes<=1<<20);let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=wallet.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}}}}
    retire!(binder.into_retirement());retire!(document);
}

#[test]
fn paged_svg_root_retires_32768_children_under_release_ceiling(){
    use crate::schema::snapshot::SvgNode;use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,PagedList,PagedListReservationOutcome};use semio_framework_value::retirement::controlled::ControlledRetirement;
    let mut wallet=AuthoringWallet::new(RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<20,maximum_depth:4096},1<<30);let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};let mut children=PagedList::<SvgNode,{usize::MAX}>::new();
    for _ in 0..32768 {while !children.has_reserved_slot(){let t=wallet.run_invoked(g,32768,|e|children.reserve_one_funded(e)).unwrap().unwrap();match t.output.result.unwrap(){PagedListReservationOutcome::Denied=>panic!("reserve denied"),PagedListReservationOutcome::Ready(receipt)=>wallet.post(receipt).unwrap()};}let mut item=Some(SvgNode::Text{text:String::new()});let t=wallet.run_invoked(g,32768,|e|children.push_reserved_effect(&mut item,e)).unwrap().unwrap();wallet.post(t.output.result.unwrap().progress()).unwrap();assert!(item.is_none());}
    let root=SvgNode::Element{name:"svg".into(),attrs:Vec::new(),children};let mut owner=ControlledRetirement::retain(root);let mut max_release=0;let mut turns=0;
    while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();max_release=max_release.max(d.release_bytes);assert!(d.release_bytes<=1<<20);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=wallet.run_settled(grant,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();turns+=1;assert!(turns<1000000);}
    println!("paged SVG root children=32768 maximum release={max_release}");
}

#[test]
fn pending_paged_binder_child_survives_zero_grant_cancellation(){
 use crate::schema::snapshot::{XmlDocument,XmlNode};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};use semio_framework_value::retirement::controlled::ControlledRetirement;
 let native=XmlDocument{root:Some(XmlNode::Element{name:"svg".into(),attrs:Vec::new(),children:vec![XmlNode::Element{name:"g".into(),attrs:Vec::new(),children:Vec::new()}]}),..Default::default()};let mut binder=crate::svg::SvgTreeBinding::new(native);
 while !binder.has_pending_child(){assert!(!binder.advance_until_child(1).unwrap());}let mut owner=ControlledRetirement::retain(binder.into_retirement());let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};let mut wallet=AuthoringWallet::new(stock,1<<28);
 if let Some((t,_))=wallet.run_settled(RetainedCloneGrant::default(),32768,|e|owner.step(4096,e)).unwrap(){assert_eq!(t.result.unwrap().progress(),Default::default());}assert!(!owner.terminal_is_empty());
 while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();assert!(d.release_bytes<=1<<20);let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=wallet.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
}
