
fn test_tab(id:&str)->DockStackTab { DockStackTab {window_id:id.into(),window_kind_id:id.into(),template_id:None,corner:WindowStackCorner::TopLeft} }
fn test_stack(ids:&[&str],active:&str)->DockNode { DockNode::Stack {windows:ids.iter().map(|id|test_tab(id)).collect(),active:active.into()} }
fn drag(kind:DockDragKind,id:&str,path:Vec<usize>)->DockDragPayload {DockDragPayload{kind,window_id:id.into(),window_kind_id:id.into(),template_id:None,source_path:path,tab_index:0,ghost_label:id.into()}}
#[test]
fn actual_owner_invalidates_published_identity_on_resize_drag_and_mobile() {
 let mut committed=dock();committed.root=DockNode::Row(vec![(test_stack(&["draw","other"],"draw"),1.0),(test_stack(&["spare"],"spare"),2.0)]);committed.active_window_id=Some("draw".into());
 let mut owner=shell_owned::ShellDockState::default();let other=shell_owned::ShellDockState::default();
 let first=owner.dock_view_identity().expect("native issuer");let different=other.dock_view_identity().expect("native issuer");assert_ne!(first,different);assert!(!other.matches_dock_view(first));
 let mut old=first;
 for mobile in [false,true] { committed.mobile=mobile;
  for payload in [None,Some(drag(DockDragKind::Tab,"draw",vec![0])),Some(drag(DockDragKind::Stack,"draw",vec![0]))] {
   let bounds=Rect::new(4.0,7.0,if mobile {90.0}else{240.0},100.0);
   let expected=committed.render_view(payload.as_ref());owner.publish_dock_view(committed.render_view(payload.as_ref()),bounds);
   assert!(!owner.matches_dock_view(old));let new=owner.dock_view_identity().unwrap();assert_ne!(new,old);assert!(owner.matches_dock_view(new));
   let (view,captured)=owner.resolved_dock_view();assert_eq!(captured,bounds);
   for path in [&[][..],&[0],&[1],&[2]] {assert_eq!(view.stack_body_on_path(bounds,path).map(|(_,active,body)|(active,body)),expected.stack_body_on_path(bounds,path).map(|(_,active,body)|(active,body)));}
   old=new;
  }
 }
 let before=owner.dock_view_identity().unwrap();owner.publish_dock_view(committed.render_view(None),Rect::new(50.0,7.0,90.0,100.0));assert!(!owner.matches_dock_view(before));
}
#[test]
fn epoch_exhaustion_fails_closed_without_wrapping() {
 let mut view=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,1.0,1.0));
 view.identity=Some(ResolvedDockViewIdentity{issuer:1,epoch:u64::MAX});
 let exhausted=view.identity().unwrap();view.publish(dock(),Rect::new(1.0,2.0,3.0,4.0));
 assert!(view.identity().is_none());assert!(!view.matches(exhausted));
 view.publish(dock(),Rect::new(5.0,6.0,7.0,8.0));assert!(view.identity().is_none());
 assert_eq!(view.snapshot().1,Rect::new(5.0,6.0,7.0,8.0));
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() { let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!(); }
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_change_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0));let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}
