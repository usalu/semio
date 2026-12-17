
fn test_tab(id:&str)->DockStackTab { DockStackTab { window_id:id.into(),window_kind_id:id.into(),template_id:None,corner:WindowStackCorner::TopLeft } }
fn test_stack(ids:&[&str],active:&str)->DockNode { DockNode::Stack {windows:ids.iter().map(|id|test_tab(id)).collect(),active:active.into()} }
fn drag(kind:DockDragKind,id:&str,path:Vec<usize>)->DockDragPayload {DockDragPayload{kind,window_id:id.into(),window_kind_id:id.into(),template_id:None,source_path:path,tab_index:0,ghost_label:id.into()}}
fn check_custody(view:&DockState,bounds:Rect,path:&[usize],id:&str) {
 let expected=view.stack_body_on_path(bounds,path).and_then(|(tabs,active,body)|(!active.is_empty() && active==id && tabs.iter().any(|tab|tab.window_id==id)).then_some(body));
 let mut probe=candidate::DockRouteCustody::new(view,bounds,path,id);
 let result=loop {
  assert!(matches!(probe.step(||Ok::<bool,()>(false)).unwrap(),candidate::DockRouteCustodyStep::Blocked));
  match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockRouteCustodyStep::Pending=>{},candidate::DockRouteCustodyStep::Complete(value)=>break value,_=>panic!("paid")}
 };
 assert_eq!(result.as_ref().map(|w|w.geometry().1),expected);
 if let Some(witness)=result {assert!(std::ptr::eq(witness.view(),view));assert_eq!(witness.path(),path);assert_eq!(witness.window_id(),id);assert_eq!(witness.geometry().0,bounds);}
}
#[test]
fn witness_binds_transformed_view_and_exact_active_member() {
 let mut dock=dock();dock.root=DockNode::Row(vec![(test_stack(&["draw","other"],"draw"),1.0),(test_stack(&["spare"],"spare"),2.0)]);dock.active_window_id=Some("draw".into());
 let bounds=Rect::new(-8.0,12.0,240.0,90.0);
 for mobile in [false,true] {dock.mobile=mobile;
  for payload in [None,Some(drag(DockDragKind::Tab,"other",vec![0])),Some(drag(DockDragKind::Tab,"draw",vec![0])),Some(drag(DockDragKind::Stack,"draw",vec![0])),Some(drag(DockDragKind::NewWindow,"new",vec![]))] {
   let view=dock.render_view(payload.as_ref());
   for path in [&[][..],&[0],&[1],&[2],&[0,0]] {for id in ["draw","other","spare","missing",""] {check_custody(&view,bounds,path,id);}}
  }
 }
 let mut view=dock.render_view(None);view.root=test_stack(&["other"],"draw");check_custody(&view,bounds,&[],"draw");
}
#[cfg(feature="check_live_borrow")]
fn derived_view_cannot_be_replaced_during_validation() {
 let mut view=dock();let path=[1,1];let mut owner=candidate::DockRouteCustody::new(&view,Rect::new(0.0,0.0,10.0,10.0),&path,"draw");
 view.maximized_stack=Some(vec![0]);
 let _=owner.step(||Ok::<bool,()>(true));
}

#[cfg(feature="check_witness_borrow")]
fn derived_view_cannot_change_while_witness_is_live() {
 let mut view=dock();view.root=test_stack(&["draw"],"draw");let path=[];
 let witness={let mut owner=candidate::DockRouteCustody::new(&view,Rect::new(0.0,0.0,10.0,10.0),&path,"draw");loop{match owner.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockRouteCustodyStep::Pending=>{},candidate::DockRouteCustodyStep::Complete(Some(w))=>break w,_=>panic!("invalid")}}};
 view.maximized_stack=Some(vec![0]);
 let _=witness.view();
}
