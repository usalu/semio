
fn test_tab(id:&str)->DockStackTab { DockStackTab {window_id:id.into(),window_kind_id:id.into(),template_id:None,corner:WindowStackCorner::TopLeft} }
fn test_stack(ids:&[&str],active:&str)->DockNode { DockNode::Stack {windows:ids.iter().map(|id|test_tab(id)).collect(),active:active.into()} }
fn drag(kind:DockDragKind,id:&str,path:Vec<usize>)->DockDragPayload {DockDragPayload{kind,window_id:id.into(),window_kind_id:id.into(),template_id:None,source_path:path,tab_index:0,ghost_label:id.into()}}
#[test]
fn published_view_keeps_exact_bounds_and_derived_geometry_across_transitions() {
 let mut committed=dock();committed.root=DockNode::Row(vec![(test_stack(&["draw","other"],"draw"),1.0),(test_stack(&["spare"],"spare"),2.0)]);committed.active_window_id=Some("draw".into());
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));
 for mobile in [false,true] { committed.mobile=mobile;
  for payload in [None,Some(drag(DockDragKind::Tab,"draw",vec![0])),Some(drag(DockDragKind::Stack,"draw",vec![0]))] {
   let expected=committed.render_view(payload.as_ref());let bounds=Rect::new(4.0,7.0,if mobile {90.0}else{240.0},100.0);
   owner.publish(committed.render_view(payload.as_ref()),bounds);
   let (view,captured)=owner.snapshot();assert_eq!(captured,bounds);
   for path in [&[][..],&[0],&[1],&[2]] {assert_eq!(view.stack_body_on_path(bounds,path).map(|(_,active,body)|(active,body)),expected.stack_body_on_path(bounds,path).map(|(_,active,body)|(active,body)));}
  }
 }
}
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_mutate_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0));
 let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}

#[test]
fn actual_shell_owner_default_and_publication_keep_view_and_bounds_together() {
 let mut owner=shell_owned::ShellDockState::default();let bounds=Rect::new(4.0,5.0,220.0,140.0);
 let view=dock().render_view(None);owner.publish_dock_view(view,bounds);
 assert_eq!(owner.dock_canvas_bounds,bounds);let (resolved,captured)=owner.resolved_dock_view();assert_eq!(captured,bounds);
 assert_eq!(resolved.stack_body_on_path(bounds,&[1,1]).unwrap().1,"draw");
 assert!(std::ptr::eq(resolved,owner.dock_view()));
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() {
 let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!();
}
