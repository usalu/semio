#[test]
fn actual_draw_index_preserves_paged_sibling_order(){
 let children=(0..128).map(|i|SvgNode::Element{name:format!("g{i}"),attrs:Vec::new(),children:semio_framework_value::PagedList::new()}).collect();let root=SvgNode::Element{name:"svg".into(),attrs:Vec::new(),children};
 let mut job=SvgImportJob {indexed:0,index_pending:DrawIndexStack(vec![IndexWork::Node(root)]),pending:Vec::new(),gradients:BTreeMap::new()};let mut turns=0;
 while let Some(work)=job.index_pending.pop(){job.index(work).unwrap();turns+=1;assert!(turns<100000);}
 assert_eq!(job.pending.len(),1);let Work::Element {node,..}=job.pending.pop().unwrap();let SvgNode::Element{children,..}=node else{panic!("missing root")};assert_eq!(children.len(),128);
 for (i,node) in children.iter().enumerate(){let SvgNode::Element{name,..}=node else{panic!("missing child")};assert_eq!(name,&format!("g{i}"));}assert!(turns>=128);
}

#[test]
fn actual_xml_cursor_binder_and_draw_index_preserve_order(){
 use svg_paged_binder_real::schema::snapshot::{XmlDocument,XmlNode};use svg_paged_binder_real::component::input::{binding::SvgTreeBinding,retire_builder};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,PagedListReservationOutcome};use semio_framework_value::retirement::controlled::ControlledRetirement;
 let text=format!("<svg>{}</svg>",(0..128).map(|i|format!("<g{i}/>" )).collect::<String>());let mut cursor=xml_cursor_real::codec::document_cursor::XmlDocumentCursor::new(text);let native=loop{match cursor.advance(8).unwrap(){xml_cursor_real::codec::document_cursor::XmlCursorStep::More=>{},xml_cursor_real::codec::document_cursor::XmlCursorStep::Complete(document)=>break document}};
 let mut binder=SvgTreeBinding::new(native);let stock=RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};let mut wallet=AuthoringWallet::new(stock,1<<28);
 loop{if binder.advance_until_child(1).unwrap(){break;}if binder.has_pending_child(){while !binder.pending_child_has_slot(){let t=wallet.run_invoked(grant,32768,|e|binder.reserve_pending_child(e)).unwrap().unwrap();match t.output.unwrap().result.unwrap(){PagedListReservationOutcome::Denied=>panic!("reserve denied"),PagedListReservationOutcome::Ready(receipt)=>wallet.post(receipt).unwrap()};}let t=wallet.run_invoked(grant,32768,|e|binder.append_pending_child(e)).unwrap().unwrap();wallet.post(t.output.unwrap().result.unwrap().progress()).unwrap();}}
 let mut document=binder.take().unwrap();let root=document.root.take().unwrap();let mut job=SvgImportJob {indexed:0,index_pending:DrawIndexStack(vec![IndexWork::Node(root)]),pending:Vec::new(),gradients:BTreeMap::new()};while let Some(work)=job.index_pending.pop(){job.index(work).unwrap();}
 let Work::Element{node,..}=job.pending.pop().unwrap();let SvgNode::Element{children,..}=&node else{panic!("missing root")};for (i,child) in children.iter().enumerate(){let SvgNode::Element{name,..}=child else{panic!("missing child")};assert_eq!(name,&format!("g{i}"));}assert_eq!(children.len(),128);
 macro_rules! retire {($v:expr)=>{{let mut owner=ControlledRetirement::retain($v);while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();assert!(d.release_bytes<=1<<20);let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=wallet.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}}}}
 retire!(node);retire!(document);retire!(retire_builder(binder));
}
