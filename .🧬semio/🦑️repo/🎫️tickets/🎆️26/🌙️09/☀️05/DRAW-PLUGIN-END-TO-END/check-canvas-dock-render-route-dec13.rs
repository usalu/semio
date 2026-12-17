
fn test_tab(id:&str)->DockStackTab { DockStackTab { window_id:id.into(),window_kind_id:id.into(),template_id:None,corner:WindowStackCorner::TopLeft } }
fn test_stack(ids:&[&str],active:&str)->DockNode { DockNode::Stack {windows:ids.iter().map(|id|test_tab(id)).collect(),active:active.into()} }
fn drag(kind:DockDragKind,id:&str,path:Vec<usize>)->DockDragPayload {DockDragPayload{kind,window_id:id.into(),window_kind_id:id.into(),template_id:None,source_path:path,tab_index:0,ghost_label:id.into()}}
fn check_route(view:&DockState,bounds:Rect,path:&[usize],id:&str) {
 let expected=view.stack_body_on_path(bounds,path).map(|(tabs,active,body)|candidate::DockWindowRoute {body,active_matches:active==id,member:tabs.iter().any(|tab|tab.window_id==id),active_nonempty:!active.is_empty()});
 let mut probe=candidate::DockWindowRouteProbe::new(view,bounds,path,id);let mut turns=0;
 let actual=loop {
  assert!(matches!(probe.step(||Ok::<bool,()>(false)).unwrap(),candidate::DockWindowRouteStep::Blocked));
  assert!(probe.step(||Err::<bool,_>("refused")).is_err());
  turns+=1;assert!(turns<10000);
  match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockWindowRouteStep::Pending=>{},candidate::DockWindowRouteStep::Complete(value)=>break value,_=>panic!("paid")}
 };
 assert_eq!(actual,expected,"path={path:?} id={id}");
}
#[test]
fn exact_derived_desktop_mobile_and_drag_routes_resume() {
 let mut dock=dock();dock.root=DockNode::Row(vec![(test_stack(&["draw","other"],"draw"),1.0),(test_stack(&["spare"],"spare"),2.0)]);dock.active_window_id=Some("draw".into());
 let bounds=Rect::new(-8.0,12.0,240.0,90.0);
 for mobile in [false,true] {dock.mobile=mobile;
  for payload in [None,Some(drag(DockDragKind::Tab,"other",vec![0])),Some(drag(DockDragKind::Tab,"draw",vec![0])),Some(drag(DockDragKind::Stack,"draw",vec![0])),Some(drag(DockDragKind::NewWindow,"new",vec![]))] {
   let view=dock.render_view(payload.as_ref());
   for path in [&[][..],&[0],&[1],&[2],&[0,0]] {for id in ["draw","other","spare","missing",""] {check_route(&view,bounds,path,id);}}
  }
 }
}
#[test]
fn active_and_membership_are_distinct_and_utf8_comparisons_are_resumable() {
 let long=format!("draw-{}-α", "x".repeat(1024));let other=format!("draw-{}-β", "x".repeat(1024));
 let mut view=dock();view.root=test_stack(&[&other],&long);
 check_route(&view,Rect::new(0.0,0.0,10.0,20.0),&[],&long);
 check_route(&view,Rect::new(0.0,0.0,10.0,20.0),&[],&other);
}
